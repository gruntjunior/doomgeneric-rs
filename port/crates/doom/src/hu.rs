//! `hu_lib.c` + `hu_stuff.c`: the heads-up text-widget library, the STCFN
//! font, and the HUD state.
//!
//! What runs on the title screen is only `HU_Init` (d_main.c:1778, via
//! `D_DoomMain`): it caches the 63 glyph lumps `STCFN033`..`STCFN095` with
//! `PU_STATIC`. Everything else here is level-play infrastructure, wired at
//! the C's call sites:
//!
//! - `HU_Erase` / `HU_Drawer` — `D_Display` (d_main.c:208 / :247), both
//!   gated `gamestate == GS_LEVEL && gametic`, so the title screen
//!   (GS_DEMOSCREEN) never reaches them.
//! - `HU_Ticker` — `G_Ticker`'s `GS_LEVEL` case, *after* `P_Ticker`
//!   (g_game.c:1011); the port's GS_LEVEL branch is the level-play
//!   `i_error`, so this is unreachable until level play lands.
//! - `HU_Start` — `P_SpawnPlayer` (p_mobj.c:729), level init only.
//! - `HU_dequeueChatChar` — `G_BuildTiccmd` calls it every tic (already
//!   wired in game.rs); the queue is only fed by `HU_queueChatChar`, whose
//!   sole caller is `HU_Responder`.
//!
//! Scope: **`HU_Responder` is not ported.** It reads `key_message_refresh`,
//! `key_multi_msg` and `key_multi_msgplayer` (the m_controls.c bindings the
//! menu task owns) plus `M_StringCopy` (m_misc.c), and its statics
//! (`lastmessage`, `altdown`, `num_nobrainers`) are chat-input state. Marked,
//! not guessed — the same rule menu.rs states for the menu data. Nothing
//! calls it at the title screen (`G_Responder`'s HU leg is marked in
//! game.rs), and the queue it feeds stays empty, so `HU_dequeueChatChar`
//! returns 0 exactly as the C does. `chat_char` (hu_stuff.c's
//! `char chat_char; // remove later.`) is declared and never read in the C;
//! skipped with it. The unused hu_stuff.c-local defines (`HU_TITLEHEIGHT`,
//! `HU_INPUTTOGGLE`, `HU_INPUTWIDTH`, `HU_INPUTHEIGHT`) are omitted — nothing
//! the port transcribes reads them.
//!
//! Rust adaptations (each forced by safe Rust, none observable in the
//! trace — no HU state is hashed, drawn at the title, or hashed into the
//! state):
//!
//! - C's `patch_t*` font pointers become indices into [`Hu::fonts`], owned
//!   copies of the cached lump bytes. The C caches with `PU_STATIC` and
//!   never purges, so the bytes cannot diverge from the cache.
//! - C's `boolean* on` widget flags become [`OnRef`] discriminators resolved
//!   against `Hu`'s fields (`message_on`, `chat_on`, `always_off`). The
//!   pre-`HU_Start` NULL pointer becomes `OnRef::Null`, which [`i_error`]s
//!   if ever resolved — the C segfaults there, and it is unreachable
//!   because `HU_Start` runs at level init, before any `GS_LEVEL` tic.
//! - C's signed `char` stays `u8` for chat characters: every value that can
//!   reach the queue is `' '..'_'`, `KEY_BACKSPACE` (127) or `KEY_ENTER`
//!   (13) — all < 128, where signed and unsigned compare alike.
//! - Reads that are out of bounds in C (a NULL `plr`, a negative map-name
//!   index) `i_error` with the C's consequence named, per the port's rule.

use crate::engine::Engine;
use crate::game::{MAXPLAYERS, TICRATE};
use crate::stubs::{i_error, EXE_CHEX, MISSION_DOOM, MISSION_DOOM2, MISSION_PACK_PLUT, MISSION_PACK_TNT, MODE_COMMERCIAL};
use crate::video::{Video, SCREENWIDTH};
use crate::w_wad::{Wads, PU_STATIC};

// ---- hu_stuff.h ----

/// First font glyph (`'!'`).
pub const HU_FONTSTART: u8 = b'!';
/// Last font glyph (`'_'`).
pub const HU_FONTEND: u8 = b'_';
/// Glyph count: `HU_FONTEND - HU_FONTSTART + 1` = 63.
pub const HU_FONTSIZE: usize = (HU_FONTEND - HU_FONTSTART + 1) as usize;
/// Chat destination meaning "everyone".
pub const HU_BROADCAST: u8 = 5;
pub const HU_MSGX: i32 = 0;
pub const HU_MSGY: i32 = 0;
/// hu_stuff.h's `HU_MSGWIDTH` — declared there; nothing the port
/// transcribes reads it.
#[allow(dead_code)]
pub const HU_MSGWIDTH: i32 = 64;
pub const HU_MSGHEIGHT: i32 = 1;
/// `HU_MSGTIMEOUT` = 4*TICRATE = 140 tics.
pub const HU_MSGTIMEOUT: i32 = 4 * TICRATE;

// ---- hu_lib.h ----

/// The erase key (`KEY_BACKSPACE`).
pub const HU_CHARERASE: u8 = KEY_BACKSPACE;
/// Scrolling text window line count.
pub const HU_MAXLINES: usize = 4;
/// Maximum text line length (plus the NUL).
pub const HU_MAXLINELENGTH: usize = 80;

// ---- doomkeys.h (the two the HU code reads) ----

pub const KEY_BACKSPACE: u8 = 0x7f;
pub const KEY_ENTER: u8 = 13;

// ---- hu_stuff.c locals ----

