//! `p_maputl.c`: geometry helpers, the blockmap iterators, and the intercept
//! / path-traverse machinery that `P_TryMove`, `P_AimLineAttack`,
//! `P_LineAttack`, `P_UseLines` and `P_SlideMove` are built on.
//!
//! The C keeps all of its scratch in file-scope globals; here they live on
//! [`Engine`] (see the movement block in `engine.rs`). The block-iterator and
//! traverse callbacks are function pointers in C; they are a dispatch enum
//! ([`BlockPit`] / [`TravFn`]) here so the callbacks (which live in `p_map`)
//! can be `impl Engine` methods.
//!
//! Borrow discipline: every method takes only `&mut Engine` and derives the
//! level via `self.level`. A method never holds a `&Level` borrow across a
//! call that needs `&mut Engine`; where it must (the iterators), it copies the
//! blockmap offset table out first. Disjoint-field mutation (`self.level` read
//! vs `self.intercepts` write) is fine.

use crate::engine::Engine;
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::p_setup::{Level, SlopeType, BOXTOP, BOXBOTTOM, BOXLEFT, BOXRIGHT, FRACBITS, FRACUNIT, MAPBLOCKSHIFT};

/// `PT_ADDLINES` / `PT_ADDTHINGS` / `PT_EARLYOUT` (p_maputl.h).
pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

/// `MAXINTERCEPTS` (p_maputl.c) and the vanilla `MAXINTERCEPTS_ORIGINAL`.
pub const MAXINTERCEPTS: usize = 189;
pub const MAXINTERCEPTS_ORIGINAL: i32 = 128;

/// `MAPBTOFRAC` (p_local.h): `MAPBLOCKSHIFT - FRACBITS`.
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
/// `MAPBLOCKSIZE` (p_local.h): `1 << MAPBLOCKSHIFT`.
pub const MAPBLOCKSIZE: i32 = 1 << MAPBLOCKSHIFT;

/// `divline_t` (r_defs.h).
#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}

/// `intercept_t` (p_maputl.h). `line` / `thing` are indices (`None` = NULL).
#[derive(Clone, Copy, Default, Debug)]
pub struct Intercept {
    pub frac: i32,
    pub isaline: bool,
    pub line: Option<usize>,
    pub thing: Option<u32>,
}

/// The block-iterator callbacks (C's `PIT_*` function pointers).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlockPit {
    AddLineIntercepts,
    AddThingIntercepts,
    StompThing,
    CheckThing,
    CheckLine,
    RadiusAttack,
    ChangeSector,
    /// `PIT_VileCheck` (p_enemy.c): find a corpse the Arch-vile can raise.
    VileCheck,
}

/// The `P_TraverseIntercepts` callbacks (C's `PTR_*` traversers).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TravFn {
    Slide,
    Aim,
    Shoot,
    Use,
}

/// `P_AproxDistance` (p_maputl.c).
pub fn p_aprox_distance(dx: i32, dy: i32) -> i32 {
    let dx = dx.abs();
    let dy = dy.abs();
    if dx < dy {
        dx + dy - (dx >> 1)
    } else {
        dx + dy - (dy >> 1)
    }
}

