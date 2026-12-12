//! `p_sight.c`: line-of-sight. `P_CheckSight` walks the BSP with a trace
//! divline, rejecting through the REJECT matrix first and narrowing
//! `topslope`/`bottomslope` at every two-sided line the trace crosses.
//!
//! The C keeps `sightzstart`, `strace`, `t2x`, `t2y`, `sightcounts` and the
//! slope pair as file globals; they live on [`Engine`] here. `P_DivlineSide`
//! is a third variant of the side test (it returns 2 for "on the line"), kept
//! separate from [`p_maputl::p_point_on_divline_side`] so the C's quirks —
//! including the `x == node->y` comparison in the vertical branch — survive.

use crate::engine::Engine;
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::p_map::ML_TWOSIDED;
use crate::p_maputl::DivLine;
use crate::p_setup::{FRACBITS, NF_SUBSECTOR};

/// `P_DivlineSide` (p_sight.c): 0 = front, 1 = back, 2 = on the line.
pub fn p_divline_side(x: i32, y: i32, node: &DivLine) -> i32 {
    if node.dx == 0 {
        if x == node.x {
            return 2;
        }
        if x <= node.x {
            return (node.dy > 0) as i32;
        }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        // The C compares `x` against `node->y` here (a genuine upstream bug);
        // reproduced verbatim so the trace matches.
        if x == node.y {
            return 2;
        }
        if y <= node.y {
            return (node.dx < 0) as i32;
        }
        return (node.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    let left = (node.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(node.dx >> FRACBITS);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

/// `P_InterceptVector2` (p_sight.c): the trace's fraction along `v1`.
pub fn p_intercept_vector2(v2: &DivLine, v1: &DivLine) -> i32 {
    let den = fixed_mul(v1.dy >> 8, v2.dx) - fixed_mul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy)
        + fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx);
    fixed_div(num, den)
}

impl Engine {
    /// `P_CrossSubsector` (p_sight.c).
    fn p_cross_subsector(&mut self, num: u32) -> bool {
        let (numlines, firstline) = {
            let lvl = self.level.as_ref().unwrap();
            let sub = &lvl.subsectors[num as usize];
            (sub.numlines as usize, sub.firstline as usize)
        };
        for k in 0..numlines {
            let (linedef, frontsector, backsector) = {
                let lvl = self.level.as_ref().unwrap();
                let seg = &lvl.segs[firstline + k];
                (
                    seg.linedef.unwrap(),
                    seg.frontsector.unwrap(),
                    seg.backsector,
                )
            };
            if self.level.as_ref().unwrap().lines[linedef].validcount == self.validcount {
                continue;
            }
            self.level.as_mut().unwrap().lines[linedef].validcount = self.validcount;
            let (v1x, v1y, v2x, v2y) = {
                let lvl = self.level.as_ref().unwrap();
                let ld = &lvl.lines[linedef];
                let a = &lvl.vertexes[ld.v1];
                let b = &lvl.vertexes[ld.v2];
                (a.x, a.y, b.x, b.y)
            };
            let s1 = p_divline_side(v1x, v1y, &self.strace);
            let s2 = p_divline_side(v2x, v2y, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine {
                x: v1x,
                y: v1y,
                dx: v2x.wrapping_sub(v1x),
                dy: v2y.wrapping_sub(v1y),
            };
            let s1 = p_divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = p_divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            let back = match backsector {
                Some(b) => b,
                None => return false,
            };
            let flags = self.level.as_ref().unwrap().lines[linedef].flags;
            if flags & ML_TWOSIDED == 0 {
                return false;
            }
            let (ffh, fch, bfh, bch) = {
                let lvl = self.level.as_ref().unwrap();
                let front = &lvl.sectors[frontsector];
                let back = &lvl.sectors[back];
                (
                    front.floorheight,
                    front.ceilingheight,
                    back.floorheight,
                    back.ceilingheight,
                )
            };
            if ffh == bfh && fch == bch {
                continue;
            }
            let opentop = fch.min(bch);
            let openbottom = ffh.max(bfh);
            if openbottom >= opentop {
                return false;
            }
            let frac = p_intercept_vector2(&self.strace, &divl);
            if ffh != bfh {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if fch != bch {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
        }
        true
    }

    /// `P_CrossBSPNode` (p_sight.c).
    fn p_cross_bsp_node(&mut self, bspnum: i32) -> bool {
        if bspnum & (NF_SUBSECTOR as i32) != 0 {
            if bspnum == -1 {
                return self.p_cross_subsector(0);
            }
            return self.p_cross_subsector((bspnum & !(NF_SUBSECTOR as i32)) as u32);
        }
        let node = {
            let lvl = self.level.as_ref().unwrap();
            lvl.nodes[bspnum as usize]
        };
        let node_div = DivLine {
            x: node.x,
            y: node.y,
            dx: node.dx,
            dy: node.dy,
        };
        let mut side = p_divline_side(self.strace.x, self.strace.y, &node_div);
        if side == 2 {
            side = 0;
        }
        if !self.p_cross_bsp_node(node.children[side as usize] as i16 as i32) {
            return false;
        }
        if side == p_divline_side(self.t2x, self.t2y, &node_div) {
            return true;
        }
        self.p_cross_bsp_node(node.children[(side ^ 1) as usize] as i16 as i32)
    }

    /// `P_CheckSight` (p_sight.c).
    pub fn p_check_sight(&mut self, t1: u32, t2: u32) -> bool {
        let (s1, s2) = {
            let lvl = self.level.as_ref().unwrap();
            let a = lvl.subsectors[self.thinkers[t1 as usize].subsector.unwrap() as usize]
                .sector
                .unwrap();
            let b = lvl.subsectors[self.thinkers[t2 as usize].subsector.unwrap() as usize]
                .sector
                .unwrap();
            (a as i32, b as i32)
        };
        let pnum = s1 * self.numsectors + s2;
        let bytenum = (pnum >> 3) as usize;
        let bitnum = 1i32 << (pnum & 7);
        if self.level.as_ref().unwrap().rejectmatrix[bytenum] as i32 & bitnum != 0 {
            self.sightcounts[0] += 1;
            return false;
        }
        self.sightcounts[1] += 1;
        self.validcount += 1;
        let (z1, h1, z2, h2, x1, y1, x2, y2) = {
            let a = &self.thinkers[t1 as usize];
            let b = &self.thinkers[t2 as usize];
            (a.z, a.height, b.z, b.height, a.x, a.y, b.x, b.y)
        };
        self.sightzstart = z1.wrapping_add(h1).wrapping_sub(h1 >> 2);
        self.topslope = (z2.wrapping_add(h2)).wrapping_sub(self.sightzstart);
        self.bottomslope = z2.wrapping_sub(self.sightzstart);
        self.strace = DivLine {
            x: x1,
            y: y1,
            dx: x2.wrapping_sub(x1),
            dy: y2.wrapping_sub(y1),
        };
        self.t2x = x2;
        self.t2y = y2;
        let numnodes = self.level.as_ref().unwrap().nodes.len() as i32;
        self.p_cross_bsp_node(numnodes - 1)
    }
}