/// hu_stuff.c's `HU_TITLEX` / `HU_INPUTX` (= HU_MSGX). (`HU_TITLEY` /
/// `HU_INPUTY` are computed — they read the font.)
const HU_TITLEX: i32 = 0;
const HU_INPUTX: i32 = HU_MSGX;
/// hu_stuff.c's chatmail queue size.
const QUEUESIZE: i32 = 128;
/// sounds.h's `soundfx_t`: `sfx_tink` / `sfx_radio` enum positions.
const SFX_TINK: i32 = 87;
const SFX_RADIO: i32 = 108;

// __GENERATED from d_englsh.h — verbatim HUSTR strings; do not hand-edit.__

/// `HUSTR_MSGU` (d_englsh.h) — the queue-overflow message.
pub const HU_STR_MSGU: &str = "[Message unsent]";

/// hu_stuff.c's `player_names[]`.
pub const PLAYER_NAMES: [&str; 4] = ["Green: ", "Indigo: ", "Brown: ", "Red: "];

/// hu_stuff.c's `chat_macros[]` (HU_Responder's macros — the
/// responder is deferred; the table is here because hu_stuff.c
/// declares it, and a chat task will need it).
pub const CHAT_MACROS: [&str; 10] = ["No", "I'm ready to kick butt!", "I'm OK.", "I'm not looking too good!", "Help!", "You suck!", "Next time, scumbag...", "Come here!", "I'll take care of it.", "Yes"];

/// hu_stuff.c's `mapnames[]` — DOOM shareware/registered/retail:
/// HUSTR_E1M1..E4M9, then nine "NEWLEVEL" entries.
pub const MAPNAMES: [&str; 45] = [
    "E1M1: Hangar", // HUSTR_E1M1
    "E1M2: Nuclear Plant", // HUSTR_E1M2
    "E1M3: Toxin Refinery", // HUSTR_E1M3
    "E1M4: Command Control", // HUSTR_E1M4
    "E1M5: Phobos Lab", // HUSTR_E1M5
    "E1M6: Central Processing", // HUSTR_E1M6
    "E1M7: Computer Station", // HUSTR_E1M7
    "E1M8: Phobos Anomaly", // HUSTR_E1M8
    "E1M9: Military Base", // HUSTR_E1M9
    "E2M1: Deimos Anomaly", // HUSTR_E2M1
    "E2M2: Containment Area", // HUSTR_E2M2
    "E2M3: Refinery", // HUSTR_E2M3
    "E2M4: Deimos Lab", // HUSTR_E2M4
    "E2M5: Command Center", // HUSTR_E2M5
    "E2M6: Halls of the Damned", // HUSTR_E2M6
    "E2M7: Spawning Vats", // HUSTR_E2M7
    "E2M8: Tower of Babel", // HUSTR_E2M8
    "E2M9: Fortress of Mystery", // HUSTR_E2M9
    "E3M1: Hell Keep", // HUSTR_E3M1
    "E3M2: Slough of Despair", // HUSTR_E3M2
    "E3M3: Pandemonium", // HUSTR_E3M3
    "E3M4: House of Pain", // HUSTR_E3M4
    "E3M5: Unholy Cathedral", // HUSTR_E3M5
    "E3M6: Mt. Erebus", // HUSTR_E3M6
    "E3M7: Limbo", // HUSTR_E3M7
    "E3M8: Dis", // HUSTR_E3M8
    "E3M9: Warrens", // HUSTR_E3M9
    "E4M1: Hell Beneath", // HUSTR_E4M1
    "E4M2: Perfect Hatred", // HUSTR_E4M2
    "E4M3: Sever The Wicked", // HUSTR_E4M3
    "E4M4: Unruly Evil", // HUSTR_E4M4
    "E4M5: They Will Repent", // HUSTR_E4M5
    "E4M6: Against Thee Wickedly", // HUSTR_E4M6
    "E4M7: And Hell Followed", // HUSTR_E4M7
    "E4M8: Unto The Cruel", // HUSTR_E4M8
    "E4M9: Fear", // HUSTR_E4M9
    "NEWLEVEL", // NEWLEVEL
    "NEWLEVEL", // NEWLEVEL
    "NEWLEVEL", // NEWLEVEL
    "NEWLEVEL", // NEWLEVEL
    "NEWLEVEL", // NEWLEVEL
    "NEWLEVEL", // NEWLEVEL
    "NEWLEVEL", // NEWLEVEL
    "NEWLEVEL", // NEWLEVEL
    "NEWLEVEL", // NEWLEVEL
];

