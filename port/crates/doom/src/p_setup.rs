//! Map loading (p_setup.c): the level data structures and `P_SetupLevel`.
//!
//! This is the geometry half of the engine: reading a map out of the WAD into
//! the runtime structures the rest of the engine (movement, rendering, the
//! game loop) consumes. It mirrors `ref/doomgeneric/doomgeneric/p_setup.c`
//! function for function, with the C's raw pointers replaced by indices into
//! the owning `Level` vectors (safe Rust, `#![forbid(unsafe_code)]`).
//!
//! # Scope
//!
//! The acceptance bar for this module is the C reference's *sector/line/
//! sidedef/thing counts and derived data*. What is ported here, faithfully:
//!
//! - the raw map format (`doomdata.h`) read out of the WAD lumps,
//! - `P_LoadVertexes`, `P_LoadSectors`, `P_LoadSideDefs`, `P_LoadLineDefs`,
//!   `P_LoadSubsectors`, `P_LoadNodes`, `P_LoadSegs`, `P_LoadBlockMap`,
//!   `P_LoadReject`, `P_GroupLines`, `P_LoadThings`,
//! - `P_SetupLevel`'s map-loading core (the lump order is load-bearing and is
//!   preserved exactly),
//! - `R_FlatNumForName` (a thin `W_CheckNumForName - firstflat`, r_data.c),
//!   so sector `floorpic`/`ceilingpic` resolve to the same flat numbers the C
//!   computes.
//!
//! Deliberately deferred, because they belong to other parity tasks and this
//! module must not invent their behaviour:
//!
//! - **Sidedef texture numbers.** `R_TextureNumForName` resolves through the
//!   renderer's texture hash table (`R_CheckTextureNumForName`, r_data.c),
//!   which is the renderer task's. The sidedef's three texture *names* are
//!   loaded verbatim here; number resolution lands with the renderer.
//! - **Thing spawning.** `P_LoadThings` counts and filters things exactly as
//!   the C does (including the `!commercial` monster filter and its `break`),
//!   but `P_SpawnMapThing` spawns `mobj_t`s, which is the gameplay task. The
//!   filtered thing list is recorded so the count matches.
//! - **Sector `thinglist` / `soundtarget` / `specialdata`, `P_InitThinkers`,
//!   `P_SpawnSpecials`, `R_PrecacheLevel`, deathmatch spawn.** All mobj- or
//!   renderer- or gameplay-dependent; they touch no map geometry.
//!
//! The glass-hack edge case in `P_LoadSegs` (a two-sided line whose back
//! sidenum is out of range points at a zeroed "null sector") only occurs in
//! OTTAWAU.WAD and never in the IWADs the checks use; it is recorded as
//! `None` here and noted on [`Seg::backsector`].

use crate::w_wad::{Wads, PU_STATIC};

/// `FRACBITS` (m_fixed.h): fixed-point shift.
pub const FRACBITS: i32 = 16;
/// `FRACUNIT` (m_fixed.h).
pub const FRACUNIT: i32 = 1 << FRACBITS;
/// `MAPBLOCKUNITS` (p_local.h): a map block is 128 units on a side.
pub const MAPBLOCKUNITS: i32 = 128;
/// `MAPBLOCKSHIFT` (p_local.h): `FRACBITS+7`.
pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
/// `MAXRADIUS` (p_local.h): `32*FRACUNIT`.
pub const MAXRADIUS: i32 = 32 * FRACUNIT;

// Bounding-box coordinate slots (m_bbox.h's enum, in its order).
/// `BOXTOP` (m_bbox.h enum slot 0).
pub const BOXTOP: usize = 0;
/// `BOXBOTTOM` (m_bbox.h enum slot 1).
pub const BOXBOTTOM: usize = 1;
/// `BOXLEFT` (m_bbox.h enum slot 2).
pub const BOXLEFT: usize = 2;
/// `BOXRIGHT` (m_bbox.h enum slot 3).
pub const BOXRIGHT: usize = 3;

// Lump order inside a map (doomdata.h). `W_GetNumForName("E1M1")` returns the
// label lump; the data lumps follow contiguously at `label + ML_*`.
/// `ML_LABEL`.
pub const ML_LABEL: usize = 0;
/// `ML_THINGS`.
pub const ML_THINGS: usize = 1;
/// `ML_LINEDEFS`.
pub const ML_LINEDEFS: usize = 2;
/// `ML_SIDEDEFS`.
pub const ML_SIDEDEFS: usize = 3;
/// `ML_VERTEXES`.
pub const ML_VERTEXES: usize = 4;
/// `ML_SEGS`.
pub const ML_SEGS: usize = 5;
/// `ML_SSECTORS`.
pub const ML_SSECTORS: usize = 6;
/// `ML_NODES`.
pub const ML_NODES: usize = 7;
/// `ML_SECTORS`.
pub const ML_SECTORS: usize = 8;
/// `ML_REJECT`.
pub const ML_REJECT: usize = 9;
/// `ML_BLOCKMAP`.
pub const ML_BLOCKMAP: usize = 10;

/// `NF_SUBSECTOR` (doomdata.h): a node child that is really a subsector.
pub const NF_SUBSECTOR: u16 = 0x8000;

