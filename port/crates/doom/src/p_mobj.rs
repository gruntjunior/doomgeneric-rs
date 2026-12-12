//! `p_mobj.c`: the mobj (thing) lifecycle — spawn, state machine, the
//! per-tic thinker (`P_MobjThinker` → `P_XYMovement` / `P_ZMovement`), the
//! missile/puff/blood spawners, and the map-thing / player spawners.
//!
//! Thinkers live in [`Engine::thinkers`] as a `Vec<Thinker>`. The C keeps a
//! singly-linked list with the newest at the head; here a spawn **appends**
//! (stable slot indices, so the `snext`/`bnext`/`target`/... index links stay
//! valid) and a removal marks the slot `is_mobj = false` after unlinking it.
//! The global list order therefore differs from the C's reverse-insertion
//! order; that only matters for the level-play `state_hash` (task 1771), not
//! for movement parity or the title trace.
//!
//! `state_t.action` function pointers become [`Action`] ids; the action
//! **bodies** (weapons / monsters) are task 1770, so [`Engine::p_do_action`]
//! is a no-op hook here.

use crate::engine::Engine;
use crate::game::{Thinker, MAXPLAYERS, PST_LIVE, TICRATE};
use crate::info::{
    self, Action, MOBJINFO, STATES, MF_AMBUSH, MF_CORPSE, MF_COUNTITEM, MF_COUNTKILL, MF_DROPPED,
    MF_FLOAT, MF_INFLOAT, MF_MISSILE, MF_NOCLIP, MF_NOGRAVITY, MF_SHOOTABLE, MF_SKULLFLY,
    MF_SPAWNCEILING, MF_SPECIAL, MF_SOLID, MF_TELEPORT, MT_BLOOD, MT_IFOG, MT_INS, MT_INV, MT_PUFF,
    MT_TFOG, NUMMOBJTYPES, S_NULL,
};
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::m_random::Random;
use crate::p_maputl::p_aprox_distance;
use crate::p_setup::FRACUNIT;
use crate::tables_math::{finesine, finecosine, point_to_angle2, ANG45, ANGLETOFINESHIFT};

/// `VIEWHEIGHT` (p_local.h).
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
/// `MAXMOVE` (p_local.h).
pub const MAXMOVE: i32 = 30 * FRACUNIT;
/// `GRAVITY` (p_local.h).
pub const GRAVITY: i32 = FRACUNIT;
/// `STOPSPEED` (p_mobj.c).
pub const STOPSPEED: i32 = 0x1000;
/// `FRICTION` (p_mobj.c).
pub const FRICTION: i32 = 0xe800;
/// `MAXBOB` (p_user.c).
pub const MAXBOB: i32 = 0x100000;
/// `FLOATSPEED` (p_local.h).
pub const FLOATSPEED: i32 = FRACUNIT * 4;
/// `ONFLOORZ` / `ONCEILINGZ` (p_mobj.c).
pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;
/// `ITEMQUESIZE` (p_mobj.c).
pub const ITEMQUESIZE: i32 = 128;
/// `MELEERANGE` (p_local.h).
pub const MELEERANGE: i32 = 64 * FRACUNIT;
/// `CF_NOMOMENTUM` / `CF_NOCLIP` (d_net.h).
pub const CF_NOMOMENTUM: i32 = 32;
pub const CF_NOCLIP: i32 = 8;
/// `MF_TRANSSHIFT` re-exported for the player colour shift.
pub const MF_TRANSSHIFT: i32 = info::MF_TRANSSHIFT;

impl Engine {
    /// `P_SetMobjState` (p_mobj.c): walk the state chain until the mobj has a
    /// non-zero `tics`. Returns false if it hit `S_NULL` (and removed itself).
    pub fn p_set_mobj_state(&mut self, mobj: u32, state: u16) -> bool {
        let mut state = state as i32;
        loop {
            if state == S_NULL as i32 {
                self.thinkers[mobj as usize].state = -1;
                self.p_remove_mobj(mobj);
                return false;
            }
            let st = &STATES[state as usize];
            self.thinkers[mobj as usize].state = state;
            self.thinkers[mobj as usize].tics = st.tics;
            let action = st.action;
            if action != Action::NULL {
                self.p_do_action(mobj, action);
            }
            state = st.nextstate as i32;
            if self.thinkers[mobj as usize].tics != 0 {
                return true;
            }
        }
    }