/// hu_stuff.c's `mapnames_commercial[]` — doom2 (HUSTR_1..32),
/// plutonia (PHUSTR_1..32) and tnt (THUSTR_1..32) in one array;
/// HU_TITLE2 / HU_TITLEP / HU_TITLET index it at -1 / -1+32 / -1+64.
pub const MAPNAMES_COMMERCIAL: [&str; 96] = [
    "level 1: entryway", // HUSTR_1
    "level 2: underhalls", // HUSTR_2
    "level 3: the gantlet", // HUSTR_3
    "level 4: the focus", // HUSTR_4
    "level 5: the waste tunnels", // HUSTR_5
    "level 6: the crusher", // HUSTR_6
    "level 7: dead simple", // HUSTR_7
    "level 8: tricks and traps", // HUSTR_8
    "level 9: the pit", // HUSTR_9
    "level 10: refueling base", // HUSTR_10
    "level 11: 'o' of destruction!", // HUSTR_11
    "level 12: the factory", // HUSTR_12
    "level 13: downtown", // HUSTR_13
    "level 14: the inmost dens", // HUSTR_14
    "level 15: industrial zone", // HUSTR_15
    "level 16: suburbs", // HUSTR_16
    "level 17: tenements", // HUSTR_17
    "level 18: the courtyard", // HUSTR_18
    "level 19: the citadel", // HUSTR_19
    "level 20: gotcha!", // HUSTR_20
    "level 21: nirvana", // HUSTR_21
    "level 22: the catacombs", // HUSTR_22
    "level 23: barrels o' fun", // HUSTR_23
    "level 24: the chasm", // HUSTR_24
    "level 25: bloodfalls", // HUSTR_25
    "level 26: the abandoned mines", // HUSTR_26
    "level 27: monster condo", // HUSTR_27
    "level 28: the spirit world", // HUSTR_28
    "level 29: the living end", // HUSTR_29
    "level 30: icon of sin", // HUSTR_30
    "level 31: wolfenstein", // HUSTR_31
    "level 32: grosse", // HUSTR_32
    "level 1: congo", // PHUSTR_1
    "level 2: well of souls", // PHUSTR_2
    "level 3: aztec", // PHUSTR_3
    "level 4: caged", // PHUSTR_4
    "level 5: ghost town", // PHUSTR_5
    "level 6: baron's lair", // PHUSTR_6
    "level 7: caughtyard", // PHUSTR_7
    "level 8: realm", // PHUSTR_8
    "level 9: abattoire", // PHUSTR_9
    "level 10: onslaught", // PHUSTR_10
    "level 11: hunted", // PHUSTR_11
    "level 12: speed", // PHUSTR_12
    "level 13: the crypt", // PHUSTR_13
    "level 14: genesis", // PHUSTR_14
    "level 15: the twilight", // PHUSTR_15
    "level 16: the omen", // PHUSTR_16
    "level 17: compound", // PHUSTR_17
    "level 18: neurosphere", // PHUSTR_18
    "level 19: nme", // PHUSTR_19
    "level 20: the death domain", // PHUSTR_20
    "level 21: slayer", // PHUSTR_21
    "level 22: impossible mission", // PHUSTR_22
    "level 23: tombstone", // PHUSTR_23
    "level 24: the final frontier", // PHUSTR_24
    "level 25: the temple of darkness", // PHUSTR_25
    "level 26: bunker", // PHUSTR_26
    "level 27: anti-christ", // PHUSTR_27
    "level 28: the sewers", // PHUSTR_28
    "level 29: odyssey of noises", // PHUSTR_29
    "level 30: the gateway of hell", // PHUSTR_30
    "level 31: cyberden", // PHUSTR_31
    "level 32: go 2 it", // PHUSTR_32
    "level 1: system control", // THUSTR_1
    "level 2: human bbq", // THUSTR_2
    "level 3: power control", // THUSTR_3
    "level 4: wormhole", // THUSTR_4
    "level 5: hanger", // THUSTR_5
    "level 6: open season", // THUSTR_6
    "level 7: prison", // THUSTR_7
    "level 8: metal", // THUSTR_8
    "level 9: stronghold", // THUSTR_9
    "level 10: redemption", // THUSTR_10
    "level 11: storage facility", // THUSTR_11
    "level 12: crater", // THUSTR_12
    "level 13: nukage processing", // THUSTR_13
    "level 14: steel works", // THUSTR_14
    "level 15: dead zone", // THUSTR_15
    "level 16: deepest reaches", // THUSTR_16
    "level 17: processing area", // THUSTR_17
    "level 18: mill", // THUSTR_18
    "level 19: shipping/respawning", // THUSTR_19
    "level 20: central processing", // THUSTR_20
    "level 21: administration center", // THUSTR_21
    "level 22: habitat", // THUSTR_22
    "level 23: lunar mining project", // THUSTR_23
    "level 24: quarry", // THUSTR_24
    "level 25: baron's den", // THUSTR_25
    "level 26: ballistyx", // THUSTR_26
    "level 27: mount pain", // THUSTR_27
    "level 28: heck", // THUSTR_28
    "level 29: river styx", // THUSTR_29
    "level 30: last call", // THUSTR_30
    "level 31: pharaoh", // THUSTR_31
    "level 32: caribbean", // THUSTR_32
];

/// `DEH_String` (deh_str.h:38): the identity without a dehacked file —
/// the port never loads one.
fn deh_string(s: &str) -> &str {
    s
}

/// C's `boolean* on` widget flag, as a discriminator over the three flags
/// hu_stuff.c passes (`&message_on`, `&chat_on`, `&always_off`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OnRef {
    /// The pre-`HU_Start` NULL pointer (C's zero-initialised statics).
    #[default]
    Null,
    MessageOn,
    ChatOn,
    /// `static boolean always_off = false;` — never set true.
    AlwaysOff,
}

impl OnRef {
    /// `*on` — resolve against [`Hu`]. `Null` is the C's NULL dereference
    /// (a segfault there); it is unreachable because `HU_Start` initialises
    /// every drawn widget before any `GS_LEVEL` tic.
    pub fn get(self, hu: &Hu) -> bool {
        match self {
            OnRef::Null => i_error("HU: widget `on` pointer is NULL (HU_Start has not run; the C segfaults here)"),
            OnRef::MessageOn => hu.message_on,
            OnRef::ChatOn => hu.chat_on,
            OnRef::AlwaysOff => false,
        }
    }
}

// ---- hu_lib.c ----

/// `SHORT(p->field)` (i_swap.h): the little-endian i16 at `at` in a patch.
/// The patch header is width@0, height@2, leftoffset@4, topoffset@6
/// (r_defs.h's `patch_t`).
fn patch_i16(patch: &[u8], at: usize) -> i32 {
    if at + 2 > patch.len() {
        i_error("HU: patch shorter than its header (the C reads zone memory)");
    }
    i16::from_le_bytes([patch[at], patch[at + 1]]) as i32
}

/// The glyph at `base + idx` of the font array — C's `l->f[c - l->sc]`.
fn glyph<'a>(fonts: &'a [Vec<u8>], base: usize, idx: i32) -> &'a [u8] {
    if idx < 0 {
        i_error("HU: negative font glyph index (the C reads out of bounds)");
    }
    match fonts.get(base + idx as usize) {
        Some(p) => p,
        None => i_error("HU: font glyph out of range (the C reads out of bounds)"),
    }
}

