//! `p_enemy.c`: enemy AI and every monster `A_*` action body.
//!
//! `P_RecursiveSound` / `P_NoiseAlert` flood the sector graph from the
//! emmitter's sector; the C reads `sec->lines[]` directly, the port walks
//! `Level::lines` and tests each line's front/back sector against `sec`.
//! `PIT_VileCheck` is dispatched through [`BlockPit::VileCheck`].
//!
//! `EV_DoDoor` / `EV_DoFloor` / `G_ExitLevel` are task 1771; the boss-death
//! and Keen-death paths call the 1771 stubs here.

use crate::engine::Engine;
use crate::info::{
    self, Action, MISSILERANGE, MOBJINFO, MT_ARACHPLAZ, MT_BABY, MT_BRUISER, MT_BRUISERSHOT,
    MT_CYBORG, MT_FATSO, MT_FATSHOT, MT_FIRE, MT_HEAD, MT_HEADSHOT, MT_KNIGHT, MT_PAIN, MT_SMOKE,
    MT_SPIDER, MT_SPAWNFIRE, MT_SPAWNSHOT, MT_SKULL, MT_SERGEANT, MT_SHADOWS, MT_TROOP,
    MT_TROOPSHOT, MT_TRACER, MT_UNDEAD, MT_VILE, MT_BOSSTARGET, MF_AMBUSH, MF_CORPSE, MF_FLOAT, MF_INFLOAT,
    MF_JUSTATTACKED, MF_JUSTHIT, MF_SHADOW, MF_SHOOTABLE, MF_SKULLFLY, MF_SOLID, S_NULL,
    S_VILE_HEAL1, S_BRAINEXPLODE1,
};
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::p_map::{ML_SOUNDBLOCK, ML_TWOSIDED};
use crate::p_maputl::{p_aprox_distance, BlockPit};
use crate::p_mobj::{FLOATSPEED, MELEERANGE};
use crate::p_setup::{FRACUNIT, MAPBLOCKSHIFT, MAXRADIUS};
use crate::tables_math::{
    finecosine, finesine, point_to_angle2, ANG180, ANG270, ANG90, ANGLETOFINESHIFT,
};

/// `FATSPREAD` (p_enemy.c).
pub const FATSPREAD: i32 = ANG90 as i32 / 8;
/// `SKULLSPEED` (p_enemy.c).
pub const SKULLSPEED: i32 = 20 * FRACUNIT;
/// `TRACEANGLE` (p_enemy.c).
pub const TRACEANGLE: i32 = 0xc000_0000u32 as i32;

/// `dirtype_t` (p_enemy.c).
pub const DI_EAST: i32 = 0;
pub const DI_NORTHEAST: i32 = 1;
pub const DI_NORTH: i32 = 2;
pub const DI_NORTHWEST: i32 = 3;
pub const DI_WEST: i32 = 4;
pub const DI_SOUTHWEST: i32 = 5;
pub const DI_SOUTH: i32 = 6;
pub const DI_SOUTHEAST: i32 = 7;
pub const DI_NODIR: i32 = 8;

/// `opposite[]` (p_enemy.c).
pub const OPPOSITE: [i32; 9] = [
    DI_WEST, DI_SOUTHWEST, DI_SOUTH, DI_SOUTHEAST, DI_EAST, DI_NORTHEAST, DI_NORTH, DI_NORTHWEST,
    DI_NODIR,
];

/// `diags[]` (p_enemy.c).
pub const DIAGS: [i32; 4] = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST];

/// `xspeed[8]` / `yspeed[8]` (p_enemy.c).
pub const XSPEED: [i32; 8] = [
    FRACUNIT,
    47000,
    0,
    -47000,
    -FRACUNIT,
    -47000,
    0,
    47000,
];
pub const YSPEED: [i32; 8] = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000];

impl Engine {
    // ---- P_RecursiveSound / P_NoiseAlert ----

