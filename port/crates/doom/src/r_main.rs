//! `r_main.c`: the view-setup globals and the geometry helpers the renderer
//! and the gameplay code share — `R_PointOnSide`, `R_PointToAngle`/`2`,
//! `R_PointToDist`, `R_PointInSubsector`, `R_SetupFrame`, and the
//! `R_SetViewSize` / `R_ExecuteSetViewSize` window math.
//!
//! The per-frame rendering (`R_RenderBSPNode`, sprite/flat drawing) is a
//! later task; [`Engine::r_render_player_view`] runs `R_SetupFrame` and stops.

use crate::engine::Engine;
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::p_setup::{Level, NF_SUBSECTOR};
use crate::tables::FINETANGENT;
use crate::tables_math::{finesine, finecosine, slope_div, ANG90, FINEANGLES, FINEMASK};

/// `FIELDOFVIEW` (r_main.c).
pub const FIELDOFVIEW: i32 = 2048;
/// `SCREENWIDTH` / `SCREENHEIGHT` (v_video.c): the port's RESX/RESY.
pub const SCREENWIDTH: i32 = 640;
pub const SCREENHEIGHT: i32 = 400;

impl Engine {
    /// `R_PointOnSide` (r_main.c): 0 = front, 1 = back of a node dividing line.
    pub fn r_point_on_side(&self, lvl: &Level, x: i32, y: i32, node: &crate::p_setup::Node) -> i32 {
        if node.dx == 0 {
            if x <= node.x {
                return (node.dy > 0) as i32;
            }
            return (node.dy < 0) as i32;
        }
        if node.dy == 0 {
            if y <= node.y {
                return (node.dx < 0) as i32;
            }
            return (node.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(node.x);
        let dy = y.wrapping_sub(node.y);
        if (node.dy ^ node.dx ^ dx ^ dy) & i32::MIN != 0 {
            if (node.dy ^ dx) & i32::MIN != 0 {
                return 1;
            }
            return 0;
        }
        let left = fixed_mul(node.dy >> 16, dx);
        let right = fixed_mul(dy, node.dx >> 16);
        if right < left {
            0
        } else {
            1
        }
    }

    /// `R_PointInSubsector` (r_main.c): BSP-descent to the containing subsector.
    pub fn r_point_in_subsector(&self, lvl: &Level, x: i32, y: i32) -> u32 {
        if lvl.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (lvl.nodes.len() as u32).wrapping_sub(1);
        while nodenum & NF_SUBSECTOR as u32 == 0 {
            let node = &lvl.nodes[nodenum as usize];
            let side = self.r_point_on_side(lvl, x, y, node);
            nodenum = node.children[side as usize] as u32;
        }
        nodenum & !NF_SUBSECTOR as u32
    }

    /// `R_PointToAngle` (r_main.c): angle from the view origin to (x, y).
    pub fn r_point_to_angle(&self, x: i32, y: i32) -> u32 {
        let mut x = x.wrapping_sub(self.viewx);
        let mut y = y.wrapping_sub(self.viewy);
        if x == 0 && y == 0 {
            return 0;
        }
        let mut angle = 0u32;
        if x >= 0 {
            if y >= 0 {
                x = -x;
                y = -y;
                angle = slope_div(y as u32, x as u32);
            } else {
                angle = slope_div(y as u32, x as u32) + FINEANGLES as u32 / 2;
            }
        } else {
            if y >= 0 {
                y = -y;
                angle = slope_div(y as u32, x as u32) + FINEANGLES as u32 / 2;
            } else {
                x = -x;
                angle = slope_div(y as u32, x as u32) + FINEANGLES as u32;
            }
        }
        angle
    }

    /// `R_PointToAngle2` (r_main.c).
    pub fn r_point_to_angle2(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
        self.viewx = x1;
        self.viewy = y1;
        self.r_point_to_angle(x2, y2)
    }

    /// `R_PointToDist` (r_main.c).
    pub fn r_point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let frac = if dx != 0 { fixed_div(dy, dx) } else { 0 };
        let angle = ((crate::tables::TANTOANGLE[(frac >> 11) as usize] as u32) + ANG90) >> 19;
        fixed_div(dx, finesine(angle as i32))
    }

    /// `R_InitTextureMapping` (r_main.c): the view-angle <-> screen-x tables.
    pub fn r_init_texture_mapping(&mut self) {
        let focallength = fixed_div(self.centerxfrac, FINETANGENT[(FINEANGLES / 4 + FIELDOFVIEW / 2) as usize] as i32);
        self.viewangletox.resize((FINEANGLES / 2) as usize, 0);
        self.xtoviewangle.resize((SCREENWIDTH + 1) as usize, 0);
        for i in 0..(FINEANGLES / 2) as usize {
            self.viewangletox[i] =
                ((focallength * (FINETANGENT[i as usize] as i32)) >> FRACBITS_SHIFT) + self.centerx;
        }
        for x in 0..(SCREENWIDTH + 1) as usize {
            self.xtoviewangle[x] = self.viewangletox.get(x).copied().unwrap_or(0);
        }
        self.clipangle = self.xtoviewangle[0];
    }

    /// `R_SetViewSize` (r_main.c).
    pub fn r_set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setsizeneeded = true;
        self.setblocks = blocks;
        self.setdetail = detail;
    }

    /// `R_ExecuteSetViewSize` (r_main.c): the window geometry.
    pub fn r_execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        if self.setblocks == 11 {
            self.scaledviewwidth = SCREENWIDTH;
            self.viewheight = SCREENHEIGHT;
        } else {
            self.scaledviewwidth = self.setblocks * 32;
            self.viewheight = (self.setblocks * 168 / 10) & !7;
        }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (SCREENWIDTH - self.viewwidth) / 2;
        self.viewwindowy = (SCREENHEIGHT - self.viewheight) / 2;
        self.r_init_texture_mapping();
    }

    /// `R_SetupFrame` (r_main.c): latch the view globals for a player.
    pub fn r_setup_frame(&mut self, player: u32) {
        self.viewplayer = Some(player);
        let mo = self.players[player as usize].mo.unwrap() as u32;
        self.viewx = self.thinkers[mo as usize].x;
        self.viewy = self.thinkers[mo as usize].y;
        self.viewangle = self.thinkers[mo as usize].angle.wrapping_add(self.viewangleoffset);
        self.viewz = self.players[player as usize].viewz;
        self.viewsin = finesine((self.viewangle >> 19) as i32);
        self.viewcos = finecosine((self.viewangle >> 19) as i32);
        self.framecount += 1;
        self.validcount += 1;
    }

    /// `R_RenderPlayerView` (r_main.c): setup + (rendering is a later task).
    pub fn r_render_player_view(&mut self, _lvl: &Level, player: u32) {
        self.r_setup_frame(player);
    }
}

/// `FRACBITS` shift used by `R_InitTextureMapping`.
const FRACBITS_SHIFT: i32 = 16;