/// The widget's `f` — C's `patch_t**`, here the font-array base index.
/// `None` is the C's NULL: only the input buffers carry it, and they are
/// never drawn or erased (their `on` is `always_off`), exactly as in the C.
fn font_base(f: Option<usize>, what: &str) -> usize {
    match f {
        Some(b) => b,
        None => i_error(&format!("HUlib_{what}: NULL font pointer (the C segfaults; unreachable)")),
    }
}

/// `hu_textline_t` (hu_lib.h): one line of text drawn glyph by glyph.
#[derive(Clone)]
pub struct TextLine {
    pub x: i32,
    pub y: i32,
    /// C's `f` (`patch_t**`): font-array base index; `None` is NULL.
    pub f: Option<usize>,
    /// C's `sc` (`startchar`).
    pub sc: i32,
    /// C's `char l[81]` — the bytes, NUL-terminated at `l[len]`.
    pub l: [u8; HU_MAXLINELENGTH + 1],
    /// C's `len`.
    pub len: i32,
    /// C's `needsupdate`.
    pub needsupdate: i32,
}

impl Default for TextLine {
    fn default() -> Self {
        // The C's zero-initialised statics.
        Self {
            x: 0,
            y: 0,
            f: None,
            sc: 0,
            l: [0; HU_MAXLINELENGTH + 1],
            len: 0,
            needsupdate: 0,
        }
    }
}

impl TextLine {
    /// `HUlib_clearTextLine`: `len = 0; l[0] = 0; needsupdate = true`.
    pub fn clear(&mut self) {
        self.len = 0;
        self.l[0] = 0;
        self.needsupdate = 1; // C: true
    }

    /// `HUlib_initTextLine`.
    pub fn init(&mut self, x: i32, y: i32, f: Option<usize>, sc: i32) {
        self.x = x;
        self.y = y;
        self.f = f;
        self.sc = sc;
        self.clear();
    }

    /// `HUlib_addCharToTextLine` — returns whether it was added (false at
    /// `HU_MAXLINELENGTH`, where the C silently drops the char).
    pub fn add_char(&mut self, ch: u8) -> bool {
        if self.len == HU_MAXLINELENGTH as i32 {
            return false;
        }
        self.l[self.len as usize] = ch;
        self.len += 1;
        self.l[self.len as usize] = 0;
        self.needsupdate = 4;
        true
    }

    /// `HUlib_delCharFromTextLine` — returns whether something was removed.
    pub fn del_char(&mut self) -> bool {
        if self.len == 0 {
            return false;
        }
        self.len -= 1;
        self.l[self.len as usize] = 0;
        self.needsupdate = 4;
        true
    }

    /// `HUlib_drawTextLine`. `V_DrawPatchDirect` is `V_DrawPatch` in
    /// doomgeneric (v_video.c:268), so the port's [`Video::draw_patch`] is
    /// the blit. `drawcursor` draws the `'_'` glyph after the text.
    pub fn draw(&self, fonts: &[Vec<u8>], drawcursor: bool, video: &mut Video) {
        let base = font_base(self.f, "drawTextLine");
        let mut x = self.x;
        for i in 0..self.len {
            let b = self.l[i as usize];
            // C: c = toupper((int)l->l[i]) — ASCII letters upper-case;
            // every other byte, >= 0x80 included, passes through.
            let c = if b.is_ascii_lowercase() { b.to_ascii_uppercase() } else { b };
            if c != b' ' && (c as i32) >= self.sc && (c as i32) <= HU_FONTEND as i32 {
                let w = patch_i16(glyph(fonts, base, (c as i32) - self.sc), 0);
                if x + w > SCREENWIDTH as i32 {
                    break;
                }
                video.draw_patch(x, self.y, glyph(fonts, base, (c as i32) - self.sc));
                x += w;
            } else {
                x += 4;
                if x >= SCREENWIDTH as i32 {
                    break;
                }
            }
        }
        // draw the cursor if requested
        if drawcursor
            && x + patch_i16(glyph(fonts, base, (HU_FONTEND as i32) - self.sc), 0) <= SCREENWIDTH as i32
        {
            video.draw_patch(x, self.y, glyph(fonts, base, (HU_FONTEND as i32) - self.sc));
        }
    }

    /// `HUlib_eraseTextLine`. `ctx` carries the globals the C reads
    /// (`automapactive`, `viewwindowx/y`, `viewwidth/height`).
    pub fn erase(&mut self, fonts: &[Vec<u8>], ctx: &EraseCtx) {
        // Only erases when NOT in automap and the screen is reduced, and
        // the text must either need updating or refreshing.
        if !ctx.automapactive && ctx.viewwindowx != 0 && self.needsupdate != 0 {
            let base = font_base(self.f, "eraseTextLine");
            let lh = patch_i16(glyph(fonts, base, 0), 2) + 1;
            let mut y = self.y;
            let mut yoffset = y * SCREENWIDTH as i32;
            while y < self.y + lh {
                if y < ctx.viewwindowy || y >= ctx.viewwindowy + ctx.viewheight {
                    crate::stubs::r_video_erase(yoffset as usize, SCREENWIDTH as i32);
                } else {
                    crate::stubs::r_video_erase(yoffset as usize, ctx.viewwindowx);
                    crate::stubs::r_video_erase(
                        (yoffset + ctx.viewwindowx + ctx.viewwidth) as usize,
                        ctx.viewwindowx,
                    );
                }
                y += 1;
                yoffset += SCREENWIDTH as i32;
            }
        }
        if self.needsupdate != 0 {
            self.needsupdate -= 1;
        }
    }
}