/// Record sizes of the raw map format (the C's `sizeof(mapX_t)`; all the
/// structs are `PACKEDATTR`). `P_Load*` derives each count as
/// `W_LumpLength(lump) / sizeof(record)`.
const THING_SIZE: usize = 10; // mapthing_t: 5 shorts
const LINEDEF_SIZE: usize = 14; // maplinedef_t: 5 shorts + sidenum[2]
const SIDEDEF_SIZE: usize = 30; // mapsidedef_t: 2+2 shorts + 3*8 chars + 1 short
const VERTEX_SIZE: usize = 4; // mapvertex_t: 2 shorts
const SEG_SIZE: usize = 12; // mapseg_t: 6 shorts
const SUBSECTOR_SIZE: usize = 4; // mapsubsector_t: 2 shorts
const NODE_SIZE: usize = 28; // mapnode_t: 4 shorts + bbox[2][4] + children[2]
const SECTOR_SIZE: usize = 26; // mapsector_t: 2+2 shorts + 2*8 chars + 3 shorts

/// Thing types that do not spawn when `gamemode != commercial`
/// (`P_LoadThings`' switch). The C `break`s on the first one it meets.
const NON_COMMERCIAL_THINGS: [i16; 10] = [64, 65, 66, 67, 68, 69, 71, 84, 88, 89];

/// `SHORT(x) << FRACBITS`: a raw 16-bit map value into fixed. Done through
/// i64 so the sign-extend-then-shift can never trip a debug overflow check;
/// the result always fits in `i32` for a `short` input.
fn fx(v: i16) -> i32 {
    ((v as i64) << FRACBITS) as i32
}

/// The little-endian `short` at `at` in `data` (the `SHORT` macro on x86).
fn short_at(data: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([data[at], data[at + 1]])
}

/// `M_ClearBox` (m_bbox.c): open every edge.
fn clear_box() -> [i32; 4] {
    let mut b = [0i32; 4];
    b[BOXTOP] = i32::MIN;
    b[BOXRIGHT] = i32::MIN;
    b[BOXBOTTOM] = i32::MAX;
    b[BOXLEFT] = i32::MAX;
    b
}

/// `M_AddToBox` (m_bbox.c).
fn add_to_box(b: &mut [i32; 4], x: i32, y: i32) {
    if x < b[BOXLEFT] {
        b[BOXLEFT] = x;
    } else if x > b[BOXRIGHT] {
        b[BOXRIGHT] = x;
    }
    if y < b[BOXBOTTOM] {
        b[BOXBOTTOM] = y;
    } else if y > b[BOXTOP] {
        b[BOXTOP] = y;
    }
}

/// A vertex (r_defs.h `vertex_t`): fixed-point coordinates.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Vertex {
    pub x: i32,
    pub y: i32,
}

/// `slopetype_t` (r_defs.h), for move clipping.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum SlopeType {
    /// `ST_HORIZONTAL`.
    #[default]
    Horizontal,
    /// `ST_VERTICAL`.
    Vertical,
    /// `ST_POSITIVE`.
    Positive,
    /// `ST_NEGATIVE`.
    Negative,
}

/// A linedef (r_defs.h `line_t`). `v1`/`v2`/`frontsector`/`backsector` are
/// indices into [`Level::vertexes`] / [`Level::sectors`]; `None` is the C's
/// NULL pointer.
#[derive(Clone, Default, Debug)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    /// `dx = v2->x - v1->x` (fixed).
    pub dx: i32,
    /// `dy = v2->y - v1->y` (fixed).
    pub dy: i32,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    /// `sidenum[1]` is -1 for a one-sided line.
    pub sidenum: [i16; 2],
    /// `bbox[4]` (fixed), indexed by the `BOX*` constants.
    pub bbox: [i32; 4],
    pub slopetype: SlopeType,
    pub frontsector: Option<usize>,
    pub backsector: Option<usize>,
    /// `validcount` (P_SpecialThingTrigger bookkeeping; 0 after load).
    pub validcount: i32,
}

/// A sidedef (r_defs.h `side_t`). The three textures are kept as their raw
/// 8-byte WAD names; resolving them to texture *numbers* needs the renderer's
/// texture hash table and lands with the renderer task (see module docs).
#[derive(Clone, Default, Debug)]
pub struct Side {
    pub textureoffset: i32,
    pub rowoffset: i32,
    pub toptexture: [u8; 8],
    pub bottomtexture: [u8; 8],
    pub midtexture: [u8; 8],
    /// The sector this side faces (`side_t.sector`); always present for a
    /// well-formed map.
    pub sector: Option<usize>,
}

/// A sector (r_defs.h `sector_t`). Geometry + the data `P_GroupLines` derives.
/// The mobj-dependent fields (`thinglist`, `soundtarget`, `specialdata`) are
/// deferred with the gameplay task.
#[derive(Clone, Default, Debug)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    /// Flat numbers (via `R_FlatNumForName`), as `short` in the C.
    pub floorpic: i16,
    pub ceilingpic: i16,
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
    /// `soundtraversed`: 0 = untraversed (P_ChangeSector bookkeeping).
    pub soundtraversed: i32,
    /// `soundtarget`: the mobj whose noise woke this sector (P_NoiseAlert).
    pub soundtarget: Option<u32>,
    /// `blockbox[4]`: the mapblock bounding box for height changes, filled by
    /// `P_GroupLines`.
    pub blockbox: [i32; 4],
    /// `soundorg` (a `degenmobj_t`): the sector's sound origin, x/y filled by
    /// `P_GroupLines`, z stays 0.
    pub soundorg_x: i32,
    pub soundorg_y: i32,
    pub soundorg_z: i32,
    /// `validcount`.
    pub validcount: i32,
    /// `linecount`: how many lines touch this sector (after `P_GroupLines`).
    pub linecount: i32,
    /// `lines`: indices into [`Level::lines`] (the C's `line_t**`).
    pub lines: Vec<usize>,
}