    /// `P_RecursiveSound` (p_enemy.c).
    fn p_recursive_sound(&mut self, sec: usize, soundblocks: i32) {
        let (validcount, soundtraversed) = {
            let lvl = self.level.as_ref().unwrap();
            (lvl.sectors[sec].validcount, lvl.sectors[sec].soundtraversed)
        };
        if validcount == self.validcount && soundtraversed <= soundblocks + 1 {
            return;
        }
        let lines: Vec<usize> = {
            let lvl = self.level.as_ref().unwrap();
            (0..lvl.lines.len())
                .filter(|&li| {
                    let ld = &lvl.lines[li];
                    ld.frontsector == Some(sec) || ld.backsector == Some(sec)
                })
                .collect()
        };
        for li in lines {
            let (flags, sidenum0, sidenum1) = {
                let lvl = self.level.as_ref().unwrap();
                (
                    lvl.lines[li].flags,
                    lvl.lines[li].sidenum[0],
                    lvl.lines[li].sidenum[1],
                )
            };
            if flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.p_line_opening(li);
            if self.openrange <= 0 {
                continue;
            }
            let other = {
                let lvl = self.level.as_ref().unwrap();
                let s0 = lvl.sides[sidenum0 as usize].sector.unwrap();
                let s1 = lvl.sides[sidenum1 as usize].sector.unwrap();
                if s0 == sec {
                    s1
                } else {
                    s0
                }
            };
            if flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.p_recursive_sound(other, 1);
                }
            } else {
                self.p_recursive_sound(other, soundblocks);
            }
        }
        let lvl = self.level.as_mut().unwrap();
        lvl.sectors[sec].validcount = self.validcount;
        lvl.sectors[sec].soundtraversed = soundblocks + 1;
        lvl.sectors[sec].soundtarget = self.soundtarget;
    }

    /// `P_NoiseAlert` (p_enemy.c).
    pub fn p_noise_alert(&mut self, target: u32, emmiter: u32) {
        self.soundtarget = Some(target);
        self.validcount += 1;
        let sec = {
            let lvl = self.level.as_ref().unwrap();
            lvl.subsectors[self.thinkers[emmiter as usize].subsector.unwrap() as usize]
                .sector
                .unwrap()
        };
        self.p_recursive_sound(sec, 0);
    }

    // ---- P_CheckMeleeRange / P_CheckMissileRange ----

    /// `P_CheckMeleeRange` (p_enemy.c).
    pub fn p_check_melee_range(&mut self, actor: u32) -> bool {
        let target = match self.thinkers[actor as usize].target {
            Some(t) => t,
            None => return false,
        };
        let dist = p_aprox_distance(
            self.thinkers[target as usize].x.wrapping_sub(self.thinkers[actor as usize].x),
            self.thinkers[target as usize].y.wrapping_sub(self.thinkers[actor as usize].y),
        );
        if dist
            >= MELEERANGE
                - 20 * FRACUNIT
                + MOBJINFO[self.thinkers[target as usize].type_ as usize].radius
        {
            return false;
        }
        self.p_check_sight(actor, target)
    }

    /// `P_CheckMissileRange` (p_enemy.c).
    pub fn p_check_missile_range(&mut self, actor: u32) -> bool {
        let ai = actor as usize;
        let target = match self.thinkers[ai].target {
            Some(t) => t,
            None => return false,
        };
        if !self.p_check_sight(actor, target) {
            return false;
        }
        if self.thinkers[ai].flags & MF_JUSTHIT != 0 {
            self.thinkers[ai].flags &= !MF_JUSTHIT;
            return true;
        }
        if self.thinkers[ai].reactiontime != 0 {
            return false;
        }
        let type_ = self.thinkers[ai].type_;
        let mut dist = p_aprox_distance(
            self.thinkers[ai].x.wrapping_sub(self.thinkers[target as usize].x),
            self.thinkers[ai].y.wrapping_sub(self.thinkers[target as usize].y),
        ) - 64 * FRACUNIT;
        if MOBJINFO[type_ as usize].meleestate == S_NULL as i32 {
            dist -= 128 * FRACUNIT;
        }
        dist >>= 16;
        if type_ == MT_VILE as i32 && dist > 14 * 64 {
            return false;
        }
        if type_ == MT_UNDEAD as i32 {
            if dist < 196 {
                return false;
            }
            dist >>= 1;
        }
        if type_ == MT_CYBORG as i32 || type_ == MT_SPIDER as i32 || type_ == MT_SKULL as i32 {
            dist >>= 1;
        }
        if dist > 200 {
            dist = 200;
        }
        if type_ == MT_CYBORG as i32 && dist > 160 {
            dist = 160;
        }
        self.random.p_random() >= dist
    }

    // ---- P_Move / P_TryWalk / P_NewChaseDir ----

    /// `P_Move` (p_enemy.c).
    pub fn p_move(&mut self, actor: u32) -> bool {
        let ai = actor as usize;
        if self.thinkers[ai].movedir == DI_NODIR {
            return false;
        }
        let speed = MOBJINFO[self.thinkers[ai].type_ as usize].speed;
        let dir = self.thinkers[ai].movedir as usize;
        let tryx = self.thinkers[ai].x.wrapping_add(fixed_mul(speed, XSPEED[dir]));
        let tryy = self.thinkers[ai].y.wrapping_add(fixed_mul(speed, YSPEED[dir]));
        if !self.p_try_move(actor, tryx, tryy) {
            if self.thinkers[ai].flags & MF_FLOAT != 0 && self.floatok {
                if self.thinkers[ai].z < self.tmfloorz {
                    self.thinkers[ai].z += FLOATSPEED;
                } else {
                    self.thinkers[ai].z -= FLOATSPEED;
                }
                self.thinkers[ai].flags |= MF_INFLOAT;
                return true;
            }
            if self.numspechit == 0 {
                return false;
            }
            self.thinkers[ai].movedir = DI_NODIR;
            let mut good = false;
            while self.numspechit > 0 {
                self.numspechit -= 1;
                let ld = self.spechit[self.numspechit as usize];
                if self.p_use_special_line(actor, ld, 0) {
                    good = true;
                }
            }
            return good;
        }
        self.thinkers[ai].flags &= !MF_INFLOAT;
        if self.thinkers[ai].flags & MF_FLOAT == 0 {
            self.thinkers[ai].z = self.thinkers[ai].floorz;
        }
        true
    }

    /// `P_TryWalk` (p_enemy.c).
    pub fn p_try_walk(&mut self, actor: u32) -> bool {
        if !self.p_move(actor) {
            return false;
        }
        self.thinkers[actor as usize].movecount = self.random.p_random() & 15;
        true
    }

    /// `P_NewChaseDir` (p_enemy.c).
    pub fn p_new_chase_dir(&mut self, actor: u32) {
        let ai = actor as usize;
        let target = match self.thinkers[ai].target {
            Some(t) => t,
            None => crate::engine::i_error("P_NewChaseDir: called with no target"),
        };
        let olddir = self.thinkers[ai].movedir;
        let turnaround = OPPOSITE[olddir as usize];
        let deltax = self.thinkers[target as usize].x.wrapping_sub(self.thinkers[ai].x);
        let deltay = self.thinkers[target as usize].y.wrapping_sub(self.thinkers[ai].y);
        let d1 = if deltax > 10 * FRACUNIT {
            DI_EAST
        } else if deltax < -10 * FRACUNIT {
            DI_WEST
        } else {
            DI_NODIR
        };
        let d2 = if deltay < -10 * FRACUNIT {
            DI_SOUTH
        } else if deltay > 10 * FRACUNIT {
            DI_NORTH
        } else {
            DI_NODIR
        };
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let idx = ((deltay < 0) as i32) * 2 + (deltax > 0) as i32;
            self.thinkers[ai].movedir = DIAGS[idx as usize];
            if self.thinkers[ai].movedir != turnaround && self.p_try_walk(actor) {
                return;
            }
        }
        let (mut d1, mut d2) = if self.random.p_random() > 200 || deltay.abs() > deltax.abs() {
            (d2, d1)
        } else {
            (d1, d2)
        };
        if d1 == turnaround {
            d1 = DI_NODIR;
        }
        if d2 == turnaround {
            d2 = DI_NODIR;
        }
        if d1 != DI_NODIR {
            self.thinkers[ai].movedir = d1;
            if self.p_try_walk(actor) {
                return;
            }
        }
        if d2 != DI_NODIR {
            self.thinkers[ai].movedir = d2;
            if self.p_try_walk(actor) {
                return;
            }
        }
        if olddir != DI_NODIR {
            self.thinkers[ai].movedir = olddir;
            if self.p_try_walk(actor) {
                return;
            }
        }
        if self.random.p_random() & 1 != 0 {
            for tdir in DI_EAST..=DI_SOUTHEAST {
                if tdir != turnaround {
                    self.thinkers[ai].movedir = tdir;
                    if self.p_try_walk(actor) {
                        return;
                    }
                }
            }
        } else {
            for tdir in (DI_EAST..=DI_SOUTHEAST).rev() {
                if tdir != turnaround {
                    self.thinkers[ai].movedir = tdir;
                    if self.p_try_walk(actor) {
                        return;
                    }
                }
            }
        }
        if turnaround != DI_NODIR {
            self.thinkers[ai].movedir = turnaround;
            if self.p_try_walk(actor) {
                return;
            }
        }
        self.thinkers[ai].movedir = DI_NODIR;
    }

    // ---- P_LookForPlayers ----

    /// `P_LookForPlayers` (p_enemy.c).
    pub fn p_look_for_players(&mut self, actor: u32, allaround: bool) -> bool {
        let ai = actor as usize;
        let mut c = 0;
        let stop = (self.lastlook - 1) & 3;
        loop {
            self.lastlook = (self.lastlook + 1) & 3;
            if !self.playeringame[self.lastlook as usize] {
                continue;
            }
            c += 1;
            if c == 3 || self.lastlook == stop {
                return false;
            }
            let p = self.lastlook as usize;
            if self.players[p].health <= 0 {
                continue;
            }
            let mo = match self.players[p].mo {
                Some(m) => m as u32,
                None => continue,
            };
            if !self.p_check_sight(actor, mo) {
                continue;
            }
            if !allaround {
                let an = point_to_angle2(
                    self.thinkers[ai].x,
                    self.thinkers[ai].y,
                    self.thinkers[mo as usize].x,
                    self.thinkers[mo as usize].y,
                ) as i32;
                let an = an.wrapping_sub(self.thinkers[ai].angle);
                if an > ANG90 as i32 && an < ANG270 as i32 {
                    let dist = p_aprox_distance(
                        self.thinkers[mo as usize].x.wrapping_sub(self.thinkers[ai].x),
                        self.thinkers[mo as usize].y.wrapping_sub(self.thinkers[ai].y),
                    );
                    if dist > MELEERANGE {
                        continue;
                    }
                }
            }
            self.thinkers[ai].target = Some(mo);
            return true;
        }
    }

    // ---- PIT_VileCheck ----

    /// `PIT_VileCheck` (p_enemy.c), dispatched via [`BlockPit::VileCheck`].
    pub(crate) fn pit_vile_check(&mut self, thing: u32) -> bool {
        let ti = thing as usize;
        if self.thinkers[ti].flags & MF_CORPSE == 0 {
            return true;
        }
        if self.thinkers[ti].tics != -1 {
            return true;
        }
        let type_ = self.thinkers[ti].type_;
        if MOBJINFO[type_ as usize].raisestate == S_NULL as i32 {
            return true;
        }
        let maxdist =
            MOBJINFO[type_ as usize].radius + MOBJINFO[MT_VILE as usize].radius;
        if (self.thinkers[ti].x.wrapping_sub(self.viletryx)).abs() > maxdist
            || (self.thinkers[ti].y.wrapping_sub(self.viletryy)).abs() > maxdist
        {
            return true;
        }
        self.corpsehit = Some(thing);
        self.thinkers[ti].momx = 0;
        self.thinkers[ti].momy = 0;
        self.thinkers[ti].height <<= 2;
        let check = self.p_check_position(thing, self.thinkers[ti].x, self.thinkers[ti].y);
        self.thinkers[ti].height >>= 2;
        !check
    }

    // ---- A_Look / A_Chase ----

    /// `A_Look` (p_enemy.c).
    pub fn a_look(&mut self, actor: u32) {
        let ai = actor as usize;
        self.thinkers[ai].threshold = 0;
        let targ = {
            let lvl = self.level.as_ref().unwrap();
            let sec = lvl.subsectors[self.thinkers[ai].subsector.unwrap() as usize]
                .sector
                .unwrap();
            lvl.sectors[sec].soundtarget
        };
        if let Some(t) = targ {
            if self.thinkers[t as usize].flags & MF_SHOOTABLE != 0 {
                self.thinkers[ai].target = Some(t);
                let sees = if self.thinkers[ai].flags & MF_AMBUSH != 0 {
                    self.p_check_sight(actor, t)
                } else {
                    true
                };
                if sees {
                    self.a_look_seeyou(actor);
                    return;
                }
            }
        }
        if !self.p_look_for_players(actor, false) {
            return;
        }
        self.a_look_seeyou(actor);
    }

    /// The `seeyou:` label of `A_Look`.
    fn a_look_seeyou(&mut self, actor: u32) {
        let ai = actor as usize;
        let info = &MOBJINFO[self.thinkers[ai].type_ as usize];
        if info.seesound != 0 {
            let sound = match info.seesound {
                s if s == info::sfx_posit1
                    || s == info::sfx_posit1 + 1
                    || s == info::sfx_posit1 + 2 =>
                {
                    info::sfx_posit1 + self.random.p_random() % 3
                }
                s if s == info::sfx_bgsit1 || s == info::sfx_bgsit1 + 1 => {
                    info::sfx_bgsit1 + self.random.p_random() % 2
                }
                s => s,
            };
            if self.thinkers[ai].type_ == MT_SPIDER as i32
                || self.thinkers[ai].type_ == MT_CYBORG as i32
            {
                self.s_start_sound(-1, sound);
            } else {
                self.s_start_sound(ai as i32, sound);
            }
        }
        self.p_set_mobj_state(actor, info.seestate as u16);
    }

    /// `A_Chase` (p_enemy.c).
    pub fn a_chase(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.thinkers[ai].reactiontime != 0 {
            self.thinkers[ai].reactiontime -= 1;
        }
        if self.thinkers[ai].threshold != 0 {
            let dead = match self.thinkers[ai].target {
                Some(t) => self.thinkers[t as usize].health <= 0,
                None => true,
            };
            if dead {
                self.thinkers[ai].threshold = 0;
            } else {
                self.thinkers[ai].threshold -= 1;
            }
        }
        if self.thinkers[ai].movedir < 8 {
            self.thinkers[ai].angle &= 7 << 29;
            let delta = self.thinkers[ai].angle.wrapping_sub(self.thinkers[ai].movedir << 29);
            if delta > 0 {
                self.thinkers[ai].angle -= ANG90 as i32 / 2;
            } else if delta < 0 {
                self.thinkers[ai].angle += ANG90 as i32 / 2;
            }
        }
        let target = self.thinkers[ai].target;
        let shootable = match target {
            Some(t) => self.thinkers[t as usize].flags & MF_SHOOTABLE != 0,
            None => false,
        };
        if target.is_none() || !shootable {
            if self.p_look_for_players(actor, true) {
                return;
            }
            let spawn = MOBJINFO[self.thinkers[ai].type_ as usize].spawnstate;
            self.p_set_mobj_state(actor, spawn as u16);
            return;
        }
        if self.thinkers[ai].flags & MF_JUSTATTACKED != 0 {
            self.thinkers[ai].flags &= !MF_JUSTATTACKED;
            if self.gameskill != 4 && !self.fastparm {
                self.p_new_chase_dir(actor);
            }
            return;
        }
        let info = &MOBJINFO[self.thinkers[ai].type_ as usize];
        if info.meleestate != S_NULL as i32 && self.p_check_melee_range(actor) {
            if info.attacksound != 0 {
                self.s_start_sound(ai as i32, info.attacksound);
            }
            self.p_set_mobj_state(actor, info.meleestate as u16);
            return;
        }
        if info.missilestate != S_NULL as i32 {
            if self.gameskill < 4 && !self.fastparm && self.thinkers[ai].movecount != 0 {
                // nomissile
            } else if self.p_check_missile_range(actor) {
                self.p_set_mobj_state(actor, info.missilestate as u16);
                self.thinkers[ai].flags |= MF_JUSTATTACKED;
                return;
            }
        }
        if self.netgame && self.thinkers[ai].threshold == 0 {
            if !self.p_check_sight(actor, target.unwrap()) && self.p_look_for_players(actor, true) {
                return;
            }
        }
        self.thinkers[ai].movecount -= 1;
        if self.thinkers[ai].movecount < 0 || !self.p_move(actor) {
            self.p_new_chase_dir(actor);
        }
        if info.activesound != 0 && self.random.p_random() < 3 {
            self.s_start_sound(ai as i32, info.activesound);
        }
    }

    // ---- A_FaceTarget ----

    /// `A_FaceTarget` (p_enemy.c).
    pub fn a_face_target(&mut self, actor: u32) {
        let ai = actor as usize;
        let target = match self.thinkers[ai].target {
            Some(t) => t,
            None => return,
        };
        self.thinkers[ai].flags &= !MF_AMBUSH;
        let mut angle = point_to_angle2(
            self.thinkers[ai].x,
            self.thinkers[ai].y,
            self.thinkers[target as usize].x,
            self.thinkers[target as usize].y,
        ) as i32;
        if self.thinkers[target as usize].flags & MF_SHADOW != 0 {
            angle = angle.wrapping_add((self.random.p_random() - self.random.p_random()) << 21);
        }
        self.thinkers[ai].angle = angle;
    }

    // ---- projectile attacks ----

    /// `A_PosAttack` (p_enemy.c).
    pub fn a_pos_attack(&mut self, actor: u32) {
        if self.thinkers[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let angle = self.thinkers[actor as usize].angle;
        let slope = self.p_aim_line_attack(actor, angle, MISSILERANGE);
        self.s_start_sound(actor as i32, info::sfx_pistol);
        let angle = angle.wrapping_add((self.random.p_random() - self.random.p_random()) << 20);
        let damage = ((self.random.p_random() % 5) + 1) * 3;
        self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    /// `A_SPosAttack` (p_enemy.c).
    pub fn a_spos_attack(&mut self, actor: u32) {
        if self.thinkers[actor as usize].target.is_none() {
            return;
        }
        self.s_start_sound(actor as i32, info::sfx_shotgn);
        self.a_face_target(actor);
        let bangle = self.thinkers[actor as usize].angle;
        let slope = self.p_aim_line_attack(actor, bangle, MISSILERANGE);
        for _ in 0..3 {
            let angle = bangle.wrapping_add((self.random.p_random() - self.random.p_random()) << 20);
            let damage = ((self.random.p_random() % 5) + 1) * 3;
            self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
        }
    }

    /// `A_CPosAttack` (p_enemy.c).
    pub fn a_cpos_attack(&mut self, actor: u32) {
        if self.thinkers[actor as usize].target.is_none() {
            return;
        }
        self.s_start_sound(actor as i32, info::sfx_shotgn);
        self.a_face_target(actor);
        let bangle = self.thinkers[actor as usize].angle;
        let slope = self.p_aim_line_attack(actor, bangle, MISSILERANGE);
        let angle = bangle.wrapping_add((self.random.p_random() - self.random.p_random()) << 20);
        let damage = ((self.random.p_random() % 5) + 1) * 3;
        self.p_line_attack(actor, angle, MISSILERANGE, slope, damage);
    }

    /// `A_CPosRefire` (p_enemy.c).
    pub fn a_cpos_refire(&mut self, actor: u32) {
        self.a_face_target(actor);
        if self.random.p_random() < 40 {
            return;
        }
        self.refire_check_see(actor);
    }

    /// `A_SpidRefire` (p_enemy.c).
    pub fn a_spid_refire(&mut self, actor: u32) {
        self.a_face_target(actor);
        if self.random.p_random() < 10 {
            return;
        }
        self.refire_check_see(actor);
    }

    /// The shared tail of `A_CPosRefire` / `A_SpidRefire`.
    fn refire_check_see(&mut self, actor: u32) {
        let ai = actor as usize;
        let dead = match self.thinkers[ai].target {
            Some(t) => self.thinkers[t as usize].health <= 0
                || !self.p_check_sight(actor, t),
            None => true,
        };
        if dead {
            let see = MOBJINFO[self.thinkers[ai].type_ as usize].seestate;
            self.p_set_mobj_state(actor, see as u16);
        }
    }

    /// `A_BspiAttack` (p_enemy.c).
    pub fn a_bspi_attack(&mut self, actor: u32) {
        if self.thinkers[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.p_spawn_missile(actor, self.thinkers[actor as usize].target.unwrap(), MT_ARACHPLAZ);
    }

    /// `A_TroopAttack` (p_enemy.c).
    pub fn a_troop_attack(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.thinkers[ai].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.p_check_melee_range(actor) {
            self.s_start_sound(ai as i32, info::sfx_claw);
            let damage = (self.random.p_random() % 8 + 1) * 3;
            self.p_damage_mobj(self.thinkers[ai].target.unwrap(), Some(actor), Some(actor), damage);
            return;
        }
        self.p_spawn_missile(actor, self.thinkers[ai].target.unwrap(), MT_TROOPSHOT);
    }

    /// `A_SargAttack` (p_enemy.c).
    pub fn a_sarg_attack(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.thinkers[ai].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.p_check_melee_range(actor) {
            let damage = (self.random.p_random() % 10 + 1) * 4;
            self.p_damage_mobj(self.thinkers[ai].target.unwrap(), Some(actor), Some(actor), damage);
        }
    }

    /// `A_HeadAttack` (p_enemy.c).
    pub fn a_head_attack(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.thinkers[ai].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.p_check_melee_range(actor) {
            let damage = (self.random.p_random() % 6 + 1) * 10;
            self.p_damage_mobj(self.thinkers[ai].target.unwrap(), Some(actor), Some(actor), damage);
            return;
        }
        self.p_spawn_missile(actor, self.thinkers[ai].target.unwrap(), MT_HEADSHOT);
    }

    /// `A_CyberAttack` (p_enemy.c).
    pub fn a_cyber_attack(&mut self, actor: u32) {
        if self.thinkers[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.p_spawn_missile(actor, self.thinkers[actor as usize].target.unwrap(), info::MT_ROCKET);
    }

    /// `A_BruisAttack` (p_enemy.c).
    pub fn a_bruis_attack(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.thinkers[ai].target.is_none() {
            return;
        }
        if self.p_check_melee_range(actor) {
            self.s_start_sound(ai as i32, info::sfx_claw);
            let damage = (self.random.p_random() % 8 + 1) * 10;
            self.p_damage_mobj(self.thinkers[ai].target.unwrap(), Some(actor), Some(actor), damage);
            return;
        }
        self.p_spawn_missile(actor, self.thinkers[ai].target.unwrap(), MT_BRUISERSHOT);
    }

    /// `A_SkelMissile` (p_enemy.c).
    pub fn a_skel_missile(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.thinkers[ai].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.thinkers[ai].z += 16 * FRACUNIT;
        let mo = self.p_spawn_missile(actor, self.thinkers[ai].target.unwrap(), MT_TRACER);
        self.thinkers[ai].z -= 16 * FRACUNIT;
        let x = self.thinkers[mo as usize].x.wrapping_add(self.thinkers[mo as usize].momx);
        let y = self.thinkers[mo as usize].y.wrapping_add(self.thinkers[mo as usize].momy);
        self.thinkers[mo as usize].x = x;
        self.thinkers[mo as usize].y = y;
        self.thinkers[mo as usize].tracer = self.thinkers[ai].target;
    }

    /// `A_Tracer` (p_enemy.c).
    pub fn a_tracer(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.gametic & 3 != 0 {
            return;
        }
        self.p_spawn_puff(self.thinkers[ai].x, self.thinkers[ai].y, self.thinkers[ai].z);
        let th = self.p_spawn_mobj(
            self.thinkers[ai].x.wrapping_sub(self.thinkers[ai].momx),
            self.thinkers[ai].y.wrapping_sub(self.thinkers[ai].momy),
            self.thinkers[ai].z,
            MT_SMOKE,
        );
        self.thinkers[th as usize].momz = FRACUNIT;
        self.thinkers[th as usize].tics -= self.random.p_random() & 3;
        if self.thinkers[th as usize].tics < 1 {
            self.thinkers[th as usize].tics = 1;
        }
        let dest = match self.thinkers[ai].tracer {
            Some(d) if self.thinkers[d as usize].health > 0 => d,
            _ => return,
        };
        let exact = point_to_angle2(
            self.thinkers[ai].x,
            self.thinkers[ai].y,
            self.thinkers[dest as usize].x,
            self.thinkers[dest as usize].y,
        ) as i32;
        if exact != self.thinkers[ai].angle {
            if (exact.wrapping_sub(self.thinkers[ai].angle)) > 0x8000_0000u32 as i32 {
                self.thinkers[ai].angle = self.thinkers[ai].angle.wrapping_sub(TRACEANGLE);
                if (exact.wrapping_sub(self.thinkers[ai].angle)) < 0x8000_0000u32 as i32 {
                    self.thinkers[ai].angle = exact;
                }
            } else {
                self.thinkers[ai].angle = self.thinkers[ai].angle.wrapping_add(TRACEANGLE);
                if (exact.wrapping_sub(self.thinkers[ai].angle)) > 0x8000_0000u32 as i32 {
                    self.thinkers[ai].angle = exact;
                }
            }
        }
        let exact = self.thinkers[ai].angle >> ANGLETOFINESHIFT;
        let speed = MOBJINFO[self.thinkers[ai].type_ as usize].speed;
        self.thinkers[ai].momx = fixed_mul(speed, finecosine(exact));
        self.thinkers[ai].momy = fixed_mul(speed, finesine(exact));
        let mut dist = p_aprox_distance(
            self.thinkers[dest as usize].x.wrapping_sub(self.thinkers[ai].x),
            self.thinkers[dest as usize].y.wrapping_sub(self.thinkers[ai].y),
        );
        dist = fixed_div(dist, speed);
        if dist < 1 {
            dist = 1;
        }
        let slope = fixed_div(
            self.thinkers[dest as usize].z.wrapping_add(40 * FRACUNIT).wrapping_sub(self.thinkers[ai].z),
            dist,
        );
        if slope < self.thinkers[ai].momz {
            self.thinkers[ai].momz -= FRACUNIT / 8;
        } else {
            self.thinkers[ai].momz += FRACUNIT / 8;
        }
    }

    /// `A_SkelWhoosh` (p_enemy.c).
    pub fn a_skel_whoosh(&mut self, actor: u32) {
        if self.thinkers[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        self.s_start_sound(actor as i32, info::sfx_skeswg);
    }

    /// `A_SkelFist` (p_enemy.c).
    pub fn a_skel_fist(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.thinkers[ai].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        if self.p_check_melee_range(actor) {
            let damage = (self.random.p_random() % 10 + 1) * 6;
            self.s_start_sound(ai as i32, info::sfx_skepch);
            self.p_damage_mobj(self.thinkers[ai].target.unwrap(), Some(actor), Some(actor), damage);
        }
    }

    // ---- Arch-vile ----

    /// `A_VileChase` (p_enemy.c).
    pub fn a_vile_chase(&mut self, actor: u32) {
        let ai = actor as usize;
        if self.thinkers[ai].movedir != DI_NODIR {
            let speed = MOBJINFO[self.thinkers[ai].type_ as usize].speed;
            let dir = self.thinkers[ai].movedir as usize;
            self.viletryx =
                self.thinkers[ai].x.wrapping_add(fixed_mul(speed, XSPEED[dir]));
            self.viletryy =
                self.thinkers[ai].y.wrapping_add(fixed_mul(speed, YSPEED[dir]));
            let (orgx, ory) = {
                let bm = &self.level.as_ref().unwrap().blockmap;
                (bm.orgx, bm.ory)
            };
            let xl = (self.viletryx.wrapping_sub(orgx).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let xh = (self.viletryx.wrapping_sub(orgx).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yl = (self.viletryy.wrapping_sub(ory).wrapping_sub(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            let yh = (self.viletryy.wrapping_sub(ory).wrapping_add(MAXRADIUS * 2)) >> MAPBLOCKSHIFT;
            self.vileobj = Some(actor);
            for by in yl..=yh {
                for bx in xl..=xh {
                    if !self.p_block_things_iterator(bx, by, BlockPit::VileCheck) {
                        let temp = self.thinkers[ai].target;
                        let ch = self.corpsehit.unwrap();
                        self.thinkers[ai].target = Some(ch);
                        self.a_face_target(actor);
                        self.thinkers[ai].target = temp;
                        self.p_set_mobj_state(actor, S_VILE_HEAL1);
                        self.s_start_sound(ch as i32, info::sfx_slop);
                        let info = &MOBJINFO[self.thinkers[ch as usize].type_ as usize];
                        let raisestate = info.raisestate;
                        let flags = info.flags;
                        let spawnhealth = info.spawnhealth;
                        self.p_set_mobj_state(ch, raisestate as u16);
                        self.thinkers[ch as usize].height <<= 2;
                        self.thinkers[ch as usize].flags = flags;
                        self.thinkers[ch as usize].health = spawnhealth;
                        self.thinkers[ch as usize].target = None;
                        return;
                    }
                }
            }
        }
        self.a_chase(actor);
    }

    /// `A_VileStart` (p_enemy.c).
    pub fn a_vile_start(&mut self, actor: u32) {
        self.s_start_sound(actor as i32, info::sfx_vilatk);
    }

    /// `A_Fire` (p_enemy.c).
    pub fn a_fire(&mut self, actor: u32) {
        let ai = actor as usize;
        let dest = match self.thinkers[ai].tracer {
            Some(d) => d,
            None => return,
        };
        let target = self.p_subst_null_mobj(self.thinkers[ai].target);
        if !self.p_check_sight(target, dest) {
            return;
        }
        let an = self.thinkers[dest as usize].angle >> ANGLETOFINESHIFT;
        self.p_unset_thing_position(actor);
        self.thinkers[ai].x =
            self.thinkers[dest as usize].x.wrapping_add(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.thinkers[ai].y =
            self.thinkers[dest as usize].y.wrapping_add(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.thinkers[ai].z = self.thinkers[dest as usize].z;
        self.p_set_thing_position(actor);
    }

    /// `P_SubstNullMobj` (p_enemy.c helper).
    pub fn p_subst_null_mobj(&mut self, mo: Option<u32>) -> u32 {
        match mo {
            Some(m) => m,
            None => self.players[self.consoleplayer as usize].mo.unwrap() as u32,
        }
    }

    /// `A_StartFire` / `A_FireCrackle` (p_enemy.c).
    pub fn a_start_fire(&mut self, actor: u32) {
        self.s_start_sound(actor as i32, info::sfx_flamst);
        self.a_fire(actor);
    }

    pub fn a_fire_crackle(&mut self, actor: u32) {
        self.s_start_sound(actor as i32, info::sfx_flame);
        self.a_fire(actor);
    }

    /// `A_VileTarget` (p_enemy.c).
    pub fn a_vile_target(&mut self, actor: u32) {
        let ai = actor as usize;
        let target = match self.thinkers[ai].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        let fog = self.p_spawn_mobj(
            self.thinkers[target as usize].x,
            self.thinkers[target as usize].x,
            self.thinkers[target as usize].z,
            MT_FIRE,
        );
        self.thinkers[ai].tracer = Some(fog);
        self.thinkers[fog as usize].target = Some(actor);
        self.thinkers[fog as usize].tracer = self.thinkers[ai].target;
        self.a_fire(fog);
    }

    /// `A_VileAttack` (p_enemy.c).
    pub fn a_vile_attack(&mut self, actor: u32) {
        let ai = actor as usize;
        let target = match self.thinkers[ai].target {
            Some(t) => t,
            None => return,
        };
        self.a_face_target(actor);
        if !self.p_check_sight(actor, target) {
            return;
        }
        self.s_start_sound(ai as i32, info::sfx_barexp);
        self.p_damage_mobj(target, Some(actor), Some(actor), 20);
        let mass = MOBJINFO[self.thinkers[target as usize].type_ as usize].mass;
        self.thinkers[target as usize].momz = fixed_div(1000 * FRACUNIT, mass);
        let an = self.thinkers[ai].angle >> ANGLETOFINESHIFT;
        let fire = match self.thinkers[ai].tracer {
            Some(f) => f,
            None => return,
        };
        self.thinkers[fire as usize].x = self.thinkers[target as usize].x
            .wrapping_sub(fixed_mul(24 * FRACUNIT, finecosine(an)));
        self.thinkers[fire as usize].y = self.thinkers[target as usize].y
            .wrapping_sub(fixed_mul(24 * FRACUNIT, finesine(an)));
        self.p_radius_attack(fire, actor, 70);
    }

    // ---- Mancubus ----

    /// `A_FatRaise` (p_enemy.c).
    pub fn a_fat_raise(&mut self, actor: u32) {
        self.a_face_target(actor);
        self.s_start_sound(actor as i32, info::sfx_manatk);
    }

    /// `A_FatAttack1` (p_enemy.c).
    pub fn a_fat_attack1(&mut self, actor: u32) {
        self.a_face_target(actor);
        self.thinkers[actor as usize].angle += FATSPREAD;
        let target = self.p_subst_null_mobj(self.thinkers[actor as usize].target);
        self.p_spawn_missile(actor, target, MT_FATSHOT);
        let mo = self.p_spawn_missile(actor, target, MT_FATSHOT);
        self.thinkers[mo as usize].angle += FATSPREAD;
        let an = self.thinkers[mo as usize].angle >> ANGLETOFINESHIFT;
        let speed = MOBJINFO[self.thinkers[mo as usize].type_ as usize].speed;
        self.thinkers[mo as usize].momx = fixed_mul(speed, finecosine(an));
        self.thinkers[mo as usize].momy = fixed_mul(speed, finesine(an));
    }

    /// `A_FatAttack2` (p_enemy.c).
    pub fn a_fat_attack2(&mut self, actor: u32) {
        self.a_face_target(actor);
        self.thinkers[actor as usize].angle -= FATSPREAD;
        let target = self.p_subst_null_mobj(self.thinkers[actor as usize].target);
        self.p_spawn_missile(actor, target, MT_FATSHOT);
        let mo = self.p_spawn_missile(actor, target, MT_FATSHOT);
        self.thinkers[mo as usize].angle -= FATSPREAD * 2;
        let an = self.thinkers[mo as usize].angle >> ANGLETOFINESHIFT;
        let speed = MOBJINFO[self.thinkers[mo as usize].type_ as usize].speed;
        self.thinkers[mo as usize].momx = fixed_mul(speed, finecosine(an));
        self.thinkers[mo as usize].momy = fixed_mul(speed, finesine(an));
    }

    /// `A_FatAttack3` (p_enemy.c).
    pub fn a_fat_attack3(&mut self, actor: u32) {
        self.a_face_target(actor);
        let target = self.p_subst_null_mobj(self.thinkers[actor as usize].target);
        let mo = self.p_spawn_missile(actor, target, MT_FATSHOT);
        self.thinkers[mo as usize].angle -= FATSPREAD / 2;
        let an = self.thinkers[mo as usize].angle >> ANGLETOFINESHIFT;
        let speed = MOBJINFO[self.thinkers[mo as usize].type_ as usize].speed;
        self.thinkers[mo as usize].momx = fixed_mul(speed, finecosine(an));
        self.thinkers[mo as usize].momy = fixed_mul(speed, finesine(an));
        let mo = self.p_spawn_missile(actor, target, MT_FATSHOT);
        self.thinkers[mo as usize].angle += FATSPREAD / 2;
        let an = self.thinkers[mo as usize].angle >> ANGLETOFINESHIFT;
        let speed = MOBJINFO[self.thinkers[mo as usize].type_ as usize].speed;
        self.thinkers[mo as usize].momx = fixed_mul(speed, finecosine(an));
        self.thinkers[mo as usize].momy = fixed_mul(speed, finesine(an));
    }

    // ---- Lost soul ----

    /// `A_SkullAttack` (p_enemy.c).
    pub fn a_skull_attack(&mut self, actor: u32) {
        let ai = actor as usize;
        let dest = match self.thinkers[ai].target {
            Some(t) => t,
            None => return,
        };
        self.thinkers[ai].flags |= MF_SKULLFLY;
        let attacksound = MOBJINFO[self.thinkers[ai].type_ as usize].attacksound;
        self.s_start_sound(ai as i32, attacksound);
        self.a_face_target(actor);
        let an = self.thinkers[ai].angle >> ANGLETOFINESHIFT;
        self.thinkers[ai].momx = fixed_mul(SKULLSPEED, finecosine(an));
        self.thinkers[ai].momy = fixed_mul(SKULLSPEED, finesine(an));
        let mut dist = p_aprox_distance(
            self.thinkers[dest as usize].x.wrapping_sub(self.thinkers[ai].x),
            self.thinkers[dest as usize].y.wrapping_sub(self.thinkers[ai].y),
        );
        dist = fixed_div(dist, SKULLSPEED);
        if dist < 1 {
            dist = 1;
        }
        self.thinkers[ai].momz = fixed_div(
            self.thinkers[dest as usize].z
                .wrapping_add(self.thinkers[dest as usize].height >> 1)
                .wrapping_sub(self.thinkers[ai].z),
            dist,
        );
    }

    /// `A_PainShootSkull` (p_enemy.c).
    pub fn a_pain_shoot_skull(&mut self, actor: u32, angle: i32) {
        let ai = actor as usize;
        let count = self
            .thinkers
            .iter()
            .filter(|t| t.is_mobj && t.type_ == MT_SKULL as i32)
            .count() as i32;
        if count > 20 {
            return;
        }
        let an = angle >> ANGLETOFINESHIFT;
        let prestep = 4 * FRACUNIT
            + 3 * (MOBJINFO[self.thinkers[ai].type_ as usize].radius
                + MOBJINFO[MT_SKULL as usize].radius)
                / 2;
        let x = self.thinkers[ai].x.wrapping_add(fixed_mul(prestep, finecosine(an)));
        let y = self.thinkers[ai].y.wrapping_add(fixed_mul(prestep, finesine(an)));
        let z = self.thinkers[ai].z.wrapping_add(8 * FRACUNIT);
        let newmobj = self.p_spawn_mobj(x, y, z, MT_SKULL);
        if !self.p_try_move(newmobj, self.thinkers[newmobj as usize].x, self.thinkers[newmobj as usize].y)
        {
            self.p_damage_mobj(newmobj, Some(actor), Some(actor), 10000);
            return;
        }
        self.thinkers[newmobj as usize].target = self.thinkers[ai].target;
        self.a_skull_attack(newmobj);
    }

    /// `A_PainAttack` (p_enemy.c).
    pub fn a_pain_attack(&mut self, actor: u32) {
        if self.thinkers[actor as usize].target.is_none() {
            return;
        }
        self.a_face_target(actor);
        let angle = self.thinkers[actor as usize].angle;
        self.a_pain_shoot_skull(actor, angle);
    }

    /// `A_PainDie` (p_enemy.c).
    pub fn a_pain_die(&mut self, actor: u32) {
        self.a_fall(actor);
        let angle = self.thinkers[actor as usize].angle;
        self.a_pain_shoot_skull(actor, angle.wrapping_add(ANG90 as i32));
        self.a_pain_shoot_skull(actor, angle.wrapping_add(ANG180 as i32));
        self.a_pain_shoot_skull(actor, angle.wrapping_add(ANG270 as i32));
    }

    // ---- screams / pain / fall / explode ----

    /// `A_Scream` (p_enemy.c).
    pub fn a_scream(&mut self, actor: u32) {
        let ai = actor as usize;
        let deathsound = MOBJINFO[self.thinkers[ai].type_ as usize].deathsound;
        let sound = match deathsound {
            0 => return,
            s if s == info::sfx_podth1 || s == info::sfx_podth1 + 1 || s == info::sfx_podth1 + 2 => {
                info::sfx_podth1 + self.random.p_random() % 3
            }
            s if s == info::sfx_bgdth1 || s == info::sfx_bgdth1 + 1 => {
                info::sfx_bgdth1 + self.random.p_random() % 2
            }
            s => s,
        };
        if self.thinkers[ai].type_ == MT_SPIDER as i32 || self.thinkers[ai].type_ == MT_CYBORG as i32
        {
            self.s_start_sound(-1, sound);
        } else {
            self.s_start_sound(ai as i32, sound);
        }
    }

    /// `A_XScream` (p_enemy.c).
    pub fn a_xscream(&mut self, actor: u32) {
        self.s_start_sound(actor as i32, info::sfx_slop);
    }

    /// `A_Pain` (p_enemy.c).
    pub fn a_pain(&mut self, actor: u32) {
        let painsound = MOBJINFO[self.thinkers[actor as usize].type_ as usize].painsound;
        if painsound != 0 {
            self.s_start_sound(actor as i32, painsound);
        }
    }

    /// `A_Fall` (p_enemy.c).
    pub fn a_fall(&mut self, actor: u32) {
        self.thinkers[actor as usize].flags &= !MF_SOLID;
    }

    /// `A_Explode` (p_enemy.c).
    pub fn a_explode(&mut self, thingy: u32) {
        let target = self.thinkers[thingy as usize].target;
        self.p_radius_attack(thingy, target.unwrap_or(thingy), 128);
    }

    // ---- bosses ----

    /// `CheckBossEnd` (p_enemy.c).
    fn check_boss_end(&self, motype: i32) -> bool {
        if self.gameversion < crate::stubs::exe_ultimate {
            if self.gamemap != 8 {
                return false;
            }
            if motype == MT_BRUISER as i32 && self.gameepisode != 1 {
                return false;
            }
            return true;
        }
        match self.gameepisode {
            1 => self.gamemap == 8 && motype == MT_BRUISER as i32,
            2 => self.gamemap == 8 && motype == MT_CYBORG as i32,
            3 => self.gamemap == 8 && motype == MT_SPIDER as i32,
            4 => {
                (self.gamemap == 6 && motype == MT_CYBORG as i32)
                    || (self.gamemap == 8 && motype == MT_SPIDER as i32)
            }
            _ => self.gamemap == 8,
        }
    }

    /// `A_BossDeath` (p_enemy.c).
    pub fn a_boss_death(&mut self, mo: u32) {
        let mi = mo as usize;
        let type_ = self.thinkers[mi].type_;
        if self.gamemode == crate::stubs::MODE_COMMERCIAL {
            if self.gamemap != 7 {
                return;
            }
            if type_ != MT_FATSO as i32 && type_ != MT_BABY as i32 {
                return;
            }
        } else if !self.check_boss_end(type_) {
            return;
        }
        let mut alive = false;
        for i in 0..crate::game::MAXPLAYERS {
            if self.playeringame[i] && self.players[i].health > 0 {
                alive = true;
                break;
            }
        }
        if !alive {
            return;
        }
        for t in self.thinkers.iter() {
            if !t.is_mobj {
                continue;
            }
            if t.type_ == type_ && t.health > 0 {
                return;
            }
        }
        // victory — the episode-exit specials are task 1771.
        crate::stubs::g_exit_level();
    }

    /// `A_KeenDie` (p_enemy.c).
    pub fn a_keen_die(&mut self, mo: u32) {
        self.a_fall(mo);
        let mi = mo as usize;
        let type_ = self.thinkers[mi].type_;
        for t in self.thinkers.iter() {
            if !t.is_mobj {
                continue;
            }
            if t.type_ == type_ && t.health > 0 {
                return;
            }
        }
        // EV_DoDoor(tag 666, vld_open) — task 1771.
    }

    /// `A_Hoof` / `A_Metal` / `A_BabyMetal` (p_enemy.c).
    pub fn a_hoof(&mut self, mo: u32) {
        self.s_start_sound(mo as i32, info::sfx_hoof);
        self.a_chase(mo);
    }

    pub fn a_metal(&mut self, mo: u32) {
        self.s_start_sound(mo as i32, info::sfx_metal);
        self.a_chase(mo);
    }

    pub fn a_baby_metal(&mut self, mo: u32) {
        self.s_start_sound(mo as i32, info::sfx_bspwlk);
        self.a_chase(mo);
    }

    // ---- super shotgun (acp2) ----

    /// `A_OpenShotgun2` (p_enemy.c).
    pub fn a_open_shotgun2(&mut self, player: u32) {
        self.s_start_sound(self.players[player as usize].mo.unwrap() as i32, info::sfx_dbopn);
    }

    /// `A_LoadShotgun2` (p_enemy.c).
    pub fn a_load_shotgun2(&mut self, player: u32) {
        self.s_start_sound(self.players[player as usize].mo.unwrap() as i32, info::sfx_dbload);
    }

    /// `A_CloseShotgun2` (p_enemy.c).
    pub fn a_close_shotgun2(&mut self, player: u32) {
        self.s_start_sound(self.players[player as usize].mo.unwrap() as i32, info::sfx_dbcls);
        self.a_re_fire(player);
    }

    // ---- brain / spider mastermind ----

    /// `A_BrainAwake` (p_enemy.c).
    pub fn a_brain_awake(&mut self, _mo: u32) {
        self.numbraintargets = 0;
        self.braintargeton = 0;
        self.braintargets.clear();
        for t in self.thinkers.iter() {
            if t.is_mobj && t.type_ == MT_BOSSTARGET as i32 {
                let idx = self.thinkers.len() as u32;
                self.braintargets.push(idx);
                self.numbraintargets += 1;
            }
        }
        self.s_start_sound(-1, info::sfx_bossit);
    }

    /// `A_BrainPain` (p_enemy.c).
    pub fn a_brain_pain(&mut self, _mo: u32) {
        self.s_start_sound(-1, info::sfx_bospn);
    }

    /// `A_BrainScream` (p_enemy.c).
    pub fn a_brain_scream(&mut self, mo: u32) {
        let mi = mo as usize;
        let mut x = self.thinkers[mi].x.wrapping_sub(196 * FRACUNIT);
        let xh = self.thinkers[mi].x.wrapping_add(320 * FRACUNIT);
        while x < xh {
            let y = self.thinkers[mi].y.wrapping_sub(320 * FRACUNIT);
            let z = 128 + self.random.p_random() * 2 * FRACUNIT;
            let th = self.p_spawn_mobj(x, y, z, info::MT_ROCKET);
            self.thinkers[th as usize].momz = self.random.p_random() * 512;
            self.p_set_mobj_state(th, S_BRAINEXPLODE1);
            self.thinkers[th as usize].tics -= self.random.p_random() & 7;
            if self.thinkers[th as usize].tics < 1 {
                self.thinkers[th as usize].tics = 1;
            }
            x = x.wrapping_add(FRACUNIT * 8);
        }
        self.s_start_sound(-1, info::sfx_bosdth);
    }

    /// `A_BrainExplode` (p_enemy.c).
    pub fn a_brain_explode(&mut self, mo: u32) {
        let mi = mo as usize;
        let x = self.thinkers[mi].x
            .wrapping_add((self.random.p_random() - self.random.p_random()) * 2048);
        let y = self.thinkers[mi].y;
        let z = 128 + self.random.p_random() * 2 * FRACUNIT;
        let th = self.p_spawn_mobj(x, y, z, info::MT_ROCKET);
        self.thinkers[th as usize].momz = self.random.p_random() * 512;
        self.p_set_mobj_state(th, S_BRAINEXPLODE1);
        self.thinkers[th as usize].tics -= self.random.p_random() & 7;
        if self.thinkers[th as usize].tics < 1 {
            self.thinkers[th as usize].tics = 1;
        }
    }

    /// `A_BrainDie` (p_enemy.c).
    pub fn a_brain_die(&mut self, _mo: u32) {
        crate::stubs::g_exit_level();
    }

    /// `A_BrainSpit` (p_enemy.c).
    pub fn a_brain_spit(&mut self, mo: u32) {
        self.brain_easy = !self.brain_easy;
        if self.gameskill <= 1 && !self.brain_easy {
            return;
        }
        let targ = self.braintargets[self.braintargeton as usize];
        self.braintargeton = (self.braintargeton + 1) % self.numbraintargets;
        let newmobj = self.p_spawn_missile(mo, targ, MT_SPAWNSHOT);
        self.thinkers[newmobj as usize].target = Some(targ);
        let momy = self.thinkers[newmobj as usize].momy;
        let tics = self.thinkers[newmobj as usize].tics;
        if momy != 0 && tics != 0 {
            self.thinkers[newmobj as usize].reactiontime =
                fixed_div(self.thinkers[targ as usize].y.wrapping_sub(self.thinkers[mo as usize].y), momy)
                    / tics;
        }
        self.s_start_sound(-1, info::sfx_bospit);
    }

    /// `A_SpawnSound` / `A_SpawnFly` (p_enemy.c).
    pub fn a_spawn_sound(&mut self, mo: u32) {
        self.s_start_sound(mo as i32, info::sfx_boscub);
        self.a_spawn_fly(mo);
    }

    pub fn a_spawn_fly(&mut self, mo: u32) {
        let mi = mo as usize;
        self.thinkers[mi].reactiontime -= 1;
        if self.thinkers[mi].reactiontime != 0 {
            return;
        }
        let targ = self.p_subst_null_mobj(self.thinkers[mi].target);
        let fog = self.p_spawn_mobj(
            self.thinkers[targ as usize].x,
            self.thinkers[targ as usize].y,
            self.thinkers[targ as usize].z,
            MT_SPAWNFIRE,
        );
        self.s_start_sound(fog as i32, info::sfx_telept);
        let r = self.random.p_random();
        let type_: u16 = if r < 50 {
            MT_TROOP
        } else if r < 90 {
            MT_SERGEANT
        } else if r < 120 {
            MT_SHADOWS
        } else if r < 130 {
            MT_PAIN
        } else if r < 160 {
            MT_HEAD
        } else if r < 162 {
            MT_VILE
        } else if r < 172 {
            MT_UNDEAD
        } else if r < 192 {
            MT_BABY
        } else if r < 222 {
            MT_FATSO
        } else if r < 246 {
            MT_KNIGHT
        } else {
            MT_BRUISER
        };
        let newmobj = self.p_spawn_mobj(
            self.thinkers[targ as usize].x,
            self.thinkers[targ as usize].y,
            self.thinkers[targ as usize].z,
            type_,
        );
        if self.p_look_for_players(newmobj, true) {
            let see = MOBJINFO[self.thinkers[newmobj as usize].type_ as usize].seestate;
            self.p_set_mobj_state(newmobj, see as u16);
        }
        let x = self.thinkers[newmobj as usize].x;
        let y = self.thinkers[newmobj as usize].y;
        self.p_teleport_move(newmobj, x, y);
        self.p_remove_mobj(mo);
    }

    /// `A_PlayerScream` (p_enemy.c).
    pub fn a_player_scream(&mut self, mo: u32) {
        let mut sound = info::sfx_pldeth;
        if self.gamemode == crate::stubs::MODE_COMMERCIAL && self.thinkers[mo as usize].health < -50
        {
            sound = info::sfx_pdiehi;
        }
        self.s_start_sound(mo as i32, sound);
    }

    // ---- action dispatch ----

    /// The `acp1` half of `state_t.action`: every monster / player action.
    pub fn p_do_action(&mut self, mobj: u32, action: Action) {
        match action {
            Action::A_Look => self.a_look(mobj),
            Action::A_Chase => self.a_chase(mobj),
            Action::A_FaceTarget => self.a_face_target(mobj),
            Action::A_PosAttack => self.a_pos_attack(mobj),
            Action::A_SPosAttack => self.a_spos_attack(mobj),
            Action::A_CPosAttack => self.a_cpos_attack(mobj),
            Action::A_CPosRefire => self.a_cpos_refire(mobj),
            Action::A_SpidRefire => self.a_spid_refire(mobj),
            Action::A_BspiAttack => self.a_bspi_attack(mobj),
            Action::A_TroopAttack => self.a_troop_attack(mobj),
            Action::A_SargAttack => self.a_sarg_attack(mobj),
            Action::A_HeadAttack => self.a_head_attack(mobj),
            Action::A_CyberAttack => self.a_cyber_attack(mobj),
            Action::A_BruisAttack => self.a_bruis_attack(mobj),
            Action::A_SkelMissile => self.a_skel_missile(mobj),
            Action::A_Tracer => self.a_tracer(mobj),
            Action::A_SkelWhoosh => self.a_skel_whoosh(mobj),
            Action::A_SkelFist => self.a_skel_fist(mobj),
            Action::A_VileChase => self.a_vile_chase(mobj),
            Action::A_VileStart => self.a_vile_start(mobj),
            Action::A_StartFire => self.a_start_fire(mobj),
            Action::A_FireCrackle => self.a_fire_crackle(mobj),
            Action::A_Fire => self.a_fire(mobj),
            Action::A_VileTarget => self.a_vile_target(mobj),
            Action::A_VileAttack => self.a_vile_attack(mobj),
            Action::A_FatRaise => self.a_fat_raise(mobj),
            Action::A_FatAttack1 => self.a_fat_attack1(mobj),
            Action::A_FatAttack2 => self.a_fat_attack2(mobj),
            Action::A_FatAttack3 => self.a_fat_attack3(mobj),
            Action::A_SkullAttack => self.a_skull_attack(mobj),
            Action::A_PainAttack => self.a_pain_attack(mobj),
            Action::A_PainDie => self.a_pain_die(mobj),
            Action::A_Scream => self.a_scream(mobj),
            Action::A_XScream => self.a_xscream(mobj),
            Action::A_Pain => self.a_pain(mobj),
            Action::A_Fall => self.a_fall(mobj),
            Action::A_Explode => self.a_explode(mobj),
            Action::A_BossDeath => self.a_boss_death(mobj),
            Action::A_KeenDie => self.a_keen_die(mobj),
            Action::A_Hoof => self.a_hoof(mobj),
            Action::A_Metal => self.a_metal(mobj),
            Action::A_BabyMetal => self.a_baby_metal(mobj),
            Action::A_BrainAwake => self.a_brain_awake(mobj),
            Action::A_BrainPain => self.a_brain_pain(mobj),
            Action::A_BrainScream => self.a_brain_scream(mobj),
            Action::A_BrainExplode => self.a_brain_explode(mobj),
            Action::A_BrainDie => self.a_brain_die(mobj),
            Action::A_BrainSpit => self.a_brain_spit(mobj),
            Action::A_SpawnSound => self.a_spawn_sound(mobj),
            Action::A_SpawnFly => self.a_spawn_fly(mobj),
            Action::A_PlayerScream => self.a_player_scream(mobj),
            // player weapon actions (p_pspr.c)
            Action::A_WeaponReady => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_weapon_ready(p);
            }
            Action::A_ReFire => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_re_fire(p);
            }
            Action::A_CheckReload => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_check_reload(p);
            }
            Action::A_GunFlash => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_gun_flash(p);
            }
            Action::A_Punch => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_punch(p);
            }
            Action::A_Saw => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_saw(p);
            }
            Action::A_FireMissile => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_fire_missile(p);
            }
            Action::A_FireBFG => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_fire_bfg(p);
            }
            Action::A_FirePlasma => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_fire_plasma(p);
            }
            Action::A_FirePistol => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_fire_pistol(p);
            }
            Action::A_FireShotgun => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_fire_shotgun(p);
            }
            Action::A_FireShotgun2 => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_fire_shotgun2(p);
            }
            Action::A_FireCGun => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_fire_cgun(p);
            }
            Action::A_BFGSpray => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_bfg_spray(p);
            }
            Action::A_BFGsound => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_bfg_sound(p);
            }
            Action::A_Light0 => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_light(p, 0);
            }
            Action::A_Light1 => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_light(p, 1);
            }
            Action::A_Light2 => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_light(p, 2);
            }
            // A_Lower / A_Raise are acp2, dispatched from p_pspr's
            // P_SetPsprite; they never reach p_set_mobj_state.
            Action::A_Lower | Action::A_Raise => {}
            Action::A_OpenShotgun2 => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_open_shotgun2(p);
            }
            Action::A_LoadShotgun2 => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_load_shotgun2(p);
            }
            Action::A_CloseShotgun2 => {
                let p = self.thinkers[mobj as usize].player.unwrap();
                self.a_close_shotgun2(p);
            }
            Action::NULL => {}
        }
    }
}