    /// `state_t.action` dispatch hook. The action bodies (weapons / monsters)
    /// are task 1770; for the movement core they are no-ops.
    pub fn p_do_action(&mut self, _mobj: u32, _action: Action) {}

    /// `P_SpawnMobj` (p_mobj.c): allocate and initialise a thing of `type`.
    /// Returns its slot index in [`Engine::thinkers`].
    pub fn p_spawn_mobj(&mut self, x: i32, y: i32, z: i32, type_: u16) -> u32 {
        let info = &MOBJINFO[type_ as usize];
        let mut t = Thinker::default();
        t.is_mobj = true;
        t.type_ = type_ as i32;
        t.x = x;
        t.y = y;
        t.z = z;
        t.radius = info.radius;
        t.height = info.height;
        t.flags = info.flags;
        t.health = info.spawnhealth;
        if self.gameskill != 4 {
            // gameskill != sk_nightmare
            t.reactiontime = info.reactiontime;
        }
        let st = &STATES[info.spawnstate as usize];
        t.state = info.spawnstate as i32;
        t.tics = st.tics;
        t.validcount = self.validcount;
        let idx = self.thinkers.len() as u32;
        self.thinkers.push(t);
        self.p_set_thing_position(idx);
        // floorz/ceilingz from the thing's subsector's sector.
        let (floorz, ceilingz) = {
            let lvl = self.level.as_ref().unwrap();
            let ss = self.thinkers[idx as usize].subsector.unwrap() as usize;
            let sec = lvl.subsectors[ss].sector.unwrap();
            (lvl.sectors[sec].floorheight, lvl.sectors[sec].ceilingheight)
        };
        self.thinkers[idx as usize].floorz = floorz;
        self.thinkers[idx as usize].ceilingz = ceilingz;
        let z = if z == ONFLOORZ {
            floorz
        } else if z == ONCEILINGZ {
            ceilingz - info.height
        } else {
            z
        };
        self.thinkers[idx as usize].z = z;
        idx
    }

    /// `P_RemoveMobj` (p_mobj.c): queue a dropped item for respawn, unlink,
    /// mark the slot dead.
    pub fn p_remove_mobj(&mut self, mobj: u32) {
        let i = mobj as usize;
        if self.thinkers[i].flags & MF_SPECIAL != 0
            && self.thinkers[i].flags & MF_DROPPED == 0
            && self.thinkers[i].type_ != MT_INV as i32
            && self.thinkers[i].type_ != MT_INS as i32
        {
            if (self.itemrespawnque.len() as i32) < ITEMQUESIZE {
                self.itemrespawnque.push(self.thinkers[i].spawnpoint);
                self.itemrespawntime.push(self.leveltime);
            }
            self.iquehead = (self.iquehead + 1) & (ITEMQUESIZE - 1);
        }
        self.p_unset_thing_position(mobj);
        self.thinkers[i].is_mobj = false;
    }

    /// `P_MobjThinker` (p_mobj.c): the per-tic thing update.
    pub fn p_mobj_thinker(&mut self, mobj: u32) {
        let i = mobj as usize;
        if self.thinkers[i].momx != 0
            || self.thinkers[i].momy != 0
            || self.thinkers[i].flags & MF_SKULLFLY != 0
        {
            self.p_xy_movement(mobj);
            if !self.thinkers[i].is_mobj {
                return;
            }
        }
        if self.thinkers[i].z != self.thinkers[i].floorz || self.thinkers[i].momz != 0 {
            self.p_z_movement(mobj);
            if !self.thinkers[i].is_mobj {
                return;
            }
        }
        if self.thinkers[i].tics != -1 {
            self.thinkers[i].tics -= 1;
            if self.thinkers[i].tics == 0 {
                let next = self.thinkers[i].state;
                let nextstate = if next >= 0 {
                    STATES[next as usize].nextstate as i32
                } else {
                    S_NULL as i32
                };
                if !self.p_set_mobj_state(mobj, nextstate as u16) {
                    return;
                }
            }
        } else {
            if self.thinkers[i].flags & MF_COUNTKILL == 0 {
                return;
            }
            if !self.respawnmonsters {
                return;
            }
            self.thinkers[i].movecount += 1;
            if self.thinkers[i].movecount < 12 * TICRATE {
                return;
            }
            if self.leveltime & 31 != 0 {
                return;
            }
            if self.random.p_random() > 4 {
                return;
            }
            self.p_nightmare_respawn(mobj);
        }
    }