/// `P_PointOnLineSide` (p_maputl.c): 0 = front, 1 = back.
pub fn p_point_on_line_side(lvl: &Level, x: i32, y: i32, line: &crate::p_setup::Line) -> i32 {
    let v1 = &lvl.vertexes[line.v1];
    if line.dx == 0 {
        if x <= v1.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= v1.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    let left = fixed_mul(line.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, line.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

/// `P_PointOnDivlineSide` (p_maputl.c): 0 = front, 1 = back.
pub fn p_point_on_divline_side(x: i32, y: i32, line: &DivLine) -> i32 {
    if line.dx == 0 {
        if x <= line.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(line.x);
    let dy = y.wrapping_sub(line.y);
    // Quick sign-bit decision.
    if (line.dy ^ line.dx ^ dx ^ dy) & i32::MIN != 0 {
        if (line.dy ^ dx) & i32::MIN != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left {
        0
    } else {
        1
    }
}

/// `P_BoxOnLineSide` (p_maputl.c): -1 = crosses, else the side (0/1).
pub fn p_box_on_line_side(lvl: &Level, tmbox: &[i32; 4], ld: &crate::p_setup::Line) -> i32 {
    let v1 = &lvl.vertexes[ld.v1];
    let mut p1 = 0i32;
    let mut p2 = 0i32;
    match ld.slopetype {
        SlopeType::Horizontal => {
            p1 = (tmbox[BOXTOP] > v1.y) as i32;
            p2 = (tmbox[BOXBOTTOM] > v1.y) as i32;
            if ld.dx < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        SlopeType::Vertical => {
            p1 = (tmbox[BOXRIGHT] < v1.x) as i32;
            p2 = (tmbox[BOXLEFT] < v1.x) as i32;
            if ld.dy < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        SlopeType::Positive => {
            p1 = p_point_on_line_side(lvl, tmbox[BOXLEFT], tmbox[BOXTOP], ld);
            p2 = p_point_on_line_side(lvl, tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
        }
        SlopeType::Negative => {
            p1 = p_point_on_line_side(lvl, tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
            p2 = p_point_on_line_side(lvl, tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
        }
    }
    if p1 == p2 {
        p1
    } else {
        -1
    }
}

/// `P_MakeDivline` (p_maputl.c).
pub fn p_make_divline(lvl: &Level, li: &crate::p_setup::Line) -> DivLine {
    let v1 = &lvl.vertexes[li.v1];
    DivLine {
        x: v1.x,
        y: v1.y,
        dx: li.dx,
        dy: li.dy,
    }
}

/// `P_InterceptVector` (p_maputl.c). `v2` is the trace, `v1` the candidate.
pub fn p_intercept_vector(v2: &DivLine, v1: &DivLine) -> i32 {
    let den = fixed_mul(v1.dy >> 8, v2.dx) - fixed_mul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0;
    }
    let num =
        fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy) + fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx);
    fixed_div(num, den)
}

/// Which global an `intercepts_overrun` table entry overwrites.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OverrunField {
    None,
    Lowfloor,
    Openbottom,
    Opentop,
    Openrange,
}

/// The `intercepts_overrun` table (p_maputl.c), reduced to the Engine-owned
/// globals it can reach. The vanilla-Doom overwrite of `bulletslope`,
/// `playerstarts`, `bmapwidth`/`bmaporgx`/`bmaporgy`/`bmapheight` and the
/// NULL entries are not modelled (they only matter past 128 intercepts in one
/// trace, which the movement core never produces).
const OVERRUN_TABLE: &[(i32, OverrunField)] = &[
    (4, OverrunField::None),
    (4, OverrunField::None),
    (4, OverrunField::None),
    (4, OverrunField::Lowfloor),
    (4, OverrunField::Openbottom),
    (4, OverrunField::Opentop),
    (4, OverrunField::Openrange),
    (4, OverrunField::None),
    (120, OverrunField::None),
    (8, OverrunField::None),
    (4, OverrunField::None), // bulletslope
    (4, OverrunField::None),
    (4, OverrunField::None),
    (4, OverrunField::None),
    (40, OverrunField::None), // playerstarts
    (4, OverrunField::None),
    (4, OverrunField::None), // bmapwidth
    (4, OverrunField::None),
    (4, OverrunField::None), // bmaporgx
    (4, OverrunField::None), // bmaporgy
    (4, OverrunField::None),
    (4, OverrunField::None), // bmapheight
];

impl Engine {
    /// `P_LineOpening` (p_maputl.c): sets `opentop`/`openbottom`/`openrange`/
    /// `lowfloor`.
    pub fn p_line_opening(&mut self, ld_idx: usize) {
        let (sidenum1, front_i, back_i) = {
            let lvl = self.level.as_ref().unwrap();
            let ld = &lvl.lines[ld_idx];
            (ld.sidenum[1], ld.frontsector, ld.backsector)
        };
        if sidenum1 == -1 {
            self.openrange = 0;
            return;
        }
        let lvl = self.level.as_ref().unwrap();
        let front = &lvl.sectors[front_i.unwrap()];
        let back = &lvl.sectors[back_i.unwrap()];
        self.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop - self.openbottom;
    }

    /// `P_UnsetThingPosition` (p_maputl.c).
    pub fn p_unset_thing_position(&mut self, idx: u32) {
        let lvl = self.level.as_ref().unwrap();
        let i = idx as usize;
        let flags = self.thinkers[i].flags;
        if flags & crate::info::MF_NOSECTOR == 0 {
            let snext = self.thinkers[i].snext;
            let sprev = self.thinkers[i].sprev;
            if let Some(s) = snext {
                self.thinkers[s as usize].sprev = sprev;
            }
            if let Some(p) = sprev {
                self.thinkers[p as usize].snext = snext;
            } else if let Some(ss) = self.thinkers[i].subsector {
                if let Some(si) = lvl.subsectors[ss as usize].sector {
                    if self.sector_thinglist[si] == idx as i32 {
                        self.sector_thinglist[si] = snext.map(|s| s as i32).unwrap_or(-1);
                    }
                }
            }
        }
        if flags & crate::info::MF_NOBLOCKMAP == 0 {
            let bnext = self.thinkers[i].bnext;
            let bprev = self.thinkers[i].bprev;
            if let Some(b) = bnext {
                self.thinkers[b as usize].bprev = bprev;
            }
            if let Some(p) = bprev {
                self.thinkers[p as usize].bnext = bnext;
            } else {
                let bm = &lvl.blockmap;
                let blockx = (self.thinkers[i].x.wrapping_sub(bm.orgx)) >> MAPBLOCKSHIFT;
                let blocky = (self.thinkers[i].y.wrapping_sub(bm.ory)) >> MAPBLOCKSHIFT;
                if blockx >= 0 && blockx < bm.width && blocky >= 0 && blocky < bm.height {
                    let cell = (blocky * bm.width + blockx) as usize;
                    self.blocklinks[cell] = bnext.map(|b| b as i32).unwrap_or(-1);
                }
            }
        }
    }

    /// `P_SetThingPosition` (p_maputl.c).
    pub fn p_set_thing_position(&mut self, idx: u32) {
        let ss = {
            let lvl = self.level.as_ref().unwrap();
            self.r_point_in_subsector(lvl, self.thinkers[idx as usize].x, self.thinkers[idx as usize].y)
        };
        let i = idx as usize;
        self.thinkers[i].subsector = Some(ss);
        let flags = self.thinkers[i].flags;
        if flags & crate::info::MF_NOSECTOR == 0 {
            let si = self.level.as_ref().unwrap().subsectors[ss as usize].sector;
            if let Some(si) = si {
                let head = self.sector_thinglist[si];
                self.thinkers[i].sprev = None;
                self.thinkers[i].snext = if head >= 0 { Some(head as u32) } else { None };
                if head >= 0 {
                    self.thinkers[head as usize].sprev = Some(idx);
                }
                self.sector_thinglist[si] = idx as i32;
            }
        }
        if flags & crate::info::MF_NOBLOCKMAP == 0 {
            let bm = &self.level.as_ref().unwrap().blockmap;
            let blockx = (self.thinkers[i].x.wrapping_sub(bm.orgx)) >> MAPBLOCKSHIFT;
            let blocky = (self.thinkers[i].y.wrapping_sub(bm.ory)) >> MAPBLOCKSHIFT;
            if blockx >= 0 && blockx < bm.width && blocky >= 0 && blocky < bm.height {
                let cell = (blocky * bm.width + blockx) as usize;
                let head = self.blocklinks[cell];
                self.thinkers[i].bprev = None;
                self.thinkers[i].bnext = if head >= 0 { Some(head as u32) } else { None };
                if head >= 0 {
                    self.thinkers[head as usize].bprev = Some(idx);
                }
                self.blocklinks[cell] = idx as i32;
            } else {
                self.thinkers[i].bnext = None;
                self.thinkers[i].bprev = None;
            }
        }
    }

    /// `P_BlockLinesIterator` (p_maputl.c).
    pub fn p_block_lines_iterator(&mut self, x: i32, y: i32, func: BlockPit) -> bool {
        // Copy the blockmap offset table out so the `&mut self` callback calls
        // below don't fight a live `&Level` borrow.
        let (width, height, offsets) = {
            let bm = &self.level.as_ref().unwrap().blockmap;
            (bm.width, bm.height, bm.offsets.clone())
        };
        if x < 0 || y < 0 || x >= width || y >= height {
            return true;
        }
        let cell = (y * width + x) as usize;
        let offset = offsets[cell] as i32;
        // The line list lives in the lump after the offset table;
        // `offsets` is `blockmaplump+4`, so `lump[k] == offsets[k-4]`.
        let mut j = offset.wrapping_sub(4) as usize;
        while j < offsets.len() && offsets[j] != -1 {
            let line_idx = offsets[j] as usize;
            let vc = self.level.as_ref().unwrap().lines[line_idx].validcount;
            if vc == self.validcount {
                j += 1;
                continue;
            }
            self.level.as_mut().unwrap().lines[line_idx].validcount = self.validcount;
            if !self.block_pit(func, BlockPitArg::Line(line_idx)) {
                return false;
            }
            j += 1;
        }
        true
    }

    /// `P_BlockThingsIterator` (p_maputl.c).
    pub fn p_block_things_iterator(&mut self, x: i32, y: i32, func: BlockPit) -> bool {
        let (width, height) = {
            let bm = &self.level.as_ref().unwrap().blockmap;
            (bm.width, bm.height)
        };
        if x < 0 || y < 0 || x >= width || y >= height {
            return true;
        }
        let cell = (y * width + x) as usize;
        let mut head = self.blocklinks[cell];
        while head >= 0 {
            let m = head as u32;
            if !self.block_pit(func, BlockPitArg::Thing(m)) {
                return false;
            }
            head = self.thinkers[m as usize].bnext.map(|b| b as i32).unwrap_or(-1);
        }
        true
    }

    /// Dispatch a block-iterator callback.
    fn block_pit(&mut self, func: BlockPit, arg: BlockPitArg) -> bool {
        match func {
            BlockPit::AddLineIntercepts => self.pit_add_line_intercepts(arg.line().unwrap()),
            BlockPit::AddThingIntercepts => self.pit_add_thing_intercepts(arg.thing().unwrap()),
            BlockPit::StompThing => self.pit_stomp_thing(arg.thing().unwrap()),
            BlockPit::CheckThing => self.pit_check_thing(arg.thing().unwrap()),
            BlockPit::CheckLine => self.pit_check_line(arg.line().unwrap()),
            BlockPit::RadiusAttack => self.pit_radius_attack(arg.thing().unwrap()),
            BlockPit::ChangeSector => self.pit_change_sector(arg.thing().unwrap()),
            BlockPit::VileCheck => self.pit_vile_check(arg.thing().unwrap()),
        }
    }

    /// `PIT_AddLineIntercepts` (p_maputl.c).
    fn pit_add_line_intercepts(&mut self, ld_idx: usize) -> bool {
        let (s1, s2, trace, earlyout) = {
            let lvl = self.level.as_ref().unwrap();
            let ld = &lvl.lines[ld_idx];
            let v1 = &lvl.vertexes[ld.v1];
            let v2 = &lvl.vertexes[ld.v2];
            let t = self.trace;
            let (s1, s2) = if t.dx > FRACUNIT * 16
                || t.dy > FRACUNIT * 16
                || t.dx < -FRACUNIT * 16
                || t.dy < -FRACUNIT * 16
            {
                (
                    p_point_on_divline_side(v1.x, v1.y, &t),
                    p_point_on_divline_side(v2.x, v2.y, &t),
                )
            } else {
                (
                    p_point_on_line_side(lvl, t.x, t.y, ld),
                    p_point_on_line_side(lvl, t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), ld),
                )
            };
            (s1, s2, t, self.earlyout)
        };
        if s1 == s2 {
            return true;
        }
        let dl = {
            let lvl = self.level.as_ref().unwrap();
            p_make_divline(lvl, &lvl.lines[ld_idx])
        };
        let frac = p_intercept_vector(&trace, &dl);
        if frac < 0 {
            return true;
        }
        let has_back = self.level.as_ref().unwrap().lines[ld_idx].backsector.is_some();
        if earlyout && frac < FRACUNIT && !has_back {
            return false;
        }
        let p = self.intercept_p;
        self.intercepts[p].frac = frac;
        self.intercepts[p].isaline = true;
        self.intercepts[p].line = Some(ld_idx);
        self.intercepts[p].thing = None;
        self.intercepts_overrun(p as i32);
        self.intercept_p = p + 1;
        true
    }

    /// `PIT_AddThingIntercepts` (p_maputl.c).
    fn pit_add_thing_intercepts(&mut self, thing: u32) -> bool {
        let ti = thing as usize;
        let tracepositive = (self.trace.dx ^ self.trace.dy) > 0;
        let (x, y, radius) = {
            let t = &self.thinkers[ti];
            (t.x, t.y, t.radius)
        };
        let (x1, y1, x2, y2) = if tracepositive {
            (x.wrapping_sub(radius), y.wrapping_add(radius), x.wrapping_add(radius), y.wrapping_sub(radius))
        } else {
            (x.wrapping_sub(radius), y.wrapping_sub(radius), x.wrapping_add(radius), y.wrapping_add(radius))
        };
        let s1 = p_point_on_divline_side(x1, y1, &self.trace);
        let s2 = p_point_on_divline_side(x2, y2, &self.trace);
        if s1 == s2 {
            return true;
        }
        let dl = DivLine {
            x: x1,
            y: y1,
            dx: x2.wrapping_sub(x1),
            dy: y2.wrapping_sub(y1),
        };
        let frac = p_intercept_vector(&self.trace, &dl);
        if frac < 0 {
            return true;
        }
        let p = self.intercept_p;
        self.intercepts[p].frac = frac;
        self.intercepts[p].isaline = false;
        self.intercepts[p].line = None;
        self.intercepts[p].thing = Some(thing);
        self.intercepts_overrun(p as i32);
        self.intercept_p = p + 1;
        true
    }

    /// `InterceptsOverrun` (p_maputl.c), Engine-owned globals only.
    fn intercepts_overrun(&mut self, num_intercepts: i32) {
        if num_intercepts <= MAXINTERCEPTS_ORIGINAL {
            return;
        }
        let location = (num_intercepts - MAXINTERCEPTS_ORIGINAL - 1) * 12;
        let mut offset = 0;
        for &(len, field) in OVERRUN_TABLE.iter() {
            if len == 0 {
                break;
            }
            if offset + len > location {
                let index = (location - offset) / 4;
                match field {
                    OverrunField::Lowfloor => self.lowfloor = index,
                    OverrunField::Openbottom => self.openbottom = index,
                    OverrunField::Opentop => self.opentop = index,
                    OverrunField::Openrange => self.openrange = index,
                    OverrunField::None => {}
                }
                break;
            }
            offset += len;
        }
    }

    /// `P_TraverseIntercepts` (p_maputl.c).
    pub fn p_traverse_intercepts(&mut self, maxfrac: i32, trav: TravFn) -> bool {
        let mut count = self.intercept_p;
        while count > 0 {
            count -= 1;
            let mut dist = i32::MAX;
            let mut in_idx = 0usize;
            for scan in 0..self.intercept_p {
                if self.intercepts[scan].frac < dist {
                    dist = self.intercepts[scan].frac;
                    in_idx = scan;
                }
            }
            if dist > maxfrac {
                return true;
            }
            if !self.trav_fn(trav, in_idx) {
                return false;
            }
            self.intercepts[in_idx].frac = i32::MAX;
        }
        true
    }

    /// Dispatch a traverse callback.
    fn trav_fn(&mut self, trav: TravFn, idx: usize) -> bool {
        match trav {
            TravFn::Slide => self.ptr_slide_traverse(idx),
            TravFn::Aim => self.ptr_aim_traverse(idx),
            TravFn::Shoot => self.ptr_shoot_traverse(idx),
            TravFn::Use => self.ptr_use_traverse(idx),
        }
    }

    /// `P_PathTraverse` (p_maputl.c).
    pub fn p_path_traverse(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, flags: i32, trav: TravFn) -> bool {
        self.earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        self.intercept_p = 0;
        let (orgx, ory) = {
            let bm = &self.level.as_ref().unwrap().blockmap;
            (bm.orgx, bm.ory)
        };
        let mut x1 = x1;
        let mut y1 = y1;
        if (x1.wrapping_sub(orgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 += FRACUNIT;
        }
        if (y1.wrapping_sub(ory) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 += FRACUNIT;
        }
        self.trace.x = x1;
        self.trace.y = y1;
        self.trace.dx = x2.wrapping_sub(x1);
        self.trace.dy = y2.wrapping_sub(y1);

        let x1r = x1.wrapping_sub(orgx);
        let y1r = y1.wrapping_sub(ory);
        let xt1 = x1r >> MAPBLOCKSHIFT;
        let yt1 = y1r >> MAPBLOCKSHIFT;
        let x2r = x2.wrapping_sub(orgx);
        let y2r = y2.wrapping_sub(ory);
        let xt2 = x2r >> MAPBLOCKSHIFT;
        let yt2 = y2r >> MAPBLOCKSHIFT;

        let (mapxstep, partial, ystep) = if xt2 > xt1 {
            (1, FRACUNIT - ((x1r >> MAPBTOFRAC) & (FRACUNIT - 1)), fixed_div(y2r.wrapping_sub(y1r), (x2r.wrapping_sub(x1r)).abs()))
        } else if xt2 < xt1 {
            (-1, (x1r >> MAPBTOFRAC) & (FRACUNIT - 1), fixed_div(y2r.wrapping_sub(y1r), (x2r.wrapping_sub(x1r)).abs()))
        } else {
            (0, FRACUNIT, 256 * FRACUNIT)
        };
        let mut yintercept = (y1r >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, ystep));
        let (mapystep, partial2, xstep) = if yt2 > yt1 {
            (1, FRACUNIT - ((y1r >> MAPBTOFRAC) & (FRACUNIT - 1)), fixed_div(x2r.wrapping_sub(x1r), (y2r.wrapping_sub(y1r)).abs()))
        } else if yt2 < yt1 {
            (-1, (y1r >> MAPBTOFRAC) & (FRACUNIT - 1), fixed_div(x2r.wrapping_sub(x1r), (y2r.wrapping_sub(y1r)).abs()))
        } else {
            (0, FRACUNIT, 256 * FRACUNIT)
        };
        let mut xintercept = (x1r >> MAPBTOFRAC).wrapping_add(fixed_mul(partial2, xstep));

        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.p_block_lines_iterator(mapx, mapy, BlockPit::AddLineIntercepts) {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.p_block_things_iterator(mapx, mapy, BlockPit::AddThingIntercepts) {
                    return false;
                }
            }
            if mapx == xt2 && mapy == yt2 {
                break;
            }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        self.p_traverse_intercepts(FRACUNIT, trav)
    }
}

/// Argument to a block-iterator callback (a line index or a thing index).
#[derive(Clone, Copy)]
enum BlockPitArg {
    Line(usize),
    Thing(u32),
}

impl BlockPitArg {
    fn line(self) -> Option<usize> {
        match self {
            BlockPitArg::Line(i) => Some(i),
            BlockPitArg::Thing(_) => None,
        }
    }
    fn thing(self) -> Option<u32> {
        match self {
            BlockPitArg::Line(_) => None,
            BlockPitArg::Thing(t) => Some(t),
        }
    }
}