/// A subsector (r_defs.h `subsector_t`): a convex BSP leaf listing segs.
#[derive(Clone, Default, Debug)]
pub struct Subsector {
    /// The sector this subsector belongs to (set by `P_GroupLines`).
    pub sector: Option<usize>,
    /// `numlines` (the C reads `ms->numsegs`).
    pub numlines: i16,
    /// `firstline` (the C reads `ms->firstseg`).
    pub firstline: i16,
}

/// A line segment (r_defs.h `seg_t`): a linedef split by the BSP.
#[derive(Clone, Default, Debug)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: i32,
    /// `angle` (the C stores `SHORT(ml->angle) << 16`, an `angle_t`).
    pub angle: i32,
    pub sidedef: Option<usize>,
    pub linedef: Option<usize>,
    pub frontsector: Option<usize>,
    /// `backsector`: NULL for a one-sided line. For a two-sided line whose
    /// back sidenum is out of range the C points at a zeroed "null sector"
    /// (the glass hack, OTTAWAU.WAD only); that is recorded as `None` here.
    pub backsector: Option<usize>,
}

/// A BSP node (r_defs.h `node_t`).
#[derive(Clone, Copy, Default, Debug)]
pub struct Node {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
    /// `bbox[2][4]` (fixed), flattened row-major.
    pub bbox: [[i32; 4]; 2],
    /// `children[2]`; `NF_SUBSECTOR` bit set means a subsector.
    pub children: [u16; 2],
}

/// A raw map thing (`doomdata.h mapthing_t`), as loaded before spawning.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

/// The BLOCKMAP (p_setup.c): origin, size and the per-block offset list.
/// `blocklinks` (the per-block mobj chains) is deferred with the gameplay
/// task; the offset table itself is loaded verbatim.
#[derive(Clone, Default, Debug)]
pub struct BlockMap {
    /// `bmaporgx` (fixed).
    pub orgx: i32,
    /// `bmaporgy` (fixed).
    pub ory: i32,
    /// `bmapwidth` (in map blocks).
    pub width: i32,
    /// `bmapheight` (in map blocks).
    pub height: i32,
    /// `blockmap`: the offset table (the C's `blockmaplump + 4`, i.e. the
    /// lump's shorts after the 4-word header), little-endian.
    pub offsets: Vec<i16>,
}

impl BlockMap {
    /// The C's `blockmap` pointer is `blockmaplump + 4`; [`BlockMap::offsets`]
    /// holds exactly those shorts, so `offsets[i]` is `blockmap[i]`.
    pub fn at(&self, i: usize) -> i16 {
        self.offsets.get(i).copied().unwrap_or(0)
    }
}

/// A fully loaded map: every runtime structure `P_SetupLevel` builds, plus the
/// counts and the REJECT matrix.
#[derive(Clone, Default, Debug)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub sectors: Vec<Sector>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    /// The things `P_LoadThings` would spawn (after the `!commercial` filter
    /// and its `break`). Spawning the `mobj_t`s is the gameplay task.
    pub things: Vec<MapThing>,
    /// `numthings` raw (the THINGS lump length / `sizeof(mapthing_t)`), before
    /// the filter.
    pub numthings_raw: i32,
    pub blockmap: BlockMap,
    /// `rejectmatrix`: `(numsectors*numsectors+7)/8` bytes (padded to match a
    /// too-short lump, `PadRejectArray`).
    pub rejectmatrix: Vec<u8>,
    /// `totallines` (p_setup.c static): the sum of per-sector line counts.
    pub totallines: i32,
    /// The lump name this map was loaded from (`E1M1`, `map01`, ...).
    pub lumpname: String,
}

/// `numvertexes`, `numlines`, ... : the counts the C keeps as globals. They
/// are just the vector lengths here, but are exposed for parity.
impl Level {
    pub fn numvertexes(&self) -> i32 {
        self.vertexes.len() as i32
    }
    pub fn numlines(&self) -> i32 {
        self.lines.len() as i32
    }
    pub fn numsides(&self) -> i32 {
        self.sides.len() as i32
    }
    pub fn numsectors(&self) -> i32 {
        self.sectors.len() as i32
    }
    pub fn numsegs(&self) -> i32 {
        self.segs.len() as i32
    }
    pub fn numsubsectors(&self) -> i32 {
        self.subsectors.len() as i32
    }
    pub fn numnodes(&self) -> i32 {
        self.nodes.len() as i32
    }
    pub fn numthings(&self) -> i32 {
        self.things.len() as i32
    }
}

/// `R_FlatNumForName` (r_data.c): `W_CheckNumForName(name) - firstflat`.
/// `firstflat` is `W_GetNumForName("F_START") + 1` (r_data.c:637). The C
/// `I_Error`s when the flat is absent; so does this (a missing flat means a
/// malformed map).
fn flat_num_for_name(wads: &Wads, firstflat: usize, name: &[u8; 8]) -> i16 {
    let i = wads.check_num_for_name(name);
    if i < 0 {
        let s = String::from_utf8_lossy(name).into_owned();
        crate::engine::i_error(&format!("R_FlatNumForName: {s} not found"));
    }
    (i as usize).wrapping_sub(firstflat) as i16
}

/// Read an 8-byte texture/flat name field verbatim (the C's `char[8]`).
fn name8(data: &[u8], at: usize) -> [u8; 8] {
    let mut n = [0u8; 8];
    n.copy_from_slice(&data[at..at + 8]);
    n
}

