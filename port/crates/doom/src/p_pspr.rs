//! `p_pspr.c`: the player weapon psprites — `P_SetPsprite`, `P_CalcSwing`,
//! `P_BringUpWeapon`, `P_CheckAmmo`, `P_FireWeapon`, `P_DropWeapon`, the
//! `A_*` weapon actions and `P_SetupPsprites` / `P_MovePsprites`.
//!
//! The C stores `state_t*` in `psp->state`; the port stores the state index
//! (`None` for NULL) in [`PspDef::state`]. `P_SetPsprite`'s inner loop calls
//! the state's `acp2` action with an explicit psprite position, so the action
//! bodies in this module take `(player, pos)`.

use crate::engine::Engine;
use crate::game::{PST_DEAD, BT_ATTACK};
use crate::info::{
    self, Action, AM_CLIP, AM_CELL, AM_MISL, AM_SHELL, MISSILERANGE, MOBJINFO, NUMAMMO, NUMPSPRITES,
    PS_FLASH, PS_WEAPON, S_CHAIN1, S_NULL, S_PLAY, S_PLAY_ATK1, S_PLAY_ATK2, STATES,
    WEAPONINFO, WP_BFG, WP_CHAINSAW, WP_CHAINGUN, WP_FIST, WP_MISSILE, WP_NOCHANGE, WP_PLASMA,
    WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN,
};
use crate::m_fixed::fixed_mul;
use crate::p_inter::DEH_BFG_CELLS_PER_SHOT;
use crate::p_mobj::MELEERANGE;
use crate::p_setup::FRACUNIT;
use crate::tables_math::{
    finecosine, finesine, point_to_angle2, ANG90, ANG180, ANGLETOFINESHIFT, FINEANGLES, FINEMASK,
};

/// `LOWERSPEED` / `RAISESPEED` (p_pspr.c).
pub const LOWERSPEED: i32 = 6 * FRACUNIT;
pub const RAISESPEED: i32 = 6 * FRACUNIT;
/// `WEAPONBOTTOM` / `WEAPONTOP` (p_pspr.c).
pub const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
pub const WEAPONTOP: i32 = 32 * FRACUNIT;

impl Engine {
    // ---- P_SetPsprite ----

    /// `P_SetPsprite` (p_pspr.c). `state` is `None` for the C's `NULL`.
    pub fn p_set_psprite(&mut self, pos: usize, state: Option<u16>) {
        let p = self.consoleplayer as usize;
        let pu = p as u32;
        let mut state = state;
        loop {
            if state.is_none() {
                self.players[p].psprites[pos].state = None;
                self.players[p].psprites[pos].tics = -1;
                return;
            }
            let st = &STATES[state.unwrap() as usize];
            self.players[p].psprites[pos].state = state;
            self.players[p].psprites[pos].tics = st.tics;
            if st.action != Action::NULL {
                self.p_do_psprite_action(pu, st.action);
            }
            state = if st.nextstate == S_NULL {
                None
            } else {
                Some(st.nextstate)
            };
            if self.players[p].psprites[pos].tics != 0 {
                return;
            }
        }
    }

    /// The `acp2` half of `state_t.action`, dispatched from [`p_set_psprite`].
    pub fn p_do_psprite_action(&mut self, p: u32, action: Action) {
        match action {
            Action::A_Lower => self.a_lower(p),
            Action::A_Raise => self.a_raise(p),
            Action::A_GunFlash => self.a_gun_flash(p),
            _ => {}
        }
    }

    // ---- P_CalcSwing ----

    /// `P_CalcSwing` (p_pspr.c).
    pub fn p_calc_swing(&mut self) {
        let mut swing = self.players[self.consoleplayer as usize].bob;
        if swing < 0 {
            swing = -swing;
        }
        swing *= 3;
        let angle = (FINEANGLES / 70 * self.leveltime) & FINEMASK;
        self.swingx = fixed_mul(swing, finesine(angle));
        let angle = (angle + FINEANGLES / 2) & FINEMASK;
        self.swingy = -fixed_mul(self.swingx, finesine(angle));
    }