/// `hu_stext_t` (hu_lib.h): a scrolling text window of `h` lines.
#[derive(Clone)]
pub struct SText {
    pub l: [TextLine; HU_MAXLINES],
    /// C's `h` (line count).
    pub h: i32,
    /// C's `cl` (current line).
    pub cl: i32,
    /// C's `on` (`boolean*`).
    pub on: OnRef,
    /// C's `laston`.
    pub laston: bool,
}

impl Default for SText {
    fn default() -> Self {
        // The C's zero-initialised static: `laston` is false until
        // HUlib_initSText sets it true.
        Self {
            l: std::array::from_fn(|_| TextLine::default()),
            h: 0,
            cl: 0,
            on: OnRef::Null,
            laston: false,
        }
    }
}

impl SText {
    /// `HUlib_initSText`. The line pitch reads the font's first glyph
    /// height, as the C's `SHORT(font[0]->height)+1` does.
    pub fn init(
        &mut self,
        x: i32,
        y: i32,
        h: i32,
        font: Option<usize>,
        startchar: i32,
        on: OnRef,
        fonts: &[Vec<u8>],
    ) {
        self.h = h;
        self.on = on;
        self.laston = true;
        self.cl = 0;
        let base = font_base(font, "initSText");
        let lh = patch_i16(glyph(fonts, base, 0), 2) + 1;
        for i in 0..h {
            self.l[i as usize].init(x, y - i * lh, font, startchar);
        }
    }

    /// `HUlib_addLineToSText`: advance the current line (wrapping) and mark
    /// every line for a redraw.
    pub fn add_line(&mut self) {
        self.cl += 1;
        if self.cl == self.h {
            self.cl = 0;
        }
        self.l[self.cl as usize].clear();
        for i in 0..self.h {
            self.l[i as usize].needsupdate = 4;
        }
    }

    /// `HUlib_addMessageToSText` — `prefix` is C's `char*` (0 = NULL).
    /// `msg` is the NUL-terminated message; the port passes the bytes.
    pub fn add_message(&mut self, prefix: Option<&[u8]>, msg: &[u8]) {
        self.add_line();
        if let Some(p) = prefix {
            for &b in p {
                self.l[self.cl as usize].add_char(b);
            }
        }
        for &b in msg {
            self.l[self.cl as usize].add_char(b);
        }
    }

    /// `HUlib_drawSText`. `on` is `*s->on`, resolved by the caller (the
    /// flag cannot change mid-call).
    pub fn draw(&self, on: bool, fonts: &[Vec<u8>], video: &mut Video) {
        if !on {
            return;
        }
        for i in 0..self.h {
            let mut idx = self.cl - i;
            if idx < 0 {
                idx += self.h;
            }
            self.l[idx as usize].draw(fonts, false, video);
        }
    }

    /// `HUlib_eraseSText`. `on` is `*s->on`, resolved by the caller.
    pub fn erase(&mut self, on: bool, fonts: &[Vec<u8>], ctx: &EraseCtx) {
        for i in 0..self.h {
            if self.laston && !on {
                self.l[i as usize].needsupdate = 4;
            }
            self.l[i as usize].erase(fonts, ctx);
        }
        self.laston = on;
    }
}

/// `hu_itext_t` (hu_lib.h): an input line (the chat prompt).
#[derive(Clone)]
pub struct IText {
    pub l: TextLine,
    /// C's `lm` (left margin).
    pub lm: i32,
    /// C's `on` (`boolean*`).
    pub on: OnRef,
    /// C's `laston`.
    pub laston: bool,
}

impl Default for IText {
    fn default() -> Self {
        Self {
            l: TextLine::default(),
            lm: 0,
            on: OnRef::Null,
            laston: false,
        }
    }
}

impl IText {
    /// `HUlib_initIText`.
    pub fn init(&mut self, x: i32, y: i32, font: Option<usize>, startchar: i32, on: OnRef) {
        self.lm = 0;
        self.on = on;
        self.laston = true;
        self.l.init(x, y, font, startchar);
    }

    /// `HUlib_delCharFromIText` — honours the left margin.
    pub fn del_char(&mut self) {
        if self.l.len != self.lm {
            self.l.del_char();
        }
    }

    /// `HUlib_eraseLineFromIText` — backspace to the margin.
    pub fn erase_line(&mut self) {
        while self.lm != self.l.len {
            self.l.del_char();
        }
    }

    /// `HUlib_resetIText`.
    pub fn reset(&mut self) {
        self.lm = 0;
        self.l.clear();
    }

    /// `HUlib_addPrefixToIText`.
    pub fn add_prefix(&mut self, s: &[u8]) {
        for &b in s {
            self.l.add_char(b);
        }
        self.lm = self.l.len;
    }

    /// `HUlib_keyInIText` — returns true if the key was eaten. Accepts
    /// `' '..'_'` (upper-cased), `KEY_BACKSPACE` (to the margin) and
    /// `KEY_ENTER`; everything else is not eaten.
    pub fn key_in(&mut self, ch: u8) -> bool {
        // C: ch = toupper(ch) — unsigned char in; ASCII letters upper.
        let ch = if ch.is_ascii_lowercase() { ch.to_ascii_uppercase() } else { ch };
        if ch >= b' ' && ch <= HU_FONTEND {
            self.l.add_char(ch);
        } else if ch == KEY_BACKSPACE {
            self.del_char();
        } else if ch != KEY_ENTER {
            return false;
        }
        true
    }

    /// `HUlib_drawIText`. `on` is `*it->on`, resolved by the caller.
    pub fn draw(&self, on: bool, fonts: &[Vec<u8>], video: &mut Video) {
        if !on {
            return;
        }
        self.l.draw(fonts, true, video);
    }