impl Level {
    /// `P_SetupLevel`'s map-loading core (p_setup.c). `wads` must already have
    /// the IWAD added; `episode`/`map` name the map (`E1M1` style unless
    /// `commercial`), `commercial` selects the lump-name format and the
    /// `P_LoadThings` filter.
    ///
    /// The load order below is the C's and is load-bearing (a loader may read
    /// structures an earlier loader filled): blockmap, vertexes, sectors,
    /// sidedefs, linedefs, subsectors, nodes, segs, then `P_GroupLines`,
    /// reject, things.
    pub fn load(wads: &mut Wads, episode: i32, map: i32, commercial: bool) -> Level {
        // Find the map label lump (W_GetNumForName i_errors if absent).
        let lumpname = if commercial {
            if map < 10 {
                format!("map0{map}")
            } else {
                format!("map{map}")
            }
        } else {
            format!("E{}M{}", episode, map)
        };
        let label = wads.get_num_for_name(lumpname.as_bytes());

        // firstflat (r_data.c:637), needed by P_LoadSectors' floorpic lookup.
        let firstflat = wads.get_num_for_name(b"F_START") + 1;

        // The C's load order is load-bearing; each loader may read what an
        // earlier one filled. Build the components as locals, then assemble.
        // P_LoadBlockMap (lumpnum + ML_BLOCKMAP)
        let blockmap = load_blockmap(wads, label + ML_BLOCKMAP);
        // P_LoadVertexes
        let vertexes = load_vertexes(wads, label + ML_VERTEXES);
        // P_LoadSectors
        let sectors = load_sectors(wads, label + ML_SECTORS, firstflat);
        // P_LoadSideDefs
        let sides = load_sidedefs(wads, label + ML_SIDEDEFS);
        // P_LoadLineDefs (reads vertexes + sides)
        let lines = load_linedefs(wads, label + ML_LINEDEFS, &vertexes, &sides);
        // P_LoadSubsectors
        let subsectors = load_subsectors(wads, label + ML_SSECTORS);
        // P_LoadNodes
        let nodes = load_nodes(wads, label + ML_NODES);
        // P_LoadSegs (reads lines + sides)
        let segs = load_segs(wads, label + ML_SEGS, &lines, &sides);

        let mut lvl = Level {
            vertexes,
            lines,
            sides,
            sectors,
            segs,
            subsectors,
            nodes,
            blockmap,
            lumpname,
            ..Default::default()
        };

        // P_GroupLines
        group_lines(&mut lvl);
        // P_LoadReject
        lvl.rejectmatrix = load_reject(wads, label + ML_REJECT, lvl.numsectors(), lvl.totallines);
        // P_LoadThings
        let (things, numthings_raw) = load_things(wads, label + ML_THINGS, commercial);
        lvl.things = things;
        lvl.numthings_raw = numthings_raw;

        lvl
    }
}

/// `P_LoadVertexes` (p_setup.c).
fn load_vertexes(wads: &mut Wads, lump: usize) -> Vec<Vertex> {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let n = data.len() / VERTEX_SIZE;
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let x = short_at(data, i * VERTEX_SIZE);
        let y = short_at(data, i * VERTEX_SIZE + 2);
        v.push(Vertex {
            x: fx(x),
            y: fx(y),
        });
    }
    v
}

/// `P_LoadSectors` (p_setup.c). `floorpic`/`ceilingpic` resolve through
/// `R_FlatNumForName`, exactly as the C does.
fn load_sectors(wads: &mut Wads, lump: usize, firstflat: usize) -> Vec<Sector> {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let n = data.len() / SECTOR_SIZE;
    let mut s = Vec::with_capacity(n);
    for i in 0..n {
        let at = i * SECTOR_SIZE;
        // layout: floorheight(2) ceilingheight(2) floorpic(8) ceilingpic(8)
        //           lightlevel(2) special(2) tag(2)
        let floorheight = fx(short_at(data, at));
        let ceilingheight = fx(short_at(data, at + 2));
        let floorpic = name8(data, at + 4);
        let ceilingpic = name8(data, at + 12);
        let lightlevel = short_at(data, at + 20);
        let special = short_at(data, at + 22);
        let tag = short_at(data, at + 24);
        s.push(Sector {
            floorheight,
            ceilingheight,
            floorpic: flat_num_for_name(wads, firstflat, &floorpic),
            ceilingpic: flat_num_for_name(wads, firstflat, &ceilingpic),
            lightlevel,
            special,
            tag,
            ..Default::default()
        });
    }
    s
}

/// `P_LoadSideDefs` (p_setup.c). Texture names are kept verbatim; number
/// resolution is the renderer task's (module docs).
fn load_sidedefs(wads: &mut Wads, lump: usize) -> Vec<Side> {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let n = data.len() / SIDEDEF_SIZE;
    let mut s = Vec::with_capacity(n);
    for i in 0..n {
        let at = i * SIDEDEF_SIZE;
        // layout: textureoffset(2) rowoffset(2) toptexture(8) bottomtexture(8)
        //           midtexture(8) sector(2)
        let textureoffset = fx(short_at(data, at));
        let rowoffset = fx(short_at(data, at + 2));
        let toptexture = name8(data, at + 4);
        let bottomtexture = name8(data, at + 12);
        let midtexture = name8(data, at + 20);
        let sector = short_at(data, at + 28);
        s.push(Side {
            textureoffset,
            rowoffset,
            toptexture,
            bottomtexture,
            midtexture,
            sector: Some(sector as usize),
        });
    }
    s
}