    // ---- P_BringUpWeapon ----

    /// `P_BringUpWeapon` (p_pspr.c).
    pub fn p_bring_up_weapon(&mut self, player: u32) {
        let p = player as usize;
        self.players[p].pendingweapon = info::WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        let state = Some(WEAPONINFO[self.players[p].readyweapon as usize].upstate);
        self.p_set_psprite(PS_WEAPON, state);
    }

    // ---- P_CheckAmmo ----

    /// `P_CheckAmmo` (p_pspr.c).
    pub fn p_check_ammo(&mut self) {
        let p = self.consoleplayer as usize;
        let mut useammo = 1;
        if self.players[p].pendingweapon == WP_BFG {
            useammo = DEH_BFG_CELLS_PER_SHOT;
        }
        if self.players[p].pendingweapon == WP_SUPERSHOTGUN {
            useammo = 2;
        }
        if useammo > self.players[p].ammo[WEAPONINFO[self.players[p].pendingweapon as usize].ammo as usize] {
            useammo = 0;
        }
        if useammo == 0 && self.players[p].readyweapon == WP_BFG {
            if self.players[p].ammo[AM_MISL as usize] != 0 {
                self.players[p].pendingweapon = WP_MISSILE;
                return;
            }
            if self.players[p].ammo[AM_CELL as usize] >= DEH_BFG_CELLS_PER_SHOT {
                return;
            }
        }
        if self.players[p].readyweapon != WP_CHAINGUN
            && self.players[p].ammo[AM_CLIP as usize] == 0
        {
            if self.players[p].weaponowned[WP_SUPERSHOTGUN as usize] != 0
                && self.players[p].ammo[AM_SHELL as usize] >= 2
            {
                self.players[p].pendingweapon = WP_SUPERSHOTGUN;
                return;
            }
            if self.players[p].weaponowned[WP_SHOTGUN as usize] != 0
                && self.players[p].ammo[AM_SHELL as usize] != 0
            {
                self.players[p].pendingweapon = WP_SHOTGUN;
                return;
            }
            if self.players[p].weaponowned[WP_PLASMA as usize] != 0
                && self.players[p].ammo[AM_CELL as usize] != 0
            {
                self.players[p].pendingweapon = WP_PLASMA;
                return;
            }
            if self.players[p].weaponowned[WP_MISSILE as usize] != 0
                && self.players[p].ammo[AM_MISL as usize] != 0
            {
                self.players[p].pendingweapon = WP_MISSILE;
                return;
            }
            if self.players[p].weaponowned[WP_FIST as usize] != 0 {
                self.players[p].pendingweapon = WP_FIST;
                return;
            }
            if self.players[p].weaponowned[WP_CHAINSAW as usize] != 0 {
                self.players[p].pendingweapon = WP_CHAINSAW;
                return;
            }
            if self.players[p].weaponowned[WP_PISTOL as usize] != 0
                && self.players[p].ammo[AM_CLIP as usize] != 0
            {
                self.players[p].pendingweapon = WP_PISTOL;
                return;
            }
        }
    }

    // ---- P_FireWeapon / P_DropWeapon ----

    /// `P_FireWeapon` (p_pspr.c).
    pub fn p_fire_weapon(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let atkstate = WEAPONINFO[self.players[p].readyweapon as usize].atkstate;
        self.p_set_mobj_state(mo, S_PLAY_ATK1);
        self.p_set_psprite(PS_WEAPON, Some(atkstate));
        self.p_noise_alert(mo, mo);
    }

    /// `P_DropWeapon` (p_pspr.c).
    pub fn p_drop_weapon(&mut self, player: u32) {
        let p = player as usize;
        self.players[p].readyweapon = WP_FIST;
        for i in 0..NUMPSPRITES {
            self.players[p].psprites[i].state = None;
            self.players[p].psprites[i].tics = -1;
            self.players[p].psprites[i].sx = 160 * FRACUNIT;
            self.players[p].psprites[i].sy = 168 * FRACUNIT;
        }
    }