    /// `P_XYMovement` (p_mobj.c).
    pub fn p_xy_movement(&mut self, mobj: u32) {
        let i = mobj as usize;
        if self.thinkers[i].momx == 0 && self.thinkers[i].momy == 0 {
            if self.thinkers[i].flags & MF_SKULLFLY != 0 {
                self.thinkers[i].flags &= !MF_SKULLFLY;
                self.thinkers[i].momx = 0;
                self.thinkers[i].momy = 0;
                let spawn = MOBJINFO[self.thinkers[i].type_ as usize].spawnstate;
                self.p_set_mobj_state(mobj, spawn as u16);
            }
            return;
        }
        if self.thinkers[i].momx > MAXMOVE {
            self.thinkers[i].momx = MAXMOVE;
        } else if self.thinkers[i].momx < -MAXMOVE {
            self.thinkers[i].momx = -MAXMOVE;
        }
        if self.thinkers[i].momy > MAXMOVE {
            self.thinkers[i].momy = MAXMOVE;
        } else if self.thinkers[i].momy < -MAXMOVE {
            self.thinkers[i].momy = -MAXMOVE;
        }
        let mut xmove = self.thinkers[i].momx;
        let mut ymove = self.thinkers[i].momy;
        loop {
            let (ptryx, ptryy);
            if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
                ptryx = self.thinkers[i].x.wrapping_add(xmove / 2);
                ptryy = self.thinkers[i].y.wrapping_add(ymove / 2);
                xmove /= 2;
                ymove /= 2;
            } else {
                ptryx = self.thinkers[i].x.wrapping_add(xmove);
                ptryy = self.thinkers[i].y.wrapping_add(ymove);
                xmove = 0;
                ymove = 0;
            }
            if !self.p_try_move(mobj, ptryx, ptryy) {
                self.move_blocked(mobj, &mut xmove, &mut ymove);
            } else {
                self.thinkers[i].x = ptryx;
                self.thinkers[i].y = ptryy;
            }
            if xmove == 0 && ymove == 0 {
                break;
            }
        }
        if let Some(p) = self.thinkers[i].player {
            if self.players[p as usize].cheats & CF_NOMOMENTUM != 0 {
                self.thinkers[i].momx = 0;
                self.thinkers[i].momy = 0;
                return;
            }
        }
        if self.thinkers[i].flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
            return;
        }
        if self.thinkers[i].z > self.thinkers[i].floorz {
            return;
        }
        if self.thinkers[i].flags & MF_CORPSE != 0 {
            if self.thinkers[i].momx.abs() > FRACUNIT / 4
                || self.thinkers[i].momy.abs() > FRACUNIT / 4
            {
                let sec = self.subsector_sector(mobj);
                if sec.floorheight != self.thinkers[i].floorz {
                    return;
                }
            }
        }
        if self.thinkers[i].momx.abs() < STOPSPEED && self.thinkers[i].momy.abs() < STOPSPEED {
            let player_stopped = match self.thinkers[i].player {
                Some(p) => {
                    let cmd = &self.players[p as usize].cmd;
                    cmd.forwardmove == 0 && cmd.sidemove == 0
                }
                None => true,
            };
            if player_stopped {
                if let Some(p) = self.thinkers[i].player {
                    let _ = p;
                    let st = self.thinkers[i].state;
                    if st >= info::S_PLAY as i32 && st < info::S_PLAY_RUN1 as i32 + 4 {
                        self.p_set_mobj_state(mobj, info::S_PLAY);
                    }
                }
                self.thinkers[i].momx = 0;
                self.thinkers[i].momy = 0;
            } else {
                self.thinkers[i].momx = fixed_mul(self.thinkers[i].momx, FRICTION);
                self.thinkers[i].momy = fixed_mul(self.thinkers[i].momy, FRICTION);
            }
        } else {
            self.thinkers[i].momx = fixed_mul(self.thinkers[i].momx, FRICTION);
            self.thinkers[i].momy = fixed_mul(self.thinkers[i].momy, FRICTION);
        }
    }

    /// The `P_TryMove`-failed branch of `P_XYMovement`.
    fn move_blocked(&mut self, mobj: u32, xmove: &mut i32, ymove: &mut i32) {
        let i = mobj as usize;
        if self.thinkers[i].player.is_some() {
            self.p_slide_move(mobj);
        } else if self.thinkers[i].flags & MF_MISSILE != 0 {
            if let Some(cl) = self.ceilingline {
                let (back, sky) = {
                    let lvl = self.level.as_ref().unwrap();
                    (lvl.lines[cl].backsector, lvl.sectors[lvl.lines[cl].backsector.unwrap_or(0)].ceilingpic)
                };
                if let Some(b) = back {
                    if sky == crate::p_map::SKYFLATNUM {
                        self.p_remove_mobj(mobj);
                        *xmove = 0;
                        *ymove = 0;
                        return;
                    }
                }
            }
            self.p_explode_missile(mobj);
            *xmove = 0;
            *ymove = 0;
        } else {
            self.thinkers[i].momx = 0;
            self.thinkers[i].momy = 0;
        }
    }

    /// `P_ZMovement` (p_mobj.c).
    pub fn p_z_movement(&mut self, mobj: u32) {
        let i = mobj as usize;
        if let Some(p) = self.thinkers[i].player {
            let pi = p as usize;
            if self.thinkers[i].z < self.thinkers[i].floorz {
                self.players[pi].viewheight -= self.thinkers[i].floorz - self.thinkers[i].z;
                self.players[pi].deltaviewheight = (VIEWHEIGHT - self.players[pi].viewheight) >> 3;
            }
        }
        self.thinkers[i].z = self.thinkers[i].z.wrapping_add(self.thinkers[i].momz);
        if self.thinkers[i].flags & MF_FLOAT != 0 {
            if let Some(t) = self.thinkers[i].target {
                if self.thinkers[i].flags & (MF_SKULLFLY | MF_INFLOAT) == 0 {
                    let dist = p_aprox_distance(
                        self.thinkers[i].x.wrapping_sub(self.thinkers[t as usize].x),
                        self.thinkers[i].y.wrapping_sub(self.thinkers[t as usize].y),
                    );
                    let delta = (self.thinkers[t as usize].z
                        + (self.thinkers[t as usize].height >> 1))
                        .wrapping_sub(self.thinkers[i].z);
                    if delta < 0 && dist < -(delta * 3) {
                        self.thinkers[i].z -= FLOATSPEED;
                    } else if delta > 0 && dist < delta * 3 {
                        self.thinkers[i].z += FLOATSPEED;
                    }
                }
            }
        }
        if self.thinkers[i].z <= self.thinkers[i].floorz {
            let bounce = self.gameversion >= crate::stubs::exe_ultimate;
            if bounce && self.thinkers[i].flags & MF_SKULLFLY != 0 {
                self.thinkers[i].momz = -self.thinkers[i].momz;
            }
            if self.thinkers[i].momz < 0 {
                if let Some(p) = self.thinkers[i].player {
                    if self.thinkers[i].momz < -GRAVITY * 8 {
                        self.players[p as usize].deltaviewheight = self.thinkers[i].momz >> 3;
                        self.s_start_sound(i as i32, info::sfx_oof);
                    }
                }
                self.thinkers[i].momz = 0;
            }
            self.thinkers[i].z = self.thinkers[i].floorz;
            if !bounce && self.thinkers[i].flags & MF_SKULLFLY != 0 {
                self.thinkers[i].momz = -self.thinkers[i].momz;
            }
            if self.thinkers[i].flags & MF_MISSILE != 0 && self.thinkers[i].flags & MF_NOCLIP == 0 {
                self.p_explode_missile(mobj);
                return;
            }
        } else if self.thinkers[i].flags & MF_NOGRAVITY == 0 {
            if self.thinkers[i].momz == 0 {
                self.thinkers[i].momz = -GRAVITY * 2;
            } else {
                self.thinkers[i].momz -= GRAVITY;
            }
        }
        if self.thinkers[i].z.wrapping_add(self.thinkers[i].height) > self.thinkers[i].ceilingz {
            if self.thinkers[i].momz > 0 {
                self.thinkers[i].momz = 0;
            }
            self.thinkers[i].z = self.thinkers[i].ceilingz.wrapping_sub(self.thinkers[i].height);
            if self.thinkers[i].flags & MF_SKULLFLY != 0 {
                self.thinkers[i].momz = -self.thinkers[i].momz;
            }
            if self.thinkers[i].flags & MF_MISSILE != 0 && self.thinkers[i].flags & MF_NOCLIP == 0 {
                self.p_explode_missile(mobj);
            }
        }
    }

    /// `P_ExplodeMissile` (p_mobj.c).
    pub fn p_explode_missile(&mut self, mobj: u32) {
        let i = mobj as usize;
        self.thinkers[i].momx = 0;
        self.thinkers[i].momy = 0;
        self.thinkers[i].momz = 0;
        let death = MOBJINFO[self.thinkers[i].type_ as usize].deathstate;
        self.p_set_mobj_state(mobj, death as u16);
        self.thinkers[i].tics -= self.random.p_random() & 3;
        if self.thinkers[i].tics < 1 {
            self.thinkers[i].tics = 1;
        }
        self.thinkers[i].flags &= !MF_MISSILE;
        let deathsound = MOBJINFO[self.thinkers[i].type_ as usize].deathsound;
        if deathsound != 0 {
            self.s_start_sound(i as i32, deathsound);
        }
    }

    /// `P_SpawnPuff` (p_mobj.c).
    pub fn p_spawn_puff(&mut self, x: i32, y: i32, z: i32) -> u32 {
        let rz = (self.random.p_random() - self.random.p_random()) << 10;
        let th = self.p_spawn_mobj(x, y, z.wrapping_add(rz), MT_PUFF);
        self.thinkers[th as usize].momz = FRACUNIT;
        self.thinkers[th as usize].tics -= self.random.p_random() & 3;
        if self.thinkers[th as usize].tics < 1 {
            self.thinkers[th as usize].tics = 1;
        }
        if self.attackrange == MELEERANGE {
            self.p_set_mobj_state(th, info::S_PUFF3);
        }
        th
    }

    /// `P_SpawnBlood` (p_mobj.c).
    pub fn p_spawn_blood(&mut self, x: i32, y: i32, z: i32, damage: i32) -> u32 {
        let rz = (self.random.p_random() - self.random.p_random()) << 10;
        let th = self.p_spawn_mobj(x, y, z.wrapping_add(rz), MT_BLOOD);
        self.thinkers[th as usize].momz = FRACUNIT * 2;
        self.thinkers[th as usize].tics -= self.random.p_random() & 3;
        if self.thinkers[th as usize].tics < 1 {
            self.thinkers[th as usize].tics = 1;
        }
        if damage <= 12 && damage >= 9 {
            self.p_set_mobj_state(th, info::S_BLOOD2);
        } else if damage < 9 {
            self.p_set_mobj_state(th, info::S_BLOOD3);
        }
        th
    }

    /// `P_CheckMissileSpawn` (p_mobj.c).
    pub fn p_check_missile_spawn(&mut self, th: u32) {
        self.thinkers[th as usize].tics -= self.random.p_random() & 3;
        if self.thinkers[th as usize].tics < 1 {
            self.thinkers[th as usize].tics = 1;
        }
        self.thinkers[th as usize].x =
            self.thinkers[th as usize].x.wrapping_add(self.thinkers[th as usize].momx >> 1);
        self.thinkers[th as usize].y =
            self.thinkers[th as usize].y.wrapping_add(self.thinkers[th as usize].momy >> 1);
        self.thinkers[th as usize].z =
            self.thinkers[th as usize].z.wrapping_add(self.thinkers[th as usize].momz >> 1);
        if !self.p_try_move(th, self.thinkers[th as usize].x, self.thinkers[th as usize].y) {
            self.p_explode_missile(th);
        }
    }

    /// `P_SpawnMissile` (p_mobj.c).
    pub fn p_spawn_missile(&mut self, source: u32, dest: u32, type_: u16) -> u32 {
        let si = source as usize;
        let z = self.thinkers[si].z.wrapping_add(4 * 8 * FRACUNIT);
        let th = self.p_spawn_mobj(self.thinkers[si].x, self.thinkers[si].y, z, type_);
        let info = &MOBJINFO[type_ as usize];
        if info.seesound != 0 {
            self.s_start_sound(th as i32, info.seesound);
        }
        self.thinkers[th as usize].target = Some(source);
        let mut an = point_to_angle2(
            self.thinkers[si].x,
            self.thinkers[si].y,
            self.thinkers[dest as usize].x,
            self.thinkers[dest as usize].y,
        ) as i32;
        if self.thinkers[dest as usize].flags & info::MF_SHADOW != 0 {
            an = an.wrapping_add((self.random.p_random() - self.random.p_random()) << 20);
        }
        self.thinkers[th as usize].angle = an;
        let an19 = an >> ANGLETOFINESHIFT;
        self.thinkers[th as usize].momx = fixed_mul(info.speed, finecosine(an19));
        self.thinkers[th as usize].momy = fixed_mul(info.speed, finesine(an19));
        let dist = p_aprox_distance(
            self.thinkers[dest as usize].x.wrapping_sub(self.thinkers[si].x),
            self.thinkers[dest as usize].y.wrapping_sub(self.thinkers[si].y),
        );
        let dist = if dist < 1 { 1 } else { dist };
        self.thinkers[th as usize].momz =
            fixed_div(self.thinkers[dest as usize].z.wrapping_sub(self.thinkers[si].z), dist);
        self.p_check_missile_spawn(th);
        th
    }

    /// `P_SpawnPlayerMissile` (p_mobj.c).
    pub fn p_spawn_player_missile(&mut self, source: u32, type_: u16) -> u32 {
        let si = source as usize;
        let angle = self.thinkers[si].angle;
        let slope = self.p_aim_line_attack(source, angle, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            let an = angle.wrapping_add(1 << 26);
            let _ = self.p_aim_line_attack(source, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                let an2 = an.wrapping_sub(2 << 26);
                let _ = self.p_aim_line_attack(source, an2, 16 * 64 * FRACUNIT);
            }
        }
        let z = self.thinkers[si].z.wrapping_add(4 * 8 * FRACUNIT);
        let th = self.p_spawn_mobj(self.thinkers[si].x, self.thinkers[si].y, z, type_);
        let info = &MOBJINFO[type_ as usize];
        if info.seesound != 0 {
            self.s_start_sound(th as i32, info.seesound);
        }
        self.thinkers[th as usize].target = Some(source);
        self.thinkers[th as usize].angle = angle;
        let an19 = angle >> ANGLETOFINESHIFT;
        self.thinkers[th as usize].momx = fixed_mul(info.speed, finecosine(an19));
        self.thinkers[th as usize].momy = fixed_mul(info.speed, finesine(an19));
        self.thinkers[th as usize].momz = fixed_mul(info.speed, slope);
        self.p_check_missile_spawn(th);
        th
    }

    /// `P_NightmareRespawn` (p_mobj.c).
    pub fn p_nightmare_respawn(&mut self, mobj: u32) {
        let x = self.thinkers[mobj as usize].spawnpoint[0] << 16;
        let y = self.thinkers[mobj as usize].spawnpoint[1] << 16;
        if !self.p_check_position(mobj, x, y) {
            return;
        }
        let old_z = if self.thinkers[mobj as usize].flags & MF_SPAWNCEILING != 0 {
            ONCEILINGZ
        } else {
            ONFLOORZ
        };
        let fog = self.p_spawn_mobj(
            self.thinkers[mobj as usize].x,
            self.thinkers[mobj as usize].y,
            old_z,
            MT_TFOG,
        );
        self.s_start_sound(fog as i32, info::sfx_telept);
        let z = if self.thinkers[mobj as usize].flags & MF_SPAWNCEILING != 0 {
            ONCEILINGZ
        } else {
            ONFLOORZ
        };
        let type_ = self.thinkers[mobj as usize].type_ as u16;
        let amb = self.thinkers[mobj as usize].flags & MF_AMBUSH != 0;
        let mo = self.p_spawn_mobj(x, y, z, type_);
        self.thinkers[mo as usize].spawnpoint = self.thinkers[mobj as usize].spawnpoint;
        self.thinkers[mo as usize].angle =
            (ANG45 as i32).wrapping_mul(self.thinkers[mobj as usize].spawnpoint[2] / 45);
        if amb {
            self.thinkers[mo as usize].flags |= MF_AMBUSH;
        }
        self.thinkers[mo as usize].reactiontime = 18;
        self.p_remove_mobj(mobj);
    }

    /// `P_RespawnSpecials` (p_mobj.c), called from `P_Ticker`.
    pub fn p_respawn_specials(&mut self) {
        if self.deathmatch != 2 {
            return;
        }
        if self.iquehead == self.iquetail {
            return;
        }
        if self.leveltime.wrapping_sub(self.itemrespawntime[self.iquetail as usize]) < 30 * TICRATE {
            return;
        }
        let sp = self.itemrespawnque[self.iquetail as usize];
        let x = sp[0] << 16;
        let y = sp[1] << 16;
        let fog = self.p_spawn_mobj(x, y, ONFLOORZ, MT_IFOG);
        self.s_start_sound(fog as i32, info::sfx_itmbk);
        let mut type_: u16 = 0;
        for (idx, mi) in MOBJINFO.iter().enumerate() {
            if mi.doomednum == sp[3] {
                type_ = idx as u16;
                break;
            }
        }
        let z = if MOBJINFO[type_ as usize].flags & MF_SPAWNCEILING != 0 {
            ONCEILINGZ
        } else {
            ONFLOORZ
        };
        let mo = self.p_spawn_mobj(x, y, z, type_);
        self.thinkers[mo as usize].spawnpoint = sp;
        self.thinkers[mo as usize].angle = (ANG45 as i32).wrapping_mul(sp[2] / 45);
        self.iquetail = (self.iquetail + 1) & (ITEMQUESIZE - 1);
    }

    /// `P_SpawnMapThing` (p_mobj.c): spawn one `mapthing_t`.
    pub fn p_spawn_map_thing(&mut self, mt: &crate::p_setup::MapThing) -> Option<u32> {
        if mt.type_ == 11 {
            return None;
        }
        if mt.type_ <= 0 {
            return None;
        }
        if mt.type_ <= 4 {
            return self.p_spawn_player(mt);
        }
        if !self.netgame && mt.options & 16 != 0 {
            return None;
        }
        let bit = match self.gameskill {
            1 => 1,
            4 => 4,
            s => 1i32 << s.saturating_sub(1),
        };
        if mt.options & bit as i16 == 0 {
            return None;
        }
        let mut i: i32 = -1;
        for (idx, mi) in MOBJINFO.iter().enumerate() {
            if mi.doomednum == mt.type_ as i32 {
                i = idx as i32;
                break;
            }
        }
        if i == NUMMOBJTYPES as i32 || i < 0 {
            crate::engine::i_error("P_SpawnMapThing: unknown type");
        }
        if self.deathmatch != 0 && MOBJINFO[i as usize].flags & info::MF_NOTDMATCH != 0 {
            return None;
        }
        if self.nomonsters() && MOBJINFO[i as usize].flags & MF_COUNTKILL != 0 {
            return None;
        }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let z = if MOBJINFO[i as usize].flags & MF_SPAWNCEILING != 0 {
            ONCEILINGZ
        } else {
            ONFLOORZ
        };
        let mobj = self.p_spawn_mobj(x, y, z, i as u16);
        self.thinkers[mobj as usize].spawnpoint =
            [mt.x as i32, mt.y as i32, mt.angle as i32, mt.type_ as i32, mt.options as i32];
        if self.thinkers[mobj as usize].tics > 0 {
            self.thinkers[mobj as usize].tics =
                1 + self.random.p_random() % self.thinkers[mobj as usize].tics;
        }
        if MOBJINFO[i as usize].flags & MF_COUNTKILL != 0 {
            self.totalkills += 1;
        }
        if MOBJINFO[i as usize].flags & MF_COUNTITEM != 0 {
            self.totalitems += 1;
        }
        self.thinkers[mobj as usize].angle = (ANG45 as i32).wrapping_mul(mt.angle as i32 / 45);
        if mt.options & 1 != 0 {
            self.thinkers[mobj as usize].flags |= MF_AMBUSH;
        }
        Some(mobj)
    }

    /// `P_SpawnPlayer` (p_mobj.c).
    pub fn p_spawn_player(&mut self, mt: &crate::p_setup::MapThing) -> Option<u32> {
        if mt.type_ == 0 {
            return None;
        }
        let pidx = (mt.type_ - 1) as usize;
        if pidx >= MAXPLAYERS || !self.playeringame[pidx] {
            return None;
        }
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        let mobj = self.p_spawn_mobj(x, y, ONFLOORZ, info::MT_PLAYER);
        if mt.type_ > 1 {
            self.thinkers[mobj as usize].flags |= ((mt.type_ - 1) as i32) << MF_TRANSSHIFT;
        }
        self.thinkers[mobj as usize].player = Some(pidx as u32);
        self.players[pidx].health = self.thinkers[mobj as usize].health;
        self.thinkers[mobj as usize].health = self.players[pidx].health;
        self.players[pidx].mo = Some(mobj as i32);
        self.players[pidx].playerstate = PST_LIVE;
        self.players[pidx].refire = 0;
        self.players[pidx].message = None;
        self.players[pidx].damagecount = 0;
        self.players[pidx].bonuscount = 0;
        self.players[pidx].extralight = 0;
        self.players[pidx].fixedcolormap = 0;
        self.players[pidx].viewheight = VIEWHEIGHT;
        Some(mobj)
    }

    /// Helper: the sector a mobj's subsector belongs to.
    pub fn subsector_sector(&self, mobj: u32) -> crate::p_setup::Sector {
        let lvl = self.level.as_ref().unwrap();
        let ss = self.thinkers[mobj as usize].subsector.unwrap() as usize;
        lvl.sectors[lvl.subsectors[ss].sector.unwrap()].clone()
    }

    /// `nomonsters` cheat/skill flag (g_game.c).
    pub fn nomonsters(&self) -> bool {
        self.player_class & 1 != 0 || self.gameskill == 1
    }

    /// `P_Ticker` (g_game.c): advance `leveltime`, respawn dropped items,
    /// think each player, then each mobj thinker.
    ///
    /// The C walks the `thinking` linked list (newest-first); the port's
    /// `thinkers` Vec is in insertion order, so the per-tic order differs from
    /// the C's. This is a documented deviation (the state hash iterates the
    /// Vec); it does not affect a single mobj's stepping, only the relative
    /// order of independent thinkers within one tic.
    pub fn p_ticker(&mut self) {
        self.leveltime += 1;
        self.p_respawn_specials();
        for i in 0..crate::game::MAXPLAYERS {
            if self.playeringame[i] {
                self.p_player_think(i as u32);
            }
        }
        let order: Vec<u32> = (0..self.thinkers.len() as u32)
            .filter(|&i| self.thinkers[i as usize].is_mobj)
            .collect();
        for mobj in order {
            self.p_mobj_thinker(mobj);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Engine;

    /// `$DOOM_IWAD_DIR/freedoom1.wad`, else `/opt/freedoom/freedoom1.wad`.
    fn iwad() -> Option<std::path::PathBuf> {
        let mut cands = Vec::new();
        if let Ok(dir) = std::env::var("DOOM_IWAD_DIR") {
            cands.push(std::path::PathBuf::from(dir).join("freedoom1.wad"));
        }
        cands.push(std::path::PathBuf::from("/opt/freedoom/freedoom1.wad"));
        cands.into_iter().find(|p| p.is_file())
    }

    /// Load E1M1 with player 1 in game.
    fn e1m1() -> Engine {
        let path = iwad().expect("freedoom1.wad (set DOOM_IWAD_DIR)");
        let mut eng = Engine::new(vec![
            "doom".to_string(),
            "-iwad".to_string(),
            path.to_str().unwrap().to_string(),
        ]);
        eng.wads.add_file(path.to_str().unwrap()).expect("add iwad");
        eng.playeringame[0] = true;
        eng.gameskill = 3; // sk_medium: P_SpawnMapThing's skill bit needs >=1
        eng.load_level(1, 1, false);
        eng
    }

    #[test]
    fn e1m1_spawns_player() {
        let eng = e1m1();
        let mo = eng.players[0].mo.expect("player mo spawned");
        let t = &eng.thinkers[mo as usize];
        assert!(t.is_mobj);
        assert_eq!(t.type_, crate::info::MT_PLAYER as i32);
        // Player starts on the floor with the default view height.
        assert_eq!(t.z, t.floorz);
        assert_eq!(eng.players[0].viewheight, VIEWHEIGHT);
        assert_eq!(eng.players[0].playerstate, crate::game::PST_LIVE);
    }

    #[test]
    fn e1m1_forward_move_steps_player() {
        let mut eng = e1m1();
        let mo = eng.players[0].mo.unwrap() as usize;
        let (x0, y0) = (eng.thinkers[mo].x, eng.thinkers[mo].y);
        // One tic of forward movement.
        eng.players[0].cmd.forwardmove = 64;
        eng.p_ticker();
        let t = &eng.thinkers[mo];
        eprintln!("DBG x0={x0} x1={} y0={y0} y1={} momx={} momy={} state={} z={} floorz={} ceilingz={}", t.x, t.y, t.momx, t.momy, t.state, t.z, t.floorz, t.ceilingz);
        // The player accelerated forward and the state advanced to the run
        // cycle (S_PLAY_RUN1).
        assert_eq!(t.state, crate::info::S_PLAY_RUN1 as i32);
        assert!(t.x != x0 || t.y != y0, "player moved");
        // Momentum is non-zero after the thrust.
        assert!(t.momx != 0 || t.momy != 0);
    }

    #[test]
    fn e1m1_turn_changes_angle() {
        let mut eng = e1m1();
        let mo = eng.players[0].mo.unwrap() as usize;
        let a0 = eng.thinkers[mo].angle;
        eng.players[0].cmd.angleturn = 10;
        eng.p_ticker();
        assert_eq!(
            eng.thinkers[mo].angle,
            a0.wrapping_add(10 << 16),
            "angleturn<<16 applied"
        );
    }
}