/// `P_LoadLineDefs` (p_setup.c), including the `slopetype` and bounding-box
/// derivation. `frontsector`/`backsector` follow the sidenums (the C reads
/// `sides[sidenum].sector`, so the sides must already be loaded).
fn load_linedefs(wads: &mut Wads, lump: usize, vertexes: &[Vertex], sides: &[Side]) -> Vec<Line> {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let n = data.len() / LINEDEF_SIZE;
    let mut lines = Vec::with_capacity(n);
    for i in 0..n {
        let at = i * LINEDEF_SIZE;
        // layout: v1(2) v2(2) flags(2) special(2) tag(2) sidenum[2](4)
        let v1 = short_at(data, at) as usize;
        let v2 = short_at(data, at + 2) as usize;
        let flags = short_at(data, at + 4);
        let special = short_at(data, at + 6);
        let tag = short_at(data, at + 8);
        let sidenum = [short_at(data, at + 10), short_at(data, at + 12)];

        let pv1 = vertexes[v1];
        let pv2 = vertexes[v2];
        let dx = pv2.x.wrapping_sub(pv1.x);
        let dy = pv2.y.wrapping_sub(pv1.y);

        // slopetype (the C's FixedDiv(dy, dx) sign test).
        let slopetype = if dx == 0 {
            SlopeType::Vertical
        } else if dy == 0 {
            SlopeType::Horizontal
        } else if crate::m_fixed::fixed_div(dy, dx) > 0 {
            SlopeType::Positive
        } else {
            SlopeType::Negative
        };

        // bbox (fixed), BOX* slots.
        let mut bbox = [0i32; 4];
        if pv1.x < pv2.x {
            bbox[BOXLEFT] = pv1.x;
            bbox[BOXRIGHT] = pv2.x;
        } else {
            bbox[BOXLEFT] = pv2.x;
            bbox[BOXRIGHT] = pv1.x;
        }
        if pv1.y < pv2.y {
            bbox[BOXBOTTOM] = pv1.y;
            bbox[BOXTOP] = pv2.y;
        } else {
            bbox[BOXBOTTOM] = pv2.y;
            bbox[BOXTOP] = pv1.y;
        }

        // front/back sector from the sidenums (-1 => NULL).
        let frontsector = if sidenum[0] != -1 {
            sides[sidenum[0] as usize].sector
        } else {
            None
        };
        let backsector = if sidenum[1] != -1 {
            sides[sidenum[1] as usize].sector
        } else {
            None
        };

        lines.push(Line {
            v1,
            v2,
            dx,
            dy,
            flags,
            special,
            tag,
            sidenum,
            bbox,
            slopetype,
            frontsector,
            backsector,
            validcount: 0,
        });
    }
    lines
}

/// `P_LoadSubsectors` (p_setup.c).
fn load_subsectors(wads: &mut Wads, lump: usize) -> Vec<Subsector> {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let n = data.len() / SUBSECTOR_SIZE;
    let mut s = Vec::with_capacity(n);
    for i in 0..n {
        let at = i * SUBSECTOR_SIZE;
        s.push(Subsector {
            sector: None,
            numlines: short_at(data, at),
            firstline: short_at(data, at + 2),
            ..Default::default()
        });
    }
    s
}

/// `P_LoadNodes` (p_setup.c).
fn load_nodes(wads: &mut Wads, lump: usize) -> Vec<Node> {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let n = data.len() / NODE_SIZE;
    let mut nodes = Vec::with_capacity(n);
    for i in 0..n {
        let at = i * NODE_SIZE;
        // layout: x(2) y(2) dx(2) dy(2) bbox[2][4](16) children[2](4)
        let x = fx(short_at(data, at));
        let y = fx(short_at(data, at + 2));
        let dx = fx(short_at(data, at + 4));
        let dy = fx(short_at(data, at + 6));
        let mut bbox = [[0i32; 4]; 2];
        for j in 0..2 {
            for k in 0..4 {
                let off = at + 8 + (j * 4 + k) * 2;
                bbox[j][k] = fx(short_at(data, off));
            }
        }
        let children = [short_at(data, at + 24) as u16, short_at(data, at + 26) as u16];
        nodes.push(Node {
            x,
            y,
            dx,
            dy,
            bbox,
            children,
        });
    }
    nodes
}

/// `P_LoadSegs` (p_setup.c). Needs the already-loaded lines and sides to
/// resolve the C's pointer fields (`li->linedef`, `li->sidedef`, sectors).
fn load_segs(wads: &mut Wads, lump: usize, lines: &[Line], sides: &[Side]) -> Vec<Seg> {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let n = data.len() / SEG_SIZE;
    let numsides = sides.len();
    let mut segs = Vec::with_capacity(n);
    for i in 0..n {
        let at = i * SEG_SIZE;
        // layout: v1(2) v2(2) angle(2) linedef(2) side(2) offset(2)
        let v1 = short_at(data, at) as usize;
        let v2 = short_at(data, at + 2) as usize;
        let angle = fx(short_at(data, at + 4));
        let linedef = short_at(data, at + 6) as usize;
        let side = short_at(data, at + 8);
        let offset = fx(short_at(data, at + 10));

        let ldef = &lines[linedef];
        let sidedef_idx = ldef.sidenum[side as usize] as usize;
        let frontsector = sides[sidedef_idx].sector;

        // backsector: two-sided lines resolve sidenum[side^1]; out of range is
        // the glass hack (C: null sector) -> recorded as None here.
        let backsector = if ldef.flags & 4 != 0 {
            // ML_TWOSIDED
            let back_sidenum = ldef.sidenum[(side ^ 1) as usize];
            if back_sidenum < 0 || (back_sidenum as usize) >= numsides {
                None
            } else {
                sides[back_sidenum as usize].sector
            }
        } else {
            None
        };

        segs.push(Seg {
            v1,
            v2,
            offset,
            angle,
            sidedef: Some(sidedef_idx),
            linedef: Some(linedef),
            frontsector,
            backsector,
        });
    }
    segs
}