    /// `HUlib_eraseIText`. `on` is `*it->on`, resolved by the caller.
    pub fn erase(&mut self, on: bool, fonts: &[Vec<u8>], ctx: &EraseCtx) {
        if self.laston && !on {
            self.l.needsupdate = 4;
        }
        self.l.erase(fonts, ctx);
        self.laston = on;
    }
}

/// The r_main.c / am_map.c globals `HUlib_eraseTextLine` reads, copied out
/// of [`Engine`] before the widget call so the borrows stay disjoint.
#[derive(Clone, Copy)]
pub struct EraseCtx {
    pub automapactive: bool,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
}

// ---- hu_stuff.c ----

/// hu_stuff.c's statics, in one struct. `Hu::new` mirrors the C's
/// zero-initialised statics.
pub struct Hu {
    /// `hu_font[HU_FONTSIZE]`: the cached STCFN patch bytes — glyph
    /// `HU_FONTSTART + i` at index `i`. Empty until `HU_Init`.
    pub fonts: Vec<Vec<u8>>,
    /// `plr = &players[consoleplayer]` (index; `None` until `HU_Start`).
    pub plr: Option<usize>,
    pub w_title: TextLine,
    pub chat_on: bool,
    pub w_chat: IText,
    /// `w_inputbuffer[MAXPLAYERS]` — C passes font NULL + `&always_off`.
    pub w_inputbuffer: [IText; MAXPLAYERS],
    /// `chat_dest[MAXPLAYERS]`.
    pub chat_dest: [u8; MAXPLAYERS],
    pub message_on: bool,
    /// `message_dontfuckwithme` (non-static in the C).
    pub message_dontfuckwithme: bool,
    pub message_nottobefuckedwith: bool,
    pub w_message: SText,
    pub message_counter: i32,
    /// `headsupactive` (init false).
    pub headsupactive: bool,
    /// The chatmail ring queue (`chatchars[QUEUESIZE]`, `head`, `tail`).
    chatchars: [u8; QUEUESIZE as usize],
    head: i32,
    tail: i32,
}

impl Hu {
    pub fn new() -> Self {
        Self {
            fonts: Vec::new(),
            plr: None,
            w_title: TextLine::default(),
            chat_on: false,
            w_chat: IText::default(),
            w_inputbuffer: std::array::from_fn(|_| IText::default()),
            chat_dest: [0; MAXPLAYERS],
            message_on: false,
            message_dontfuckwithme: false,
            message_nottobefuckedwith: false,
            w_message: SText::default(),
            message_counter: 0,
            headsupactive: false,
            chatchars: [0; QUEUESIZE as usize],
            head: 0,
            tail: 0,
        }
    }

    /// `HU_Init`'s font load: `DEH_snprintf(buffer, 9, "STCFN%.3d", j++)`
    /// for j = `'!'`..`'_'` (63 glyphs), `W_CacheLumpName(..., PU_STATIC)`.
    /// `DEH_snprintf` is snprintf (deh_str.h:41). The C keeps the zone
    /// pointers forever; the port owns copies of the same bytes (the cache
    /// is never purged, so they cannot diverge).
    pub fn init_fonts(&mut self, wads: &mut Wads) {
        self.fonts.clear();
        let mut j = HU_FONTSTART as i32;
        for _ in 0..HU_FONTSIZE {
            let name = format!("STCFN{:03}", j);
            j += 1;
            let lump = wads.cache_lump_name(name.as_bytes(), PU_STATIC);
            self.fonts.push(wads.lump_data(lump).to_vec());
        }
    }
}

/// `HU_TITLEY` (hu_stuff.c): `167 - SHORT(hu_font[0]->height)`.
fn hu_title_y(fonts: &[Vec<u8>]) -> i32 {
    167 - font_glyph_height(fonts, 0)
}

/// `HU_INPUTY` (hu_stuff.c): `HU_MSGY + HU_MSGHEIGHT*(height+1)`.
fn hu_input_y(fonts: &[Vec<u8>]) -> i32 {
    HU_MSGY + HU_MSGHEIGHT * (font_glyph_height(fonts, 0) + 1)
}

/// `SHORT(hu_font[glyph]->height)` — the glyph's patch height (offset 2).
fn font_glyph_height(fonts: &[Vec<u8>], glyph: usize) -> i32 {
    match fonts.get(glyph) {
        Some(p) => patch_i16(p, 2),
        None => i_error("HU: font not loaded (HU_Init has not run; the C reads NULL)"),
    }
}

