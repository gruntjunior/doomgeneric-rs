//! `p_user.c`: the player's per-tic update — `P_Thrust`, `P_CalcHeight`,
//! `P_MovePlayer` and `P_PlayerThink`.
//!
//! The weapon / psprite / special-sector parts of `P_PlayerThink` belong to
//! tasks 1770/1771; the movement-relevant steps (turn, thrust, run state,
//! view bob, use-lines, powers tick-down) are implemented here.

use crate::engine::Engine;
use crate::game::{PST_DEAD, PST_LIVE, BT_USE};
use crate::info;
use crate::m_fixed::fixed_mul;
use crate::p_mobj::{CF_NOCLIP, CF_NOMOMENTUM, MAXBOB, VIEWHEIGHT};
use crate::p_setup::FRACUNIT;
use crate::tables_math::{finesine, finecosine, ANG90, FINEANGLES, FINEMASK};

impl Engine {
    /// `P_Thrust` (p_user.c): add momentum along `angle`.
    pub fn p_thrust(&mut self, mo: u32, angle: i32, move_: i32) {
        let angle = angle >> 19;
        self.thinkers[mo as usize].momx =
            self.thinkers[mo as usize].momx.wrapping_add(fixed_mul(move_, finecosine(angle)));
        self.thinkers[mo as usize].momy =
            self.thinkers[mo as usize].momy.wrapping_add(fixed_mul(move_, finesine(angle)));
    }

    /// `P_CalcHeight` (p_user.c): view height / bob / viewz.
    pub fn p_calc_height(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let mut bob = fixed_mul(self.thinkers[mo as usize].momx, self.thinkers[mo as usize].momx)
            + fixed_mul(self.thinkers[mo as usize].momy, self.thinkers[mo as usize].momy);
        bob >>= 2;
        if bob > MAXBOB {
            bob = MAXBOB;
        }
        if self.players[p].cheats & CF_NOMOMENTUM != 0 || !self.onground {
            let mut viewz = self.thinkers[mo as usize].z + VIEWHEIGHT;
            if viewz > self.thinkers[mo as usize].ceilingz.wrapping_sub(4 * FRACUNIT) {
                viewz = self.thinkers[mo as usize].ceilingz.wrapping_sub(4 * FRACUNIT);
            }
            self.players[p].viewz = self.thinkers[mo as usize].z + self.players[p].viewheight;
            let _ = viewz;
            return;
        }
        let angle = (FINEANGLES / 20 * self.leveltime) & FINEMASK;
        bob = fixed_mul(bob / 2, finesine(angle));
        if self.players[p].playerstate == PST_LIVE {
            self.players[p].viewheight += self.players[p].deltaviewheight;
            if self.players[p].deltaviewheight != 0 {
                self.players[p].deltaviewheight += FRACUNIT / 4;
                if self.players[p].viewheight > VIEWHEIGHT {
                    self.players[p].viewheight = VIEWHEIGHT;
                    self.players[p].deltaviewheight = 0;
                } else if self.players[p].viewheight < VIEWHEIGHT / 2 {
                    self.players[p].viewheight = VIEWHEIGHT / 2;
                    if self.players[p].deltaviewheight < 0 {
                        self.players[p].deltaviewheight = 0;
                    }
                }
            }
        }
        let mut viewz = self.thinkers[mo as usize].z + self.players[p].viewheight + bob;
        if viewz > self.thinkers[mo as usize].ceilingz.wrapping_sub(4 * FRACUNIT) {
            viewz = self.thinkers[mo as usize].ceilingz.wrapping_sub(4 * FRACUNIT);
        }
        self.players[p].viewz = viewz;
        self.players[p].bob = bob;
    }

    /// `P_MovePlayer` (p_user.c).
    pub fn p_move_player(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        let cmd = self.players[p].cmd;
        self.thinkers[mo as usize].angle = self.thinkers[mo as usize].angle
            .wrapping_add((cmd.angleturn as i32) << 16);
        self.onground = self.thinkers[mo as usize].z <= self.thinkers[mo as usize].floorz;
        if cmd.forwardmove != 0 && self.onground {
            self.p_thrust(mo, self.thinkers[mo as usize].angle, (cmd.forwardmove as i32) * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.p_thrust(
                mo,
                self.thinkers[mo as usize].angle.wrapping_sub(ANG90 as i32),
                (cmd.sidemove as i32) * 2048,
            );
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0)
            && self.thinkers[mo as usize].state == info::S_PLAY as i32
        {
            self.p_set_mobj_state(mo, info::S_PLAY_RUN1);
        }
    }

    /// `P_PlayerThink` (p_user.c), movement-relevant subset.
    pub fn p_player_think(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.thinkers[mo as usize].flags |= crate::info::MF_NOCLIP;
        }
        if self.thinkers[mo as usize].flags & crate::info::MF_JUSTATTACKED != 0 {
            // chainsaw run
            self.players[p].cmd.angleturn = 0;
            self.players[p].cmd.forwardmove = 100;
            self.players[p].cmd.sidemove = 0;
        }
        if self.players[p].playerstate == PST_DEAD {
            self.p_death_think(player);
            return;
        }
        if self.thinkers[mo as usize].reactiontime > 0 {
            self.thinkers[mo as usize].reactiontime -= 1;
        } else {
            self.p_move_player(player);
        }
        self.thinkers[mo as usize].flags &= !crate::info::MF_SHADOW;
        if self.players[p].powers[info::PW_INVISIBILITY as usize] > 0 {
            self.thinkers[mo as usize].flags |= crate::info::MF_SHADOW;
        }
        self.p_calc_height(player);
        // P_PlayerInSpecialSector: task 1771 (no-op hook).
        if self.players[p].cmd.buttons & BT_USE != 0 && !self.usedown {
            self.p_use_lines(player);
            self.usedown = true;
        } else {
            self.usedown = false;
        }
        // powers tick-down
        for i in 0..self.players[p].powers.len() {
            if self.players[p].powers[i] > 0 {
                self.players[p].powers[i] -= 1;
            }
        }
        if self.players[p].damagecount > 0 {
            self.players[p].damagecount -= 1;
        }
        if self.players[p].bonuscount > 0 {
            self.players[p].bonuscount -= 1;
        }
        // fixedcolormap
        if self.players[p].powers[0] > 0 {
            // invul
            self.players[p].fixedcolormap = 32;
        } else if self.players[p].powers[1] > 0 {
            // infrared
            self.players[p].fixedcolormap = 1;
        } else {
            self.players[p].fixedcolormap = 0;
        }
        self.p_move_psprites(player);
    }

    /// `P_DeathThink` (p_user.c), movement-relevant subset.
    pub fn p_death_think(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as u32;
        if self.players[p].viewheight > 6 * FRACUNIT {
            self.players[p].viewheight -= FRACUNIT;
        }
        self.players[p].deltaviewheight = 0;
        self.onground = self.thinkers[mo as usize].z <= self.thinkers[mo as usize].floorz;
        self.p_calc_height(player);
    }
}