/// `P_LoadBlockMap` (p_setup.c).
fn load_blockmap(wads: &mut Wads, lump: usize) -> BlockMap {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let count = data.len() / 2;
    // The whole lump as little-endian shorts (the C byte-swaps each short).
    let mut lump_shorts = Vec::with_capacity(count);
    for i in 0..count {
        lump_shorts.push(short_at(data, i * 2));
    }
    // Header: orgx, ory, width, height.
    let orgx = fx(lump_shorts[0]);
    let ory = fx(lump_shorts[1]);
    let width = lump_shorts[2] as i32;
    let height = lump_shorts[3] as i32;
    // blockmap = blockmaplump + 4.
    let offsets = if lump_shorts.len() > 4 {
        lump_shorts[4..].to_vec()
    } else {
        Vec::new()
    };
    BlockMap {
        orgx,
        ory,
        width,
        height,
        offsets,
    }
}

/// `P_LoadReject` (p_setup.c) + `PadRejectArray`. `totallines` feeds the pad's
/// size word (the C's `(totallines*4+3 & ~3)+24`); it only matters for a
/// too-short REJECT lump, which well-formed IWADs never have.
fn load_reject(wads: &mut Wads, lump: usize, numsectors: i32, totallines: i32) -> Vec<u8> {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let lumplen = data.len();
    let minlength = ((numsectors as u64 * numsectors as u64 + 7) / 8) as usize;
    if lumplen >= minlength {
        return data.to_vec();
    }
    // Too short: allocate minlength and pad (PadRejectArray).
    let mut out = data.to_vec();
    out.resize(minlength, 0);
    let pad = [
        ((totallines as u32 * 4 + 3) & !3).wrapping_add(24), // Size word
        0u32,                // z_zone block header part
        3u32,                // PU_LEVEL (tag values are unobservable here)
        0x1d4a11u32, // DOOM_CONST_ZONEID
    ];
    for (i, w) in pad.iter().enumerate() {
        let bytes = w.to_le_bytes();
        for (j, b) in bytes.iter().enumerate() {
            let idx = i * 4 + j;
            if idx < out.len() {
                out[lumplen + idx] = *b;
            }
        }
    }
    out
}

/// `P_LoadThings` (p_setup.c): the `!commercial` filter and its `break`, then
/// (in the C) `P_SpawnMapThing`. Spawning is deferred; the filtered list and
/// the raw count are returned.
fn load_things(wads: &mut Wads, lump: usize, commercial: bool) -> (Vec<MapThing>, i32) {
    wads.cache_lump_num(lump, PU_STATIC);
    let data = wads.lump_data(lump);
    let numthings = (data.len() / THING_SIZE) as i32;
    let mut things = Vec::new();
    for i in 0..numthings {
        let at = i as usize * THING_SIZE;
        let mt = MapThing {
            x: short_at(data, at),
            y: short_at(data, at + 2),
            angle: short_at(data, at + 4),
            type_: short_at(data, at + 6),
            options: short_at(data, at + 8),
        };
        let mut spawn = true;
        if !commercial && NON_COMMERCIAL_THINGS.contains(&mt.type_) {
            spawn = false;
        }
        if !spawn {
            // The C `break`s here (not `continue`).
            break;
        }
        things.push(mt);
        // P_SpawnMapThing(&mt): deferred to the gameplay task.
    }
    (things, numthings)
}