/// A map-name table read with C's index arithmetic; out of range in C is
/// out-of-bounds there too (UB), so it `i_error`s here.
fn table_str<'a>(table: &'a [&'a str], idx: i32) -> &'a str {
    if idx < 0 || idx >= table.len() as i32 {
        i_error("HU_Start: map-name index out of range (the C reads out of bounds)");
    }
    table[idx as usize]
}

impl Engine {
    /// `HU_Init` (hu_stuff.c, via d_main.c:1778): load the STCFN font. The
    /// C's `DEH_printf` banner goes to stdout, which the harness discards;
    /// the port stays silent like its other banners.
    pub fn hu_init(&mut self) {
        // DEH_printf("HU_Init: Setting up heads up display.\n") — discarded.
        self.hu.init_fonts(&mut self.wads);
    }

    /// `HU_Stop` (hu_stuff.c).
    pub fn hu_stop(&mut self) {
        self.hu.headsupactive = false;
    }

    /// `HU_Start` (hu_stuff.c), level init (`P_SpawnPlayer`, p_mobj.c:729):
    /// build the message / title / chat widgets. Unreachable at the title
    /// screen — a level must spawn a player first.
    pub fn hu_start(&mut self) {
        if self.hu.headsupactive {
            self.hu_stop();
        }
        // C: plr = &players[consoleplayer];
        self.hu.plr = Some(self.consoleplayer as usize);
        self.hu.message_on = false;
        self.hu.message_dontfuckwithme = false;
        self.hu.message_nottobefuckedwith = false;
        self.hu.chat_on = false;

        // init the message widget
        self.hu.w_message.init(
            HU_MSGX,
            HU_MSGY,
            HU_MSGHEIGHT,
            Some(0),
            HU_FONTSTART as i32,
            OnRef::MessageOn,
            &self.hu.fonts,
        );

        // init the title text line
        self.hu.w_title.init(HU_TITLEX, hu_title_y(&self.hu.fonts), Some(0), HU_FONTSTART as i32);

        // select the title string
        let mut s: &str = match self.logical_gamemission() {
            MISSION_DOOM => {
                // HU_TITLE = mapnames[(gameepisode-1)*9+gamemap-1]
                table_str(&MAPNAMES, (self.gameepisode - 1) * 9 + self.gamemap - 1)
            }
            MISSION_DOOM2 => table_str(&MAPNAMES_COMMERCIAL, self.gamemap - 1), // HU_TITLE2
            MISSION_PACK_PLUT => table_str(&MAPNAMES_COMMERCIAL, self.gamemap - 1 + 32), // HU_TITLEP
            MISSION_PACK_TNT => table_str(&MAPNAMES_COMMERCIAL, self.gamemap - 1 + 64), // HU_TITLET
            _ => "Unknown level",
        };
        if self.gameversion == EXE_CHEX {
            // HU_TITLE_CHEX = mapnames[gamemap-1] — C reassigns `s`.
            s = table_str(&MAPNAMES, self.gamemap - 1);
        }
        // s = DEH_String(s) — the identity (deh_str.h:38).
        let s = deh_string(s);
        // while (*s) HUlib_addCharToTextLine(&w_title, *(s++));
        for &b in s.as_bytes() {
            self.hu.w_title.add_char(b);
        }

        // init the chat line
        self.hu.w_chat.init(
            HU_INPUTX,
            hu_input_y(&self.hu.fonts),
            Some(0),
            HU_FONTSTART as i32,
            OnRef::ChatOn,
        );
        for i in 0..MAXPLAYERS {
            // C: font 0 (NULL) + &always_off — never drawn.
            self.hu.w_inputbuffer[i].init(0, 0, None, 0, OnRef::AlwaysOff);
        }
        self.hu.headsupactive = true;
    }

    /// `HU_Drawer` (hu_stuff.c, via d_main.c:247): draw the message and
    /// chat widgets, plus the title line when the automap is up.
    pub fn hu_drawer(&mut self) {
        let on = self.hu.w_message.on.get(&self.hu);
        self.hu.w_message.draw(on, &self.hu.fonts, &mut self.video);
        let on = self.hu.w_chat.on.get(&self.hu);
        self.hu.w_chat.draw(on, &self.hu.fonts, &mut self.video);
        if self.automapactive {
            self.hu.w_title.draw(&self.hu.fonts, false, &mut self.video);
        }
    }

    /// `HU_Erase` (hu_stuff.c, via d_main.c:208): erase the widgets.
    pub fn hu_erase(&mut self) {
        let ctx = EraseCtx {
            automapactive: self.automapactive,
            viewwindowx: self.viewwindowx,
            viewwindowy: self.viewwindowy,
            viewwidth: self.viewwidth,
            viewheight: self.viewheight,
        };
        let on = self.hu.w_message.on.get(&self.hu);
        self.hu.w_message.erase(on, &self.hu.fonts, &ctx);
        let on = self.hu.w_chat.on.get(&self.hu);
        self.hu.w_chat.erase(on, &self.hu.fonts, &ctx);
        self.hu.w_title.erase(&self.hu.fonts, &ctx);
    }

    /// `HU_Ticker` (hu_stuff.c, via g_game.c:1011 — G_Ticker's GS_LEVEL
    /// case, after P_Ticker). Unreachable at the title screen.
    pub fn hu_ticker(&mut self) {
        // countdown to message clear
        // C: if (message_counter && !--message_counter)
        if self.hu.message_counter != 0 {
            self.hu.message_counter -= 1;
            if self.hu.message_counter == 0 {
                self.hu.message_on = false;
                self.hu.message_nottobefuckedwith = false;
            }
        }

        // show new messages?
        if self.show_messages || self.hu.message_dontfuckwithme {
            // C: plr->message — plr is NULL before HU_Start (segfault);
            // HU_Ticker only runs in a level, after HU_Start.
            let plr = match self.hu.plr {
                Some(i) => i,
                None => i_error("HU_Ticker: plr is NULL (HU_Start has not run; the C segfaults here)"),
            };
            let msg = self.players[plr].message.clone();
            // C: (plr->message && !message_nottobefuckedwith)
            //    || (plr->message && message_dontfuckwithme)
            if let Some(m) = &msg {
                if !self.hu.message_nottobefuckedwith || self.hu.message_dontfuckwithme {
                    // HUlib_addMessageToSText(&w_message, 0, plr->message)
                    self.hu.w_message.add_message(None, m.as_bytes());
                    self.players[plr].message = None;
                    self.hu.message_on = true;
                    self.hu.message_counter = HU_MSGTIMEOUT;
                    self.hu.message_nottobefuckedwith = self.hu.message_dontfuckwithme;
                    self.hu.message_dontfuckwithme = false;
                }
            }
        }

        // check for incoming chat characters
        if self.netgame {
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                if i as i32 != self.consoleplayer {
                    // C: (c = players[i].cmd.chatchar) — assignment in the
                    // condition. Every queued value is < 128 (the queue
                    // only ever holds ' '..'_', KEY_BACKSPACE, KEY_ENTER),
                    // so C's signed char and the port's u8 compare alike.
                    let c = self.players[i].cmd.chatchar;
                    if c != 0 {
                        if c <= HU_BROADCAST {
                            self.hu.chat_dest[i] = c;
                        } else {
                            let rc = self.hu.w_inputbuffer[i].key_in(c);
                            if rc && c == KEY_ENTER {
                                let len = self.hu.w_inputbuffer[i].l.len;
                                let dest = self.hu.chat_dest[i];
                                if len != 0
                                    && (dest as i32 == self.consoleplayer + 1
                                        || dest as i32 == HU_BROADCAST as i32)
                                {
                                    // C passes DEH_String(player_names[i])
                                    // and w_inputbuffer[i].l.l (the
                                    // NUL-terminated line = l[..len]).
                                    let msg: Vec<u8> =
                                        self.hu.w_inputbuffer[i].l.l[..len as usize].to_vec();
                                    self.hu.w_message.add_message(
                                        Some(deh_string(PLAYER_NAMES[i]).as_bytes()),
                                        &msg,
                                    );
                                    self.hu.message_nottobefuckedwith = true;
                                    self.hu.message_on = true;
                                    self.hu.message_counter = HU_MSGTIMEOUT;
                                    if self.gamemode == MODE_COMMERCIAL {
                                        self.s_start_sound(-1, SFX_RADIO);
                                    } else {
                                        self.s_start_sound(-1, SFX_TINK);
                                    }
                                }
                                self.hu.w_inputbuffer[i].reset();
                            }
                        }
                        self.players[i].cmd.chatchar = 0;
                    }
                }
            }
        }
    }

    /// `HU_queueChatChar` (hu_stuff.c): feed the chatmail queue. The C's
    /// only caller is HU_Responder (deferred), so at the title screen the
    /// queue is always empty.
    pub fn hu_queue_chat_char(&mut self, c: u8) {
        if ((self.hu.head + 1) & (QUEUESIZE - 1)) == self.hu.tail {
            // Queue full: the C overwrites the current player's message
            // (plr->message = DEH_String(HUSTR_MSGU); plr NULL segfaults,
            // as everywhere else before HU_Start).
            let plr = match self.hu.plr {
                Some(i) => i,
                None => i_error("HU_queueChatChar: plr is NULL (the C segfaults here)"),
            };
            self.players[plr].message = Some(deh_string(HU_STR_MSGU).to_string());
        } else {
            self.hu.chatchars[self.hu.head as usize] = c;
            self.hu.head = (self.hu.head + 1) & (QUEUESIZE - 1);
        }
    }

    /// `HU_dequeueChatChar` (hu_stuff.c): pop the chatmail queue; 0 when
    /// empty. `G_BuildTiccmd` calls it every tic (g_game.c).
    pub fn hu_dequeue_chat_char(&mut self) -> u8 {
        if self.hu.head != self.hu.tail {
            let c = self.hu.chatchars[self.hu.tail as usize];
            self.hu.tail = (self.hu.tail + 1) & (QUEUESIZE - 1);
            c
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_line_defaults_match_the_c_zero_initialised_statics() {
        let l = TextLine::default();
        assert_eq!((l.x, l.y, l.sc, l.len, l.needsupdate), (0, 0, 0, 0, 0));
        assert!(l.f.is_none());
        assert_eq!(l.l[0], 0);
        let s = SText::default();
        assert!(!s.laston); // false until initSText
        assert_eq!(s.on, OnRef::Null);
    }

    #[test]
    fn add_and_del_char_follow_the_c() {
        let mut l = TextLine::default();
        assert!(l.add_char(b'A'));
        assert_eq!(l.len, 1);
        assert_eq!(l.l[0], b'A');
        assert_eq!(l.l[1], 0); // NUL terminator
        assert_eq!(l.needsupdate, 4);
        assert!(l.del_char());
        assert_eq!(l.len, 0);
        assert!(!l.del_char()); // empty
        for i in 0..HU_MAXLINELENGTH {
            assert!(l.add_char(b'a' + (i % 26) as u8));
        }
        assert!(!l.add_char(b'!')); // full: silently dropped, as in C
        l.clear();
        assert_eq!(l.len, 0);
        assert_eq!(l.needsupdate, 1); // C: true
    }

    #[test]
    fn key_in_eats_printable_backspace_and_enter() {
        let mut it = IText::default();
        assert!(it.key_in(b'a')); // upper-cased to 'A'
        assert_eq!(it.l.l[0], b'A');
        assert!(it.key_in(KEY_BACKSPACE));
        assert_eq!(it.l.len, 0);
        assert!(it.key_in(KEY_ENTER));
        assert!(!it.key_in(0x01)); // not eaten
        // the margin stops deletes
        it.key_in(b'a');
        it.key_in(b'b');
        it.key_in(b'c');
        assert_eq!(it.l.len, 3);
        it.lm = 2;
        it.del_char();
        assert_eq!(it.l.len, 2);
        it.del_char(); // at the margin: no-op
        assert_eq!(it.l.len, 2);
    }

    #[test]
    fn chat_queue_wraps_and_overflows_into_the_message() {
        let mut e = Engine::new(vec!["doom".to_string()]);
        // empty queue dequeues 0
        assert_eq!(e.hu_dequeue_chat_char(), 0);
        // fill QUEUESIZE-1 slots
        for i in 0..(QUEUESIZE - 1) as u8 {
            e.hu_queue_chat_char(i + 1);
        }
        assert_eq!(e.hu_dequeue_chat_char(), 1);
        // one slot left: the next queue overflows into the player message
        e.hu_queue_chat_char(2);
        e.hu.plr = Some(0);
        e.hu_queue_chat_char(3);
        assert_eq!(e.players[0].message.as_deref(), Some(HU_STR_MSGU));
        // and the queued bytes still come out in order
        assert_eq!(e.hu_dequeue_chat_char(), 2);
    }
}