    /// `DecreaseAmmo` (p_pspr.c), inlined as a method.
    fn decrease_ammo(&mut self, player: u32, ammonum: i32, amount: i32) {
        let p = player as usize;
        if ammonum >= NUMAMMO as i32 {
            // overflow into maxammo (chain ammo)
            self.players[p].maxammo[(ammonum - NUMAMMO as i32) as usize] -= amount;
        }
        self.players[p].ammo[ammonum as usize] -= amount;
        if self.players[p].ammo[ammonum as usize] < 0 {
            self.players[p].ammo[ammonum as usize] = 0;
        }
    }

    // ---- A_WeaponReady and friends ----

    /// `A_WeaponReady` (p_pspr.c).
    pub fn a_weapon_ready(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let st = self.thinkers[mo as usize].state;
        if st == S_PLAY_ATK1 as i32 || st == S_PLAY_ATK2 as i32 {
            self.p_set_mobj_state(mo, S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW
            && self.thinkers[mo as usize].state == info::S_PLAY as i32
        {
            self.s_start_sound(p as i32, info::sfx_sawidl);
        }
        if self.players[p].pendingweapon != WP_NOCHANGE {
            if self.players[p].weaponowned[self.players[p].pendingweapon as usize] != 0 {
                self.p_check_ammo();
            }
            if self.players[p].pendingweapon != WP_NOCHANGE {
                self.players[p].readyweapon = self.players[p].pendingweapon;
            }
            self.p_bring_up_weapon(player);
            return;
        }
        if self.players[p].cmd.buttons & BT_ATTACK != 0 {
            if !self.players[p].attackdown {
                self.players[p].attackdown = true;
                self.p_fire_weapon(player);
            }
        } else {
            self.players[p].attackdown = false;
        }
        let angle = (FINEANGLES / 20 * self.leveltime) & FINEMASK;
        let mut bob = self.players[p].bob;
        if self.players[p].playerstate == PST_DEAD {
            bob = -bob;
        }
        self.p_calc_swing();
        let sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        let sy = WEAPONTOP + fixed_mul(bob, finesine(angle & (FINEANGLES / 2 - 1)));
        self.players[p].psprites[PS_WEAPON].sx = sx;
        self.players[p].psprites[PS_WEAPON].sy = sy + self.swingy;
    }

    /// `A_ReFire` (p_pspr.c).
    pub fn a_re_fire(&mut self, player: u32) {
        let p = player as usize;
        if self.players[p].cmd.buttons & BT_ATTACK != 0 && self.players[p].refire == 0 {
            self.p_fire_weapon(player);
            self.players[p].refire = 1;
        }
    }

    /// `A_CheckReload` (p_pspr.c).
    pub fn a_check_reload(&mut self, player: u32) {
        let p = player as usize;
        let w = self.players[p].readyweapon;
        if self.players[p].ammo[WEAPONINFO[w as usize].ammo as usize] == 0 {
            if self.players[p].weaponowned[WP_FIST as usize] != 0 {
                self.players[p].pendingweapon = WP_FIST;
                return;
            }
            if self.players[p].weaponowned[WP_CHAINSAW as usize] != 0 {
                self.players[p].pendingweapon = WP_CHAINSAW;
                return;
            }
            if self.players[p].weaponowned[WP_PISTOL as usize] != 0
                && self.players[p].ammo[AM_CLIP as usize] != 0
            {
                self.players[p].pendingweapon = WP_PISTOL;
            }
        }
    }

    /// `A_Lower` (p_pspr.c).
    pub fn a_lower(&mut self, player: u32) {
        let p = player as usize;
        let mut sy = self.players[p].psprites[PS_WEAPON].sy;
        sy += LOWERSPEED;
        if sy > WEAPONBOTTOM {
            sy = WEAPONBOTTOM;
            if self.players[p].playerstate == PST_DEAD {
                // stay down
            } else {
                let state = Some(WEAPONINFO[self.players[p].readyweapon as usize].downstate);
                self.p_set_psprite(PS_WEAPON, state);
            }
        }
        self.players[p].psprites[PS_WEAPON].sy = sy;
    }

    /// `A_Raise` (p_pspr.c).
    pub fn a_raise(&mut self, player: u32) {
        let p = player as usize;
        let mut sy = self.players[p].psprites[PS_WEAPON].sy;
        sy -= RAISESPEED;
        if sy < WEAPONTOP {
            sy = WEAPONTOP;
            let state = Some(WEAPONINFO[self.players[p].readyweapon as usize].readystate);
            self.p_set_psprite(PS_WEAPON, state);
        }
        self.players[p].psprites[PS_WEAPON].sy = sy;
    }

    /// `A_GunFlash` (p_pspr.c).
    pub fn a_gun_flash(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let flashstate = WEAPONINFO[self.players[p].readyweapon as usize].flashstate;
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.p_set_psprite(PS_FLASH, Some(flashstate));
    }

    // ---- melee ----

    /// `A_Punch` (p_pspr.c).
    pub fn a_punch(&mut self, player: u32) {
        let p = player as usize;
        let mut damage = (self.random.p_random() % 10 + 1) << 1;
        if self.players[p].powers[info::PW_STRENGTH as usize] != 0 {
            damage *= 10;
        }
        let mo = self.players[p].mo.unwrap() as u32;
        let angle = self.thinkers[mo as usize].angle;
        self.p_line_attack(mo, angle, MELEERANGE, 0, damage);
        if self.linetarget.is_some() {
            self.thinkers[mo as usize].angle = point_to_angle2(
                self.thinkers[mo as usize].x,
                self.thinkers[mo as usize].y,
                self.thinkers[self.linetarget.unwrap() as usize].x,
                self.thinkers[self.linetarget.unwrap() as usize].y,
            ) as i32;
            self.s_start_sound(p as i32, info::sfx_punch);
        }
    }

    /// `A_Saw` (p_pspr.c).
    pub fn a_saw(&mut self, player: u32) {
        let p = player as usize;
        let damage = 2 * (self.random.p_random() % 10 + 1);
        let mo = self.players[p].mo.unwrap() as u32;
        let mut angle = self.thinkers[mo as usize].angle;
        angle = angle.wrapping_add((self.random.p_random() - self.random.p_random()) << 18);
        let slope = self.p_aim_line_attack(mo, angle, MELEERANGE + 1);
        self.p_line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let target = match self.linetarget {
            Some(t) => t,
            None => {
                self.s_start_sound(mo as i32, info::sfx_sawful);
                return;
            }
        };
        self.s_start_sound(mo as i32, info::sfx_sawhit);
        let angle = point_to_angle2(
            self.thinkers[mo as usize].x,
            self.thinkers[mo as usize].y,
            self.thinkers[target as usize].x,
            self.thinkers[target as usize].y,
        ) as i32;
        let cur = self.thinkers[mo as usize].angle;
        if (angle.wrapping_sub(cur)) > ANG180 as i32 {
            if (angle.wrapping_sub(cur)) < -((ANG90 as i32) / 20) {
                self.thinkers[mo as usize].angle = angle.wrapping_add((ANG90 as i32) / 21);
            } else {
                self.thinkers[mo as usize].angle = cur.wrapping_sub((ANG90 as i32) / 20);
            }
        } else if (angle.wrapping_sub(cur)) > (ANG90 as i32) / 20 {
            self.thinkers[mo as usize].angle = angle.wrapping_sub((ANG90 as i32) / 21);
        } else {
            self.thinkers[mo as usize].angle = cur.wrapping_add((ANG90 as i32) / 20);
        }
        self.thinkers[mo as usize].flags |= info::MF_JUSTATTACKED;
    }

    // ---- missiles ----

    /// `A_FireMissile` (p_pspr.c).
    pub fn a_fire_missile(&mut self, player: u32) {
        let p = player as usize;
        self.decrease_ammo(player, AM_MISL, 1);
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_spawn_player_missile(mo, info::MT_ROCKET);
        self.s_start_sound(p as i32, info::sfx_rlaunc);
    }

    /// `A_FireBFG` (p_pspr.c).
    pub fn a_fire_bfg(&mut self, player: u32) {
        let p = player as usize;
        self.decrease_ammo(player, AM_CELL, DEH_BFG_CELLS_PER_SHOT);
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_spawn_player_missile(mo, info::MT_BFG);
    }

    /// `A_FirePlasma` (p_pspr.c).
    pub fn a_fire_plasma(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_set_mobj_state(
            mo,
            WEAPONINFO[self.players[p].readyweapon as usize].flashstate,
        );
        self.p_spawn_player_missile(mo, info::MT_PLASMA);
        self.decrease_ammo(player, AM_CELL, 1);
        if self.random.p_random() & 1 != 0 {
            self.s_start_sound(p as i32, info::sfx_plasma);
        }
    }

    // ---- bullets ----

    /// `P_BulletSlope` (p_pspr.c).
    fn p_bullet_slope(&mut self, actor: u32) -> i32 {
        let mut an = self.p_aim_line_attack(actor, self.thinkers[actor as usize].angle, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = self.p_aim_line_attack(
                actor,
                self.thinkers[actor as usize].angle.wrapping_add(1 << 26),
                16 * 64 * FRACUNIT,
            );
            if self.linetarget.is_none() {
                an = self.p_aim_line_attack(
                    actor,
                    self.thinkers[actor as usize].angle.wrapping_sub(2 << 26),
                    16 * 64 * FRACUNIT,
                );
            }
        }
        an
    }

    /// `P_GunShot` (p_pspr.c).
    fn p_gun_shot(&mut self, player: u32, accurate: bool, damage: i32, sfx: i32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let angle = if accurate {
            self.thinkers[mo as usize].angle
        } else {
            self.thinkers[mo as usize].angle + ((self.random.p_random() - self.random.p_random()) << 18)
        };
        let damage = damage * (self.random.p_random() % 3 + 1);
        self.p_line_attack(mo, angle, MISSILERANGE, 0, damage);
        self.s_start_sound(p as i32, sfx);
    }

    /// `A_FirePistol` (p_pspr.c).
    pub fn a_fire_pistol(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_set_mobj_state(mo, WEAPONINFO[self.players[p].readyweapon as usize].flashstate);
        self.decrease_ammo(player, AM_CLIP, 1);
        self.p_gun_shot(player, true, 5, info::sfx_pistol);
    }

    /// `A_FireShotgun` (p_pspr.c).
    pub fn a_fire_shotgun(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_set_mobj_state(mo, WEAPONINFO[self.players[p].readyweapon as usize].flashstate);
        self.decrease_ammo(player, AM_SHELL, 1);
        for _ in 0..7 {
            self.p_gun_shot(player, false, 5, info::sfx_shotgn);
        }
    }

    /// `A_FireShotgun2` (p_pspr.c).
    pub fn a_fire_shotgun2(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        self.p_set_mobj_state(mo, WEAPONINFO[self.players[p].readyweapon as usize].flashstate);
        self.decrease_ammo(player, AM_SHELL, 1);
        let angle = self.thinkers[mo as usize].angle;
        self.bulletslope = self.p_bullet_slope(mo);
        for _ in 0..20 {
            let angle = angle.wrapping_add((self.random.p_random() - self.random.p_random()) << 19);
            let slope = self.bulletslope
                + ((self.random.p_random() - self.random.p_random()) << 5);
            let dmg = 5 * (self.random.p_random() % 3 + 1);
            self.p_line_attack(mo, angle, MISSILERANGE, slope, dmg);
        }
        self.s_start_sound(p as i32, info::sfx_dshtgn);
    }

    /// `A_FireCGun` (p_pspr.c).
    pub fn a_fire_cgun(&mut self, player: u32) {
        let p = player as usize;
        let flashstate = WEAPONINFO[self.players[p].readyweapon as usize].flashstate;
        let st = self.players[p].psprites[PS_WEAPON].state.unwrap_or(S_CHAIN1);
        let offset = (st as i32) - (S_CHAIN1 as i32);
        self.p_set_psprite(PS_WEAPON, Some(flashstate.wrapping_add(offset as u16)));
        self.decrease_ammo(player, AM_CLIP, 1);
        let dmg = 5 * (self.random.p_random() % 3 + 1);
        self.p_gun_shot(player, false, dmg, info::sfx_pistol);
    }

    // ---- lights ----

    /// `A_Light0` / `A_Light1` / `A_Light2` (p_pspr.c).
    pub fn a_light(&mut self, player: u32, level: i32) {
        self.players[player as usize].extralight = level;
    }

    // ---- BFG spray ----

    /// `A_BFGSpray` (p_pspr.c).
    pub fn a_bfg_spray(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let mut damage = 0;
        for i in 0..40 {
            let angle = self.thinkers[mo as usize].angle
                - ANG90 as i32 / 2
                + (ANG90 as i32 / 40) * i;
            let slope = self.p_aim_line_attack(mo, angle, 16 * 64 * FRACUNIT);
            if self.linetarget.is_some() {
                let lt = self.linetarget.unwrap() as usize;
                let x = self.thinkers[mo as usize].x;
                let y = self.thinkers[mo as usize].y;
                let z = self.thinkers[lt].z.wrapping_add(self.thinkers[lt].height >> 2);
                let th = self.p_spawn_mobj(x, y, z, info::MT_EXTRABFG);
                self.thinkers[th as usize].target = Some(mo);
                self.thinkers[th as usize].angle = angle;
                let an = angle >> ANGLETOFINESHIFT;
                let speed = MOBJINFO[info::MT_BFG as usize].speed;
                self.thinkers[th as usize].momx = fixed_mul(speed, finecosine(an));
                self.thinkers[th as usize].momy = fixed_mul(speed, finesine(an));
                self.thinkers[th as usize].momz = fixed_mul(speed, slope);
                self.p_check_missile_spawn(th);
                damage += 15 * (self.random.p_random() & 7) + 1;
            }
        }
        if let Some(lt) = self.linetarget {
            self.p_damage_mobj(lt, Some(mo), Some(mo), damage);
        }
    }

    /// `A_BFGsound` (p_pspr.c).
    pub fn a_bfg_sound(&mut self, player: u32) {
        self.s_start_sound(player as i32, info::sfx_bfg);
    }

    // ---- P_SetupPsprites / P_MovePsprites ----

    /// `P_SetupPsprites` (p_pspr.c).
    pub fn p_setup_psprites(&mut self, player: u32) {
        let p = player as usize;
        for i in 0..NUMPSPRITES {
            self.players[p].psprites[i].state = None;
            self.players[p].psprites[i].tics = -1;
        }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.p_bring_up_weapon(player);
    }

    /// `P_MovePsprites` (p_pspr.c).
    pub fn p_move_psprites(&mut self, player: u32) {
        let p = player as usize;
        for i in 0..NUMPSPRITES {
            if self.players[p].psprites[i].tics == -1 {
                continue;
            }
            self.players[p].psprites[i].tics -= 1;
            if self.players[p].psprites[i].tics == 0 {
                let next = self.players[p].psprites[i].state.map(|s| STATES[s as usize].nextstate);
                let next = if next == Some(S_NULL) { None } else { next };
                self.p_set_psprite(i, next);
            }
        }
        // copy the weapon's offset onto the flash
        self.players[p].psprites[PS_FLASH].sx = self.players[p].psprites[PS_WEAPON].sx;
        self.players[p].psprites[PS_FLASH].sy = self.players[p].psprites[PS_WEAPON].sy;
    }
}