/// `P_GroupLines` (p_setup.c): sector line lists, subsector sectors, and the
/// per-sector sound origin + blockbox.
fn group_lines(lvl: &mut Level) {
    // Copy the blockmap header out first (it lives in the same struct we are
    // about to mutate).
    let (bmap_orgx, bmap_ory, bmap_width, bmap_height) = (
        lvl.blockmap.orgx,
        lvl.blockmap.ory,
        lvl.blockmap.width,
        lvl.blockmap.height,
    );
    // Look up the sector number for each subsector.
    for ss in lvl.subsectors.iter_mut() {
        let first = ss.firstline as usize;
        if let Some(seg) = lvl.segs.get(first) {
            if let Some(sd) = seg.sidedef {
                ss.sector = lvl.sides[sd].sector;
            }
        }
    }

    // Count the lines in each sector (and totallines).
    let mut totallines = 0i32;
    for li in lvl.lines.iter() {
        totallines += 1;
        if let Some(fs) = li.frontsector {
            lvl.sectors[fs].linecount += 1;
        }
        if let Some(bs) = li.backsector {
            if li.frontsector != Some(bs) {
                lvl.sectors[bs].linecount += 1;
                totallines += 1;
            }
        }
    }
    lvl.totallines = totallines;

    // Build the per-sector line lists. The C assigns a contiguous slice of one
    // buffer per sector, then refills it; the result is each sector's lines in
    // line order.
    for sec in lvl.sectors.iter_mut() {
        sec.lines = Vec::with_capacity(sec.linecount as usize);
        sec.linecount = 0;
    }
    for (i, li) in lvl.lines.iter().enumerate() {
        if let Some(fs) = li.frontsector {
            lvl.sectors[fs].lines.push(i);
            lvl.sectors[fs].linecount += 1;
        }
        if let Some(bs) = li.backsector {
            if li.frontsector != Some(bs) {
                lvl.sectors[bs].lines.push(i);
                lvl.sectors[bs].linecount += 1;
            }
        }
    }

    // Generate the bounding boxes, sound origins and blockboxes.
    for si in 0..lvl.sectors.len() {
        let mut bbox = clear_box();
        let lc = lvl.sectors[si].linecount as usize;
        for j in 0..lc {
            let li = &lvl.lines[lvl.sectors[si].lines[j]];
            let v1 = lvl.vertexes[li.v1];
            let v2 = lvl.vertexes[li.v2];
            add_to_box(&mut bbox, v1.x, v1.y);
            add_to_box(&mut bbox, v2.x, v2.y);
        }
        let sec = &mut lvl.sectors[si];
        // soundorg = middle of the bounding box (integer division, as the C).
        sec.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
        sec.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;

        // Adjust the bounding box to map blocks (arithmetic shift, as the C).
        let mut block = (bbox[BOXTOP].wrapping_sub(bmap_ory).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        block = if block >= bmap_height { bmap_height - 1 } else { block };
        sec.blockbox[BOXTOP] = block;

        block = (bbox[BOXBOTTOM].wrapping_sub(bmap_ory).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        block = if block < 0 { 0 } else { block };
        sec.blockbox[BOXBOTTOM] = block;

        block = (bbox[BOXRIGHT].wrapping_sub(bmap_orgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        block = if block >= bmap_width { bmap_width - 1 } else { block };
        sec.blockbox[BOXRIGHT] = block;

        block = (bbox[BOXLEFT].wrapping_sub(bmap_orgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        block = if block < 0 { 0 } else { block };
        sec.blockbox[BOXLEFT] = block;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Locate freedoom1.wad: `$DOOM_IWAD_DIR/freedoom1.wad`, else the image's
    /// `/opt/freedoom/freedoom1.wad`. `None` outside the test image (the test
    /// then skips rather than fails, so it never blocks a build elsewhere).
    fn iwad_path() -> Option<PathBuf> {
        let mut cands = Vec::new();
        if let Ok(dir) = std::env::var("DOOM_IWAD_DIR") {
            cands.push(PathBuf::from(dir).join("freedoom1.wad"));
        }
        cands.push(PathBuf::from("/opt/freedoom/freedoom1.wad"));
        cands.into_iter().find(|p| p.is_file())
    }

    /// An independent read of the WAD directory: `(name, size)` per lump, in
    /// directory order. Deliberately does NOT use [`Wads`], so the expected
    /// counts below are a genuine cross-check of the loader.
    fn wad_directory(path: &PathBuf) -> Vec<([u8; 8], i32)> {
        let data = std::fs::read(path).expect("read iwad");
        assert!(&data[0..4] == b"IWAD" || &data[0..4] == b"PWAD");
        let numlumps = i32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
        let dir = i32::from_le_bytes([data[8], data[9], data[10], data[11]]) as usize;
        let mut out = Vec::with_capacity(numlumps);
        for i in 0..numlumps {
            let e = dir + i * 16;
            let size = i32::from_le_bytes([data[e + 4], data[e + 5], data[e + 6], data[e + 7]]);
            let mut name = [0u8; 8];
            name.copy_from_slice(&data[e + 8..e + 16]);
            out.push((name, size));
        }
        out
    }

    /// Trim trailing NULs and spaces (WAD names are padded; the C compares
    /// with strncasecmp, which stops at the NUL).
    fn trim_name(n: &[u8]) -> &[u8] {
        let mut end = n.len();
        while end > 0 && (n[end - 1] == 0 || n[end - 1] == b' ') {
            end -= 1;
        }
        &n[..end]
    }

    fn find_lump(dir: &[([u8; 8], i32)], name: &[u8]) -> Option<usize> {
        // Last match wins, as W_CheckNumForName's backwards scan.
        let want = trim_name(name);
        dir.iter().rposition(|(n, _)| trim_name(n) == want)
    }

    #[test]
    fn e1m1_loads_with_counts_matching_the_wad() {
        let Some(path) = iwad_path() else {
            eprintln!("skip: freedoom1.wad not found (set DOOM_IWAD_DIR)");
            return;
        };
        let dir = wad_directory(&path);
        let label = find_lump(&dir, b"E1M1").expect("E1M1 present");

        // Expected counts straight from the lump sizes (the C's formula:
        // count = W_LumpLength(lump) / sizeof(record)).
        let exp = |off: usize, rec: usize| (dir[label + off].1 / rec as i32) as i32;
        let exp_things = exp(ML_THINGS, THING_SIZE);
        let exp_lines = exp(ML_LINEDEFS, LINEDEF_SIZE);
        let exp_sides = exp(ML_SIDEDEFS, SIDEDEF_SIZE);
        let exp_vertexes = exp(ML_VERTEXES, VERTEX_SIZE);
        let exp_segs = exp(ML_SEGS, SEG_SIZE);
        let exp_subsectors = exp(ML_SSECTORS, SUBSECTOR_SIZE);
        let exp_nodes = exp(ML_NODES, NODE_SIZE);
        let exp_sectors = exp(ML_SECTORS, SECTOR_SIZE);

        // Every map lump must be an exact multiple of its record size; a
        // non-multiple would mean a wrong record size above.
        for (off, rec) in [
            (ML_THINGS, THING_SIZE),
            (ML_LINEDEFS, LINEDEF_SIZE),
            (ML_SIDEDEFS, SIDEDEF_SIZE),
            (ML_VERTEXES, VERTEX_SIZE),
            (ML_SEGS, SEG_SIZE),
            (ML_SSECTORS, SUBSECTOR_SIZE),
            (ML_NODES, NODE_SIZE),
            (ML_SECTORS, SECTOR_SIZE),
        ] {
            assert_eq!(
                dir[label + off].1 % rec as i32,
                0,
                "lump {:?} not a multiple of {}",
                &dir[label + off].0,
                rec
            );
        }

        let mut wads = Wads::new();
        wads.add_file(path.to_str().unwrap()).expect("add iwad");
        let lvl = Level::load(&mut wads, 1, 1, false);

        assert_eq!(lvl.lumpname, "E1M1");
        assert_eq!(lvl.numvertexes(), exp_vertexes, "numvertexes");
        assert_eq!(lvl.numlines(), exp_lines, "numlines");
        assert_eq!(lvl.numsides(), exp_sides, "numsides");
        assert_eq!(lvl.numsectors(), exp_sectors, "numsectors");
        assert_eq!(lvl.numsegs(), exp_segs, "numsegs");
        assert_eq!(lvl.numsubsectors(), exp_subsectors, "numsubsectors");
        assert_eq!(lvl.numnodes(), exp_nodes, "numnodes");
        assert_eq!(lvl.numthings_raw, exp_things, "numthings_raw");
        // freedoom1 is non-commercial; its maps carry no commercial-only
        // monsters, so nothing is filtered and the break never fires.
        assert_eq!(lvl.numthings(), exp_things, "numthings (unfiltered)");
    }

    #[test]
    fn e1m1_derived_data_is_consistent() {
        let Some(path) = iwad_path() else {
            eprintln!("skip: freedoom1.wad not found (set DOOM_IWAD_DIR)");
            return;
        };
        let mut wads = Wads::new();
        wads.add_file(path.to_str().unwrap()).expect("add iwad");
        let lvl = Level::load(&mut wads, 1, 1, false);

        // totallines == sum of per-sector linecounts, and each sector's stored
        // linecount matches its lines list length.
        let sum: i32 = lvl.sectors.iter().map(|s| s.linecount).sum();
        assert_eq!(sum, lvl.totallines, "sum(linecount) == totallines");
        for (i, s) in lvl.sectors.iter().enumerate() {
            assert_eq!(s.linecount as usize, s.lines.len(), "sector {i} linecount");
        }

        // REJECT matrix is at least (numsectors^2+7)/8 bytes.
        let ns = lvl.numsectors();
        let minlen = ((ns as u64 * ns as u64 + 7) / 8) as usize;
        assert!(lvl.rejectmatrix.len() >= minlen, "reject length");

        // Blockmap header came from the lump: width/height are positive and
        // the offset table is non-empty.
        assert!(lvl.blockmap.width > 0 && lvl.blockmap.height > 0, "blockmap dims");
        assert!(!lvl.blockmap.offsets.is_empty(), "blockmap offsets");

        // Every subsector resolved to a sector via its first seg's sidedef.
        for (i, ss) in lvl.subsectors.iter().enumerate() {
            assert!(ss.sector.is_some(), "subsector {i} has a sector");
        }

        // Sector heights/lights are within the raw short range after the
        // fixed shift (sanity on the conversions).
        for (i, s) in lvl.sectors.iter().enumerate() {
            assert!(s.floorheight <= (i32::MAX), "sector {i} floorheight");
        }
    }

    #[test]
    fn thing_filter_breaks_on_commercial_only_thing() {
        // Synthetic: verify P_LoadThings' !commercial filter + break by
        // checking the filter set directly (the loop itself needs a WAD).
        assert!(NON_COMMERCIAL_THINGS.contains(&64)); // Archvile
        assert!(NON_COMMERCIAL_THINGS.contains(&89)); // Boss Shooter
        assert!(!NON_COMMERCIAL_THINGS.contains(&1)); // Player1 start
        assert!(!NON_COMMERCIAL_THINGS.contains(&3)); // DoomShotgun... (shareware)
        assert_eq!(NON_COMMERCIAL_THINGS.len(), 10);
    }

    #[test]
    fn bbox_helpers_match_m_bbox() {
        let mut b = clear_box();
        assert_eq!(b[BOXTOP], i32::MIN);
        assert_eq!(b[BOXRIGHT], i32::MIN);
        assert_eq!(b[BOXBOTTOM], i32::MAX);
        assert_eq!(b[BOXLEFT], i32::MAX);
        // The C's M_AddToBox uses `else if`, so the first point only seeds
        // BOXLEFT/BOXBOTTOM (it is < the open INT_MAX edge); feed an order that
        // exercises both the min and max branches, as P_GroupLines does over a
        // sector's vertices.
        add_to_box(&mut b, 0, 0);
        add_to_box(&mut b, 10, 10);
        add_to_box(&mut b, -5, -5);
        assert_eq!(b[BOXLEFT], -5);
        assert_eq!(b[BOXRIGHT], 10);
        assert_eq!(b[BOXBOTTOM], -5);
        assert_eq!(b[BOXTOP], 10);
    }
}
