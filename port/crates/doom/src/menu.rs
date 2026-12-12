//! `m_menu.c`: the control panel — the menu tables, `M_Init`, `M_Ticker`,
//! `M_Drawer`, `M_Responder`, and every `M_*` routine and drawer.
//!
//! The C's `menu_t`/`menuitem_t` tables are static data with function
//! pointers; here they are a const table of [`MenuItem`]s plus a mutable
//! [`MenuDef`] per menu held on the [`Engine`](crate::engine::Engine)
//! (`Engine::menus`), indexed by the `M_*` constants below. `M_Init`
//! mutates MainDef/EpiDef/NewDef, `M_DrawReadThis1` mutates ReadDef1's
//! x/y, and every routine writes `lastOn`, so the tables cannot be const.

use crate::engine::Engine;
use crate::game::{Event, EV_JOYSTICK, EV_KEYDOWN, EV_MOUSE, EV_QUIT, GS_LEVEL};
use crate::hu::{HU_FONTSTART, HU_FONTSIZE};
use crate::info::*;
use crate::stubs::*;
use crate::video::{SCREENHEIGHT, SCREENWIDTH};

/// `p_saveg.h`'s SAVESTRINGSIZE.
pub const SAVESTRINGSIZE: usize = 24;
/// m_menu.c's LINEHEIGHT.
pub const LINEHEIGHT: i32 = 16;
/// m_menu.c's SKULLXOFF.
pub const SKULLXOFF: i32 = -32;
/// `dstrings.h`'s NUM_QUITMESSAGES.
pub const NUM_QUITMESSAGES: i32 = 8;

// The menu indices — the C's `&MainDef` / `&EpiDef` / ... pointers.
pub const M_MAIN: usize = 0;
pub const M_EPI: usize = 1;
pub const M_NEW: usize = 2;
pub const M_OPTIONS: usize = 3;
pub const M_READ1: usize = 4;
pub const M_READ2: usize = 5;
pub const M_SOUND: usize = 6;
pub const M_LOAD: usize = 7;
pub const M_SAVE: usize = 8;
/// The number of menus (the C's nine `menu_t` globals).
pub const NUM_MENUS: usize = 9;

// main_e
const NEWGAME: i16 = 0;
const OPTIONS: i16 = 1;
const LOADGAME: i16 = 2;
const SAVEGAME: i16 = 3;
const READTHIS: i16 = 4;
const QUITDOOM: i16 = 5;
const MAIN_END: i16 = 6;

// episodes_e
const EP1: i16 = 0;
const EP_END: i16 = 4;

// newgame_e
const KILLTHINGS: i16 = 0;
const TOOROUGH: i16 = 1;
const HURTME: i16 = 2;
const VIOLENCE: i16 = 3;
const NIGHTMARE: i16 = 4;
const NEWG_END: i16 = 5;

// options_e
const ENDGAME: i16 = 0;
const MESSAGES: i16 = 1;
const DETAIL: i16 = 2;
const SCRNSIZE: i16 = 3;
const MOUSESENS: i16 = 5;
const SOUNDVOL: i16 = 7;
const OPT_END: i16 = 8;

// read_e / read_e2
const READ1_END: i16 = 1;
const READ2_END: i16 = 1;

// sound_e
const SFX_VOL: i16 = 0;
const MUSIC_VOL: i16 = 2;
const SOUND_END: i16 = 4;

// load_e
const LOAD_END: i16 = 6;

// m_controls.c's menu keys (doomkeys.h values).
const KEY_MENU_ACTIVATE: i32 = 27; // KEY_ESCAPE
const KEY_MENU_UP: i32 = 0xad; // KEY_UPARROW
const KEY_MENU_DOWN: i32 = 0xaf; // KEY_DOWNARROW
const KEY_MENU_LEFT: i32 = 0xac; // KEY_LEFTARROW
const KEY_MENU_RIGHT: i32 = 0xae; // KEY_RIGHTARROW
const KEY_MENU_BACK: i32 = 0x7f; // KEY_BACKSPACE
const KEY_MENU_FORWARD: i32 = 13; // KEY_ENTER
const KEY_MENU_CONFIRM: i32 = 'y' as i32;
const KEY_MENU_ABORT: i32 = 'n' as i32;
const KEY_MENU_HELP: i32 = 0x80 + 0x3b; // KEY_F1
const KEY_MENU_SAVE: i32 = 0x80 + 0x3c; // KEY_F2
const KEY_MENU_LOAD: i32 = 0x80 + 0x3d; // KEY_F3
const KEY_MENU_VOLUME: i32 = 0x80 + 0x3e; // KEY_F4
const KEY_MENU_DETAIL: i32 = 0x80 + 0x3f; // KEY_F5
const KEY_MENU_QSAVE: i32 = 0x80 + 0x40; // KEY_F6
const KEY_MENU_ENDGAME: i32 = 0x80 + 0x41; // KEY_F7
const KEY_MENU_MESSAGES: i32 = 0x80 + 0x42; // KEY_F8
const KEY_MENU_QLOAD: i32 = 0x80 + 0x43; // KEY_F9
const KEY_MENU_QUIT: i32 = 0x80 + 0x44; // KEY_F10
const KEY_MENU_GAMMA: i32 = 0x80 + 0x57; // KEY_F11
const KEY_MENU_INCSREEN: i32 = 0x3d; // KEY_EQUALS
const KEY_MENU_DECSREEN: i32 = 0x2d; // KEY_MINUS
const KEY_MENU_SCREENSHOT: i32 = 0;
const KEY_PAUSE: i32 = 0xff;
const KEY_CAPSLOCK: i32 = 0x80 + 0x3a;
const KEY_NUMLOCK: i32 = 0x80 + 0x45;
const KEY_SCRLCK: i32 = 0x80 + 0x46;
const KEY_BACKSPACE: i32 = 0x7f;
const KEY_ENTER: i32 = 13;
const KEY_ESCAPE: i32 = 27;

/// m_menu.c's `gammamsg[5]`.
const GAMMAMSG: [&str; 5] = [
    GAMMALVL0,
    GAMMALVL1,
    GAMMALVL2,
    GAMMALVL3,
    GAMMALVL4,
];

// d_englsh.h's menu strings.
const PRESSKEY: &str = "press a key.";
const PRESSYN: &str = "press y or n.";
const LOADNET: &str = "you can't do load while in a net game!\n\npress a key.";
const QLOADNET: &str = "you can't quickload during a netgame!\n\npress a key.";
const QSAVESPOT: &str = "you haven't picked a quicksave slot yet!\n\npress a key.";
const SAVEDEAD: &str = "you can't save if you aren't playing!\n\npress a key.";
const QSPROMPT: &str = "quicksave over your game named\n\n'%s'?\n\npress y or n.";
const QLPROMPT: &str = "do you want to quickload the game named\n\n'%s'?\n\npress y or n.";
const NEWGAME_MSG: &str = "you can't start a new game\nwhile in a network game.\n\npress a key.";
const NIGHTMARE_MSG: &str = "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.";
const SWSTRING: &str =
    "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.";
const MSGOFF: &str = "Messages OFF";
const MSGON: &str = "Messages ON";
const NETEND: &str = "you can't end a netgame!\n\npress a key.";
const ENDGAME_MSG: &str = "are you sure you want to end the game?\n\npress y or n.";
const DOSY: &str = "(press y to quit to dos.)";
const DETAILHI: &str = "High detail";
const DETAILLO: &str = "Low detail";
const GAMMALVL0: &str = "Gamma correction OFF";
const GAMMALVL1: &str = "Gamma correction level 1";
const GAMMALVL2: &str = "Gamma correction level 2";
const GAMMALVL3: &str = "Gamma correction level 3";
const GAMMALVL4: &str = "Gamma correction level 4";
const EMPTYSTRING: &str = "empty slot";

/// The C's `void (*routine)(int choice)` — every menu item's handler.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuRoutine {
    None,
    NewGame,
    Episode,
    ChooseSkill,
    LoadGame,
    SaveGame,
    Options,
    EndGame,
    ReadThis,
    ReadThis2,
    QuitDoom,
    ChangeMessages,
    ChangeSensitivity,
    SfxVol,
    MusicVol,
    ChangeDetail,
    SizeDisplay,
    Sound,
    FinishReadThis,
    LoadSelect,
    SaveSelect,
}

/// The C's `void (*routine)()` — each menu's draw routine.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuDraw {
    MainMenu,
    NewGame,
    Episode,
    Options,
    Sound,
    Load,
    Save,
    ReadThis1,
    ReadThis2,
}

/// m_menu.c's `messageRoutine` — the `void (*)(int)` a message carries.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MessageRoutine {
    VerifyNightmare,
    EndGameResponse,
    QuitResponse,
    QuickSaveResponse,
    QuickLoadResponse,
}

/// m_menu.c's `menuitem_t`.
#[derive(Clone, Copy)]
pub struct MenuItem {
    /// 0 = no cursor here, 1 = ok, 2 = arrows ok.
    pub status: i16,
    /// The patch name ("" = none).
    pub name: &'static str,
    pub routine: MenuRoutine,
    /// The hotkey (0 = none).
    pub alpha_key: u8,
}

/// m_menu.c's `menu_t`.
#[derive(Clone)]
pub struct MenuDef {
    pub num_items: i16,
    /// The C's `prevMenu` pointer.
    pub prev_menu: Option<usize>,
    pub items: Vec<MenuItem>,
    pub draw: MenuDraw,
    pub x: i16,
    pub y: i16,
    pub last_on: i16,
}

const fn item(status: i16, name: &'static str, routine: MenuRoutine, alpha_key: u8) -> MenuItem {
    MenuItem { status, name, routine, alpha_key }
}

/// MainMenu[] (m_menu.c:242).
const MAIN_MENU: [MenuItem; 6] = [
    item(1, "M_NGAME", MenuRoutine::NewGame, b'n'),
    item(1, "M_OPTION", MenuRoutine::Options, b'o'),
    item(1, "M_LOADG", MenuRoutine::LoadGame, b'l'),
    item(1, "M_SAVEG", MenuRoutine::SaveGame, b's'),
    item(1, "M_RDTHIS", MenuRoutine::ReadThis, b'r'),
    item(1, "M_QUITG", MenuRoutine::QuitDoom, b'q'),
];

/// EpisodeMenu[] (m_menu.c:275).
const EPISODE_MENU: [MenuItem; 4] = [
    item(1, "M_EPI1", MenuRoutine::Episode, b'k'),
    item(1, "M_EPI2", MenuRoutine::Episode, b't'),
    item(1, "M_EPI3", MenuRoutine::Episode, b'i'),
    item(1, "M_EPI4", MenuRoutine::Episode, b't'),
];

/// NewGameMenu[] (m_menu.c:307).
const NEW_GAME_MENU: [MenuItem; 5] = [
    item(1, "M_JKILL", MenuRoutine::ChooseSkill, b'i'),
    item(1, "M_ROUGH", MenuRoutine::ChooseSkill, b'h'),
    item(1, "M_HURT", MenuRoutine::ChooseSkill, b'h'),
    item(1, "M_ULTRA", MenuRoutine::ChooseSkill, b'u'),
    item(1, "M_NMARE", MenuRoutine::ChooseSkill, b'n'),
];

/// OptionsMenu[] (m_menu.c:344).
const OPTIONS_MENU: [MenuItem; 8] = [
    item(1, "M_ENDGAM", MenuRoutine::EndGame, b'e'),
    item(1, "M_MESSG", MenuRoutine::ChangeMessages, b'm'),
    item(1, "M_DETAIL", MenuRoutine::ChangeDetail, b'g'),
    item(2, "M_SCRNSZ", MenuRoutine::SizeDisplay, b's'),
    item(-1, "", MenuRoutine::None, 0),
    item(2, "M_MSENS", MenuRoutine::ChangeSensitivity, b'm'),
    item(-1, "", MenuRoutine::None, 0),
    item(1, "M_SVOL", MenuRoutine::Sound, b's'),
];

/// ReadMenu1[] (m_menu.c:377).
const READ_MENU1: [MenuItem; 1] = [item(1, "", MenuRoutine::ReadThis2, 0)];

/// ReadMenu2[] (m_menu.c:396).
const READ_MENU2: [MenuItem; 1] = [item(1, "", MenuRoutine::FinishReadThis, 0)];

/// SoundMenu[] (m_menu.c:415).
const SOUND_MENU: [MenuItem; 4] = [
    item(2, "M_SFXVOL", MenuRoutine::SfxVol, b's'),
    item(-1, "", MenuRoutine::None, 0),
    item(2, "M_MUSVOL", MenuRoutine::MusicVol, b'm'),
    item(-1, "", MenuRoutine::None, 0),
];

/// LoadMenu[] / SaveMenu[] (m_menu.c:437 / :459).
const LOAD_MENU: [MenuItem; 6] = [
    item(1, "", MenuRoutine::LoadSelect, b'1'),
    item(1, "", MenuRoutine::LoadSelect, b'2'),
    item(1, "", MenuRoutine::LoadSelect, b'3'),
    item(1, "", MenuRoutine::LoadSelect, b'4'),
    item(1, "", MenuRoutine::LoadSelect, b'5'),
    item(1, "", MenuRoutine::LoadSelect, b'6'),
];

/// The nine `menu_t` globals, in declaration order.
fn menu_table() -> Vec<MenuDef> {
    vec![
    // MainDef (m_menu.c:255)
    MenuDef { num_items: MAIN_END, prev_menu: None, items: MAIN_MENU.to_vec(), draw: MenuDraw::MainMenu, x: 97, y: 64, last_on: 0 },
    // EpiDef (m_menu.c:285)
    MenuDef { num_items: EP_END, prev_menu: Some(M_MAIN), items: EPISODE_MENU.to_vec(), draw: MenuDraw::Episode, x: 48, y: 63, last_on: EP1 },
    // NewDef (m_menu.c:318)
    MenuDef { num_items: NEWG_END, prev_menu: Some(M_EPI), items: NEW_GAME_MENU.to_vec(), draw: MenuDraw::NewGame, x: 48, y: 63, last_on: HURTME },
    // OptionsDef (m_menu.c:358)
    MenuDef { num_items: OPT_END, prev_menu: Some(M_MAIN), items: OPTIONS_MENU.to_vec(), draw: MenuDraw::Options, x: 60, y: 37, last_on: 0 },
    // ReadDef1 (m_menu.c:382)
    MenuDef { num_items: READ1_END, prev_menu: Some(M_MAIN), items: READ_MENU1.to_vec(), draw: MenuDraw::ReadThis1, x: 280, y: 185, last_on: 0 },
    // ReadDef2 (m_menu.c:401)
    MenuDef { num_items: READ2_END, prev_menu: Some(M_READ1), items: READ_MENU2.to_vec(), draw: MenuDraw::ReadThis2, x: 330, y: 175, last_on: 0 },
    // SoundDef (m_menu.c:426)
    MenuDef { num_items: SOUND_END, prev_menu: Some(M_OPTIONS), items: SOUND_MENU.to_vec(), draw: MenuDraw::Sound, x: 80, y: 64, last_on: 0 },
    // LoadDef (m_menu.c:447)
    MenuDef { num_items: LOAD_END, prev_menu: Some(M_MAIN), items: LOAD_MENU.to_vec(), draw: MenuDraw::Load, x: 80, y: 54, last_on: 0 },
    // SaveDef (m_menu.c:469) — numitems is `load_end` in the C too.
    MenuDef { num_items: LOAD_END, prev_menu: Some(M_MAIN), items: LOAD_MENU.to_vec(), draw: MenuDraw::Save, x: 80, y: 54, last_on: 0 },
    ]
}

/// `M_SelectEndMessage` (m_menu.c:1147): doom1 or doom2's end message,
/// indexed by `gametic % NUM_QUITMESSAGES`.
fn m_select_end_message(engine: &Engine) -> &'static str {
    let table: &[&'static str] = if engine.logical_gamemission() == MISSION_DOOM {
        &DOOM1_ENDMSG
    } else {
        &DOOM2_ENDMSG
    };
    table[(engine.gametic.rem_euclid(NUM_QUITMESSAGES)) as usize]
}

/// `doom1_endmsg[]` (dstrings.c:23).
const DOOM1_ENDMSG: [&str; 8] = [
    "are you sure you want to\nquit this great game?",
    "please don't leave, there's more\ndemons to toast!",
    "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.",
    "you're trying to say you like dos\nbetter than me, right?",
    "don't leave yet -- there's a\ndemon around that corner!",
    "ya know, next time you come in here\ni'm gonna toast ya.",
    "go ahead and leave. see if i care.",
];

/// `doom2_endmsg[]` (dstrings.c:35).
const DOOM2_ENDMSG: [&str; 8] = [
    "are you sure you want to\nquit this great game?",
    "you want to quit?\nthen, thou hast lost an eighth!",
    "don't go now, there's a \ndimensional shambler waiting\nat the dos prompt!",
    "get outta here and go back\nto your boring programs.",
    "if i were your boss, i'd \n deathmatch ya in a minute!",
    "look, bud. you leave now\nand you forfeit your body count!",
    "just leave. when you come\nback, i'll be waiting with a bat.",
    "you're lucky i don't smack\nyou for thinking about leaving.",
];

/// `quitsounds[8]` / `quitsounds2[8]` (m_menu.c:1108).
const QUIT_SOUNDS: [i32; 8] = [
    sfx_pldeth,
    sfx_dmpain,
    sfx_popain,
    sfx_slop,
    sfx_telept,
    sfx_posit1,
    sfx_posit3,
    sfx_sgtatk,
];
const QUIT_SOUNDS2: [i32; 8] = [
    sfx_vilact,
    sfx_getpow,
    sfx_boscub,
    sfx_slop,
    sfx_skeswg,
    sfx_kntdth,
    sfx_bspact,
    sfx_sgtatk,
];

/// `M_StringCopy` (m_config.c): a bounded copy, NUL-terminated.
fn m_string_copy(dst: &mut [u8], src: &[u8]) {
    let n = src.len().min(dst.len() - 1);
    dst[..n].copy_from_slice(&src[..n]);
    dst[n] = 0;
}

/// `strlen` over a NUL-terminated buffer.
fn c_strlen(buf: &[u8]) -> usize {
    buf.iter().position(|&b| b == 0).unwrap_or(buf.len())
}

impl Engine {
    /// `M_Init` (m_menu.c:2085).
    pub fn m_init(&mut self) {
        // M_GetSaveGameDir (m_config.c:2087), non-ORIGCODE branch:
        // configdir ("." by default) + "/" + ".savegame/", created on disk.
        self.savegamedir = b"./.savegame/".to_vec();
        let _ = std::fs::create_dir_all("./.savegame");

        self.menus = menu_table();
        self.current_menu = M_MAIN;
        self.menuactive = false;
        self.item_on = self.menus[M_MAIN].last_on;
        self.which_skull = 0;
        self.skull_anim_counter = 10;
        self.screen_size = self.screenblocks - 3;
        self.message_to_print = 0;
        self.message_string = None;
        self.message_routine = None;
        self.message_needs_input = false;
        self.message_last_menu_active = self.menuactive;
        self.quick_save_slot = -1;

        // The version dependencies.
        match self.gamemode {
            MODE_COMMERCIAL => {
                // Commercial has no "read this" entry.
                {
                    let mut m = self.menus[M_MAIN].items.clone();
                    m[READTHIS as usize] = m[QUITDOOM as usize];
                    self.menus[M_MAIN].items = m;
                }
                self.menus[M_MAIN].num_items -= 1;
                self.menus[M_MAIN].y += 8;
                self.menus[M_NEW].prev_menu = Some(M_MAIN);
            }
            _ => {}
        }

        // Pre-Ultimate exes had three episodes.
        if self.gameversion < EXE_ULTIMATE {
            self.menus[M_EPI].num_items -= 1;
        }
    }

    /// `M_Ticker` (m_menu.c:2069): the doomsquank skull counter.
    pub fn m_ticker(&mut self) {
        self.skull_anim_counter -= 1;
        if self.skull_anim_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_anim_counter = 8;
        }
    }

    /// `M_ClearMenus` (m_menu.c:2043).
    pub fn m_clear_menus(&mut self) {
        self.menuactive = false;
    }

    /// `M_SetupNextMenu` (m_menu.c:2055).
    pub fn m_setup_next_menu(&mut self, menu: usize) {
        self.current_menu = menu;
        self.item_on = self.menus[menu].last_on;
    }

    /// `M_StartControlPanel` (m_menu.c:1900).
    pub fn m_start_control_panel(&mut self) {
        if self.menuactive {
            return;
        }
        self.menuactive = true;
        self.current_menu = M_MAIN;
        self.item_on = self.menus[M_MAIN].last_on;
    }

    /// `M_StartMessage` (m_menu.c:1290).
    pub fn m_start_message(&mut self, string: &str, routine: Option<MessageRoutine>, input: bool) {
        self.message_last_menu_active = self.menuactive;
        self.message_to_print = 1;
        self.message_string = Some(string.to_string());
        self.message_routine = routine;
        self.message_needs_input = input;
        self.menuactive = true;
    }

    /// `M_StopMessage` (m_menu.c:1303).
    pub fn m_stop_message(&mut self) {
        self.menuactive = self.message_last_menu_active;
        self.message_to_print = 0;
    }

    /// `M_StringWidth` (m_menu.c:1313).
    pub fn m_string_width(&self, string: &[u8]) -> i32 {
        let mut w = 0;
        for &ch in &string[..c_strlen(string)] {
            let c = ch.to_ascii_uppercase() as i32 - HU_FONTSTART as i32;
            if c < 0 || c >= HU_FONTSIZE as i32 {
                w += 4;
            } else {
                w += i16::from_le_bytes([self.hu.fonts[c as usize][0], self.hu.fonts[c as usize][1]]) as i32;
            }
        }
        w
    }

    /// `M_StringHeight` (m_menu.c:1339).
    pub fn m_string_height(&self, string: &[u8]) -> i32 {
        let height = i16::from_le_bytes([self.hu.fonts[0][2], self.hu.fonts[0][3]]) as i32;
        let mut h = height;
        for &ch in &string[..c_strlen(string)] {
            if ch == b'\n' {
                h += height;
            }
        }
        h
    }

    /// `M_WriteText` (m_menu.c:1358).
    pub fn m_write_text(&mut self, mut x: i32, mut y: i32, string: &[u8]) {
        for &ch in &string[..c_strlen(string)] {
            if ch == b'\n' {
                y += 12;
                continue;
            }
            let c = ch.to_ascii_uppercase() as i32 - HU_FONTSTART as i32;
            if c < 0 || c >= HU_FONTSIZE as i32 {
                x += 4;
                continue;
            }
            let font = self.hu.fonts[c as usize].to_vec();
            let w = i16::from_le_bytes([font[0], font[1]]) as i32;
            if x + w > SCREENWIDTH as i32 {
                break;
            }
            self.v_draw_patch_direct(x, y, &font);
            x += w;
        }
    }

    /// `V_DrawPatchDirect(x, y, W_CacheLumpName(name, PU_CACHE))`.
    pub fn v_draw_patch_direct_name(&mut self, x: i32, y: i32, name: &str) {
        let lump = self.wads.cache_lump_name(name.as_bytes(), crate::w_wad::PU_CACHE);
        let data = self.wads.lump_data(lump).to_vec();
        self.v_draw_patch_direct(x, y, &data);
    }

    /// `V_DrawPatchDirect` (v_video.c): the port's [`Video::draw_patch`].
    pub fn v_draw_patch_direct(&mut self, x: i32, y: i32, patch: &[u8]) {
        self.video.draw_patch(x, y, patch);
    }

    /// `M_DrawThermo` (m_menu.c:1247).
    pub fn m_draw_thermo(&mut self, x: i32, y: i32, therm_width: i32, therm_dot: i32) {
        let mut xx = x;
        self.v_draw_patch_direct_name(xx, y, "M_THERML");
        xx += 8;
        for _ in 0..therm_width {
            self.v_draw_patch_direct_name(xx, y, "M_THERMM");
            xx += 8;
        }
        self.v_draw_patch_direct_name(xx, y, "M_THERMR");
        self.v_draw_patch_direct_name(x + 8 + therm_dot * 8, y, "M_THERMO");
    }

    /// `M_DrawEmptyCell` (m_menu.c:1272).
    pub fn m_draw_empty_cell(&mut self, menu: usize, item: i32) {
        let m = &self.menus[menu];
        self.v_draw_patch_direct_name(
            m.x as i32 - 10,
            m.y as i32 + item * LINEHEIGHT - 1,
            "M_CELL1",
        );
    }

    /// `M_DrawSelCell` (m_menu.c:1281).
    pub fn m_draw_sel_cell(&mut self, menu: usize, item: i32) {
        let m = &self.menus[menu];
        self.v_draw_patch_direct_name(
            m.x as i32 - 10,
            m.y as i32 + item * LINEHEIGHT - 1,
            "M_CELL2",
        );
    }

    /// `M_DrawMainMenu` (m_menu.c:884).
    fn m_draw_main_menu(&mut self) {
        self.v_draw_patch_direct_name(94, 2, "M_DOOM");
    }

    /// `M_DrawNewGame` (m_menu.c:893).
    fn m_draw_new_game(&mut self) {
        self.v_draw_patch_direct_name(96, 14, "M_NEWG");
        self.v_draw_patch_direct_name(54, 38, "M_SKILL");
    }

    /// `M_DrawEpisode` (m_menu.c:915).
    fn m_draw_episode(&mut self) {
        self.v_draw_patch_direct_name(54, 38, "M_EPISOD");
    }

    /// `M_DrawOptions` (m_menu.c:985).
    fn m_draw_options(&mut self) {
        self.v_draw_patch_direct_name(108, 15, "M_OPTTTL");
        let detail_names = ["M_GDHIGH", "M_GDLOW"];
        let msg_names = ["M_MSGOFF", "M_MSGON"];
        let ox = self.menus[M_OPTIONS].x as i32;
        let oy = self.menus[M_OPTIONS].y as i32;
        self.v_draw_patch_direct_name(
            ox + 175,
            oy + LINEHEIGHT * DETAIL as i32,
            detail_names[self.detail_level as usize],
        );
        self.v_draw_patch_direct_name(
            ox + 120,
            oy + LINEHEIGHT * MESSAGES as i32,
            msg_names[usize::from(self.show_messages)],
        );
        self.m_draw_thermo(ox, oy + LINEHEIGHT * (MOUSESENS as i32 + 1), 10, self.mouse_sensitivity);
        self.m_draw_thermo(ox, oy + LINEHEIGHT * (SCRNSIZE as i32 + 1), 9, self.screen_size);
    }

    /// `M_DrawSound` (m_menu.c:838).
    fn m_draw_sound(&mut self) {
        self.v_draw_patch_direct_name(60, 38, "M_SVOL");
        let sx = self.menus[M_SOUND].x as i32;
        let sy = self.menus[M_SOUND].y as i32;
        self.m_draw_thermo(sx, sy + LINEHEIGHT * (SFX_VOL as i32 + 1), 16, self.sfx_volume);
        self.m_draw_thermo(sx, sy + LINEHEIGHT * (MUSIC_VOL as i32 + 1), 16, self.music_volume);
    }

    /// `M_DrawSaveLoadBorder` (m_menu.c:549).
    fn m_draw_save_load_border(&mut self, x: i32, y: i32) {
        self.v_draw_patch_direct_name(x - 8, y + 7, "M_LSLEFT");
        let mut x = x;
        for _ in 0..24 {
            self.v_draw_patch_direct_name(x, y + 7, "M_LSCNTR");
            x += 8;
        }
        self.v_draw_patch_direct_name(x, y + 7, "M_LSRGHT");
    }

    /// `M_DrawLoad` (m_menu.c:530).
    fn m_draw_load(&mut self) {
        self.v_draw_patch_direct_name(72, 28, "M_LOADG");
        let lx = self.menus[M_LOAD].x as i32;
        let ly = self.menus[M_LOAD].y as i32;
        for i in 0..LOAD_END as i32 {
            self.m_draw_save_load_border(lx, ly + LINEHEIGHT * i);
            let s = self.savegamestrings[i as usize];
            self.m_write_text(lx, ly + LINEHEIGHT * i, &s);
        }
    }

    /// `M_DrawSave` (m_menu.c:601).
    fn m_draw_save(&mut self) {
        self.v_draw_patch_direct_name(72, 28, "M_SAVEG");
        let lx = self.menus[M_LOAD].x as i32;
        let ly = self.menus[M_LOAD].y as i32;
        for i in 0..LOAD_END as i32 {
            self.m_draw_save_load_border(lx, ly + LINEHEIGHT * i);
            let s = self.savegamestrings[i as usize];
            self.m_write_text(lx, ly + LINEHEIGHT * i, &s);
        }
        if self.save_string_enter != 0 {
            let i = self.m_string_width(&self.savegamestrings[self.save_slot as usize]);
            self.m_write_text(lx + i, ly + LINEHEIGHT * self.save_slot as i32, b"_");
        }
    }

    /// `M_DrawReadThis1` (m_menu.c:735).
    fn m_draw_read_this1(&mut self) {
        self.inhelpscreens = true;
        let mut lumpname = "CREDIT";
        let mut skullx = 330;
        let mut skully = 175;

        match self.gameversion {
            EXE_DOOM_1_2 | EXE_DOOM_1_666 | EXE_DOOM_1_7 | EXE_DOOM_1_9 | EXE_HACX => {
                if self.gamemode == MODE_COMMERCIAL {
                    lumpname = "HELP";
                    skullx = 330;
                    skully = 165;
                } else {
                    // HELP2 is the first screen shown in Doom 1.
                    lumpname = "HELP2";
                    skullx = 280;
                    skully = 185;
                }
            }
            EXE_ULTIMATE | EXE_CHEX => {
                // Ultimate Doom always displays "HELP1".
                lumpname = "HELP1";
            }
            EXE_FINAL | EXE_FINAL2 => {
                // Final Doom always displays "HELP".
                lumpname = "HELP";
            }
            _ => self.i_error("Unhandled game version"),
        }

        self.v_draw_patch_direct_name(0, 0, lumpname);
        self.menus[M_READ1].x = skullx as i16;
        self.menus[M_READ1].y = skully as i16;
    }

    /// `M_DrawReadThis2` (m_menu.c:820).
    fn m_draw_read_this2(&mut self) {
        self.inhelpscreens = true;
        self.v_draw_patch_direct_name(0, 0, "HELP1");
    }

    /// `M_Drawer` (m_menu.c:1944).
    pub fn m_drawer(&mut self) {
        self.inhelpscreens = false;

        // Horiz. & Vertically center string and print it.
        if self.message_to_print != 0 {
            let message = self.message_string.clone().unwrap_or_default();
            let message = message.into_bytes();
            let mut start = 0usize;
            let mut y = SCREENHEIGHT as i32 / 2 - self.m_string_height(&message) / 2;
            while start < c_strlen(&message) {
                let mut found_newline = false;
                let mut string = Vec::new();
                for i in 0..c_strlen(&message[start..]) {
                    if message[start + i] == b'\n' {
                        string = message[start..=start + i].to_vec();
                        if i < 80 {
                            string[i] = 0;
                        }
                        found_newline = true;
                        start += i + 1;
                        break;
                    }
                }
                if !found_newline {
                    let rest = &message[start..];
                    let n = c_strlen(rest).min(80);
                    string = rest[..n].to_vec();
                    start += c_strlen(&string);
                }
                let x = SCREENWIDTH as i32 / 2 - self.m_string_width(&string) / 2;
                self.m_write_text(x, y, &string);
                y += i16::from_le_bytes([self.hu.fonts[0][2], self.hu.fonts[0][3]]) as i32;
            }
            return;
        }

        if !self.menuactive {
            return;
        }

        let menu = self.current_menu;
        match self.menus[menu].draw {
            MenuDraw::MainMenu => self.m_draw_main_menu(),
            MenuDraw::NewGame => self.m_draw_new_game(),
            MenuDraw::Episode => self.m_draw_episode(),
            MenuDraw::Options => self.m_draw_options(),
            MenuDraw::Sound => self.m_draw_sound(),
            MenuDraw::Load => self.m_draw_load(),
            MenuDraw::Save => self.m_draw_save(),
            MenuDraw::ReadThis1 => self.m_draw_read_this1(),
            MenuDraw::ReadThis2 => self.m_draw_read_this2(),
        }

        // DRAW MENU
        let mut x = self.menus[menu].x as i32;
        let mut y = self.menus[menu].y as i32;
        let max = self.menus[menu].num_items as i32;
        for i in 0..max {
            let name = self.menus[menu].items[i as usize].name;
            if !name.is_empty() {
                self.v_draw_patch_direct_name(x, y, name);
            }
            y += LINEHEIGHT;
        }

        // DRAW SKULL
        let skull = if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        self.v_draw_patch_direct_name(
            x + SKULLXOFF,
            self.menus[menu].y as i32 - 5 + self.item_on as i32 * LINEHEIGHT,
            skull,
        );
    }

    /// `IsNullKey` (m_menu.c:1408).
    fn is_null_key(key: i32) -> bool {
        key == KEY_PAUSE || key == KEY_CAPSLOCK || key == KEY_SCRLCK || key == KEY_NUMLOCK
    }

    /// `M_Responder` (m_menu.c:1416).
    pub fn m_responder(&mut self, ev: &Event) -> bool {
        // In testcontrols mode, none of the function keys should do anything
        // - the only key is escape to quit.
        if self.testcontrols {
            if ev.typ == EV_QUIT
                || (ev.typ == EV_KEYDOWN
                    && (ev.data1 == KEY_MENU_ACTIVATE || ev.data1 == KEY_MENU_QUIT))
            {
                self.i_quit();
                return true;
            }
            return false;
        }

        // "close" button pressed on window?
        if ev.typ == EV_QUIT {
            if self.menuactive
                && self.message_to_print != 0
                && self.message_routine == Some(MessageRoutine::QuitResponse)
            {
                self.m_quit_response(KEY_MENU_CONFIRM);
            } else {
                self.s_start_sound(-1, sfx_swtchn);
                self.m_quit_doom(0);
            }
            return true;
        }

        // key is the key pressed, ch is the actual character typed
        let mut ch = 0i32;
        let mut key = -1i32;

        if ev.typ == EV_JOYSTICK && self.joy_wait < self.i_get_time() {
            if ev.data3 < 0 {
                key = KEY_MENU_UP;
                self.joy_wait = self.i_get_time() + 5;
            } else if ev.data3 > 0 {
                key = KEY_MENU_DOWN;
                self.joy_wait = self.i_get_time() + 5;
            }
            if ev.data2 < 0 {
                key = KEY_MENU_LEFT;
                self.joy_wait = self.i_get_time() + 2;
            } else if ev.data2 > 0 {
                key = KEY_MENU_RIGHT;
                self.joy_wait = self.i_get_time() + 2;
            }
            if ev.data1 & 1 != 0 {
                key = KEY_MENU_FORWARD;
                self.joy_wait = self.i_get_time() + 5;
            }
            if ev.data1 & 2 != 0 {
                key = KEY_MENU_BACK;
                self.joy_wait = self.i_get_time() + 5;
            }
            // joybmenu is -1 (m_controls.c), so the activate button never fires.
        } else if ev.typ == EV_MOUSE && self.mouse_wait < self.i_get_time() {
            self.mousey += ev.data3;
            if self.mousey < self.lasty - 30 {
                key = KEY_MENU_DOWN;
                self.mouse_wait = self.i_get_time() + 5;
                self.lasty -= 30;
                self.mousey = self.lasty;
            } else if self.mousey > self.lasty + 30 {
                key = KEY_MENU_UP;
                self.mouse_wait = self.i_get_time() + 5;
                self.lasty += 30;
                self.mousey = self.lasty;
            }

            self.mousex += ev.data2;
            if self.mousex < self.lastx - 30 {
                key = KEY_MENU_LEFT;
                self.mouse_wait = self.i_get_time() + 5;
                self.lastx -= 30;
                self.mousex = self.lastx;
            } else if self.mousex > self.lastx + 30 {
                key = KEY_MENU_RIGHT;
                self.mouse_wait = self.i_get_time() + 5;
                self.lastx += 30;
                self.mousex = self.lastx;
            }

            if ev.data1 & 1 != 0 {
                key = KEY_MENU_FORWARD;
                self.mouse_wait = self.i_get_time() + 15;
            }
            if ev.data1 & 2 != 0 {
                key = KEY_MENU_BACK;
                self.mouse_wait = self.i_get_time() + 15;
            }
        } else if ev.typ == EV_KEYDOWN {
            key = ev.data1;
            ch = ev.data2;
        }

        if key == -1 {
            return false;
        }

        // Save Game string input
        if self.save_string_enter != 0 {
            match key {
                KEY_BACKSPACE => {
                    if self.save_char_index > 0 {
                        self.save_char_index -= 1;
                        self.savegamestrings[self.save_slot as usize][self.save_char_index as usize] = 0;
                    }
                }
                KEY_ESCAPE => {
                    self.save_string_enter = 0;
                    m_string_copy(
                        &mut self.savegamestrings[self.save_slot as usize],
                        &self.save_old_string,
                    );
                }
                KEY_ENTER => {
                    self.save_string_enter = 0;
                    if self.savegamestrings[self.save_slot as usize][0] != 0 {
                        self.m_do_save(self.save_slot);
                    }
                }
                _ => {
                    // Vanilla has a bug where the shift key is ignored when
                    // entering a savegame name.
                    if self.vanilla_keyboard_mapping {
                        ch = key;
                    }
                    let ch = (ch as u8).to_ascii_uppercase() as i32;
                    if ch != b' ' as i32
                        && ((ch as i32 - HU_FONTSTART as i32) < 0
                            || (ch as i32 - HU_FONTSTART as i32) >= HU_FONTSIZE as i32)
                    {
                        return true;
                    }
                    if ch >= 32
                        && ch <= 127
                        && (self.save_char_index as usize) < SAVESTRINGSIZE - 1
                        && self.m_string_width(&self.savegamestrings[self.save_slot as usize])
                            < (SAVESTRINGSIZE as i32 - 2) * 8
                    {
                        self.savegamestrings[self.save_slot as usize][self.save_char_index as usize] = ch as u8;
                        self.save_char_index += 1;
                        self.savegamestrings[self.save_slot as usize][self.save_char_index as usize] = 0;
                    }
                }
            }
            return true;
        }

        // Take care of any messages that need input
        if self.message_to_print != 0 {
            if self.message_needs_input
                && key != ' ' as i32
                && key != KEY_ESCAPE
                && key != KEY_MENU_CONFIRM
                && key != KEY_MENU_ABORT
            {
                return false;
            }

            self.menuactive = self.message_last_menu_active;
            self.message_to_print = 0;
            if let Some(routine) = self.message_routine {
                match routine {
                    MessageRoutine::VerifyNightmare => self.m_verify_nightmare(key),
                    MessageRoutine::EndGameResponse => self.m_end_game_response(key),
                    MessageRoutine::QuitResponse => self.m_quit_response(key),
                    MessageRoutine::QuickSaveResponse => self.m_quick_save_response(key),
                    MessageRoutine::QuickLoadResponse => self.m_quick_load_response(key),
                }
            }

            self.menuactive = false;
            self.s_start_sound(-1, sfx_swtchx);
            return true;
        }

        if (self.devparm && key == KEY_MENU_HELP) || (key != 0 && key == KEY_MENU_SCREENSHOT) {
            self.g_screen_shot();
            return true;
        }

        // F-Keys
        if !self.menuactive {
            if key == KEY_MENU_DECSREEN {
                // Screen size down
                if self.automapactive || self.hu.chat_on {
                    return false;
                }
                self.m_size_display(0);
                self.s_start_sound(-1, sfx_stnmov);
                return true;
            } else if key == KEY_MENU_INCSREEN {
                // Screen size up
                if self.automapactive || self.hu.chat_on {
                    return false;
                }
                self.m_size_display(1);
                self.s_start_sound(-1, sfx_stnmov);
                return true;
            } else if key == KEY_MENU_HELP {
                self.m_start_control_panel();
                if self.gamemode == MODE_RETAIL {
                    self.current_menu = M_READ2;
                } else {
                    self.current_menu = M_READ1;
                }
                self.item_on = 0;
                self.s_start_sound(-1, sfx_swtchn);
                return true;
            } else if key == KEY_MENU_SAVE {
                self.m_start_control_panel();
                self.s_start_sound(-1, sfx_swtchn);
                self.m_save_game(0);
                return true;
            } else if key == KEY_MENU_LOAD {
                self.m_start_control_panel();
                self.s_start_sound(-1, sfx_swtchn);
                self.m_load_game(0);
                return true;
            } else if key == KEY_MENU_VOLUME {
                self.m_start_control_panel();
                self.current_menu = M_SOUND;
                self.item_on = SFX_VOL;
                self.s_start_sound(-1, sfx_swtchn);
                return true;
            } else if key == KEY_MENU_DETAIL {
                self.m_change_detail(0);
                self.s_start_sound(-1, sfx_swtchn);
                return true;
            } else if key == KEY_MENU_QSAVE {
                self.s_start_sound(-1, sfx_swtchn);
                self.m_quick_save();
                return true;
            } else if key == KEY_MENU_ENDGAME {
                self.s_start_sound(-1, sfx_swtchn);
                self.m_end_game(0);
                return true;
            } else if key == KEY_MENU_MESSAGES {
                self.m_change_messages(0);
                self.s_start_sound(-1, sfx_swtchn);
                return true;
            } else if key == KEY_MENU_QLOAD {
                self.s_start_sound(-1, sfx_swtchn);
                self.m_quick_load();
                return true;
            } else if key == KEY_MENU_QUIT {
                self.s_start_sound(-1, sfx_swtchn);
                self.m_quit_doom(0);
                return true;
            } else if key == KEY_MENU_GAMMA {
                self.usegamma += 1;
                if self.usegamma > 4 {
                    self.usegamma = 0;
                }
                self.players[self.consoleplayer as usize].message =
                    Some(GAMMAMSG[self.usegamma as usize].to_string());
                self.i_set_palette();
                return true;
            }
        }

        // Pop-up menu?
        if !self.menuactive {
            if key == KEY_MENU_ACTIVATE {
                self.m_start_control_panel();
                self.s_start_sound(-1, sfx_swtchn);
                return true;
            }
            return false;
        }

        // Keys usable within menu
        if key == KEY_MENU_DOWN {
            loop {
                if self.item_on + 1 > self.menus[self.current_menu].num_items - 1 {
                    self.item_on = 0;
                } else {
                    self.item_on += 1;
                }
                self.s_start_sound(-1, sfx_pstop);
                if self.menus[self.current_menu].items[self.item_on as usize].status != -1 {
                    break;
                }
            }
            return true;
        } else if key == KEY_MENU_UP {
            loop {
                if self.item_on == 0 {
                    self.item_on = self.menus[self.current_menu].num_items - 1;
                } else {
                    self.item_on -= 1;
                }
                self.s_start_sound(-1, sfx_pstop);
                if self.menus[self.current_menu].items[self.item_on as usize].status != -1 {
                    break;
                }
            }
            return true;
        } else if key == KEY_MENU_LEFT {
            let it = self.menus[self.current_menu].items[self.item_on as usize];
            if it.routine != MenuRoutine::None && it.status == 2 {
                self.s_start_sound(-1, sfx_stnmov);
                self.m_menu_routine(it.routine, 0);
            }
            return true;
        } else if key == KEY_MENU_RIGHT {
            let it = self.menus[self.current_menu].items[self.item_on as usize];
            if it.routine != MenuRoutine::None && it.status == 2 {
                self.s_start_sound(-1, sfx_stnmov);
                self.m_menu_routine(it.routine, 1);
            }
            return true;
        } else if key == KEY_MENU_FORWARD {
            let it = self.menus[self.current_menu].items[self.item_on as usize];
            if it.routine != MenuRoutine::None && it.status != 0 {
                self.menus[self.current_menu].last_on = self.item_on;
                if it.status == 2 {
                    self.m_menu_routine(it.routine, 1);
                    self.s_start_sound(-1, sfx_stnmov);
                } else {
                    self.m_menu_routine(it.routine, self.item_on as i32);
                    self.s_start_sound(-1, sfx_pistol);
                }
            }
            return true;
        } else if key == KEY_MENU_ACTIVATE {
            self.menus[self.current_menu].last_on = self.item_on;
            self.m_clear_menus();
            self.s_start_sound(-1, sfx_swtchx);
            return true;
        } else if key == KEY_MENU_BACK {
            self.menus[self.current_menu].last_on = self.item_on;
            if let Some(prev) = self.menus[self.current_menu].prev_menu {
                self.current_menu = prev;
                self.item_on = self.menus[prev].last_on;
                self.s_start_sound(-1, sfx_swtchn);
            }
            return true;
        } else if ch != 0 || Self::is_null_key(key) {
            // Keyboard shortcut? Vanilla jumps to the scroll bars.
            for i in (self.item_on as i32 + 1)..self.menus[self.current_menu].num_items as i32 {
                if self.menus[self.current_menu].items[i as usize].alpha_key as i32 == ch {
                    self.item_on = i as i16;
                    self.s_start_sound(-1, sfx_pstop);
                    return true;
                }
            }
            for i in 0..=self.item_on as i32 {
                if self.menus[self.current_menu].items[i as usize].alpha_key as i32 == ch {
                    self.item_on = i as i16;
                    self.s_start_sound(-1, sfx_pstop);
                    return true;
                }
            }
        }

        false
    }

    /// Dispatch a [`MenuRoutine`] — the C's `menuitems[i].routine(choice)`.
    fn m_menu_routine(&mut self, routine: MenuRoutine, choice: i32) {
        match routine {
            MenuRoutine::None => {}
            MenuRoutine::NewGame => self.m_new_game(choice),
            MenuRoutine::Episode => self.m_episode(choice),
            MenuRoutine::ChooseSkill => self.m_choose_skill(choice),
            MenuRoutine::LoadGame => self.m_load_game(choice),
            MenuRoutine::SaveGame => self.m_save_game(choice),
            MenuRoutine::Options => self.m_options(choice),
            MenuRoutine::EndGame => self.m_end_game(choice),
            MenuRoutine::ReadThis => self.m_read_this(choice),
            MenuRoutine::ReadThis2 => self.m_read_this2(choice),
            MenuRoutine::QuitDoom => self.m_quit_doom(choice),
            MenuRoutine::ChangeMessages => self.m_change_messages(choice),
            MenuRoutine::ChangeSensitivity => self.m_change_sensitivity(choice),
            MenuRoutine::SfxVol => self.m_sfx_vol(choice),
            MenuRoutine::MusicVol => self.m_music_vol(choice),
            MenuRoutine::ChangeDetail => self.m_change_detail(choice),
            MenuRoutine::SizeDisplay => self.m_size_display(choice),
            MenuRoutine::Sound => self.m_sound(choice),
            MenuRoutine::FinishReadThis => self.m_finish_read_this(choice),
            MenuRoutine::LoadSelect => self.m_load_select(choice),
            MenuRoutine::SaveSelect => self.m_save_select(choice),
        }
    }

    /// `M_ReadSaveStrings` (m_menu.c:503).
    pub fn m_read_save_strings(&mut self) {
        for i in 0..LOAD_END as usize {
            let name = self.p_save_game_file(i as i32);
            match std::fs::read(&name) {
                Ok(data) => {
                    let n = data.len().min(SAVESTRINGSIZE);
                    self.savegamestrings[i][..n].copy_from_slice(&data[..n]);
                    for b in &mut self.savegamestrings[i][n..] {
                        *b = 0;
                    }
                    self.menus[M_LOAD].items[i].status = 1;
                }
                Err(_) => {
                    m_string_copy(&mut self.savegamestrings[i], EMPTYSTRING.as_bytes());
                    self.menus[M_LOAD].items[i].status = 0;
                }
            }
        }
    }

    /// `M_LoadSelect` (m_menu.c:572).
    fn m_load_select(&mut self, choice: i32) {
        let name = self.p_save_game_file(choice);
        self.g_load_game(&name);
        self.m_clear_menus();
    }

    /// `M_LoadGame` (m_menu.c:585).
    fn m_load_game(&mut self, _choice: i32) {
        if self.netgame {
            self.m_start_message(LOADNET, None, false);
            return;
        }
        self.m_setup_next_menu(M_LOAD);
        self.m_read_save_strings();
    }

    /// `M_DoSave` (m_menu.c:622).
    fn m_do_save(&mut self, slot: i32) {
        {
            let desc = self.savegamestrings[slot as usize];
            self.g_save_game(slot, &desc);
        }
        self.m_clear_menus();
        // PICK QUICKSAVE SLOT YET?
        if self.quick_save_slot == -2 {
            self.quick_save_slot = slot;
        }
    }

    /// `M_SaveSelect` (m_menu.c:635).
    fn m_save_select(&mut self, choice: i32) {
        // we are going to be intercepting all chars
        self.save_string_enter = 1;
        self.save_slot = choice;
        m_string_copy(
            &mut self.save_old_string,
            &self.savegamestrings[choice as usize],
        );
        if self.savegamestrings[choice as usize][..c_strlen(&self.savegamestrings[choice as usize])]
            == EMPTYSTRING.as_bytes()[..c_strlen(EMPTYSTRING.as_bytes())]
        {
            self.savegamestrings[choice as usize][0] = 0;
        }
        self.save_char_index = c_strlen(&self.savegamestrings[choice as usize]) as i32;
    }

    /// `M_SaveGame` (m_menu.c:650).
    fn m_save_game(&mut self, _choice: i32) {
        if !self.usergame {
            self.m_start_message(SAVEDEAD, None, false);
            return;
        }
        if self.gamestate != GS_LEVEL {
            return;
        }
        self.m_setup_next_menu(M_SAVE);
        self.m_read_save_strings();
    }

    /// `M_QuickSaveResponse` (m_menu.c:681).
    fn m_quick_save_response(&mut self, key: i32) {
        if key == KEY_MENU_CONFIRM {
            self.m_do_save(self.quick_save_slot);
            self.s_start_sound(-1, sfx_swtchx);
        }
    }

    /// `M_QuickSave` (m_menu.c:690).
    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.s_start_sound(-1, sfx_oof);
            return;
        }
        if self.gamestate != GS_LEVEL {
            return;
        }
        if self.quick_save_slot < 0 {
            self.m_start_control_panel();
            self.m_read_save_strings();
            self.m_setup_next_menu(M_SAVE);
            self.quick_save_slot = -2; // means to pick a slot now
            return;
        }
        let prompt = QSPROMPT.replacen("%s", c_str(&self.savegamestrings[self.quick_save_slot as usize]), 1);
        self.tempstring = prompt.clone().into_bytes();
        self.m_start_message(&prompt, Some(MessageRoutine::QuickSaveResponse), true);
    }

    /// `M_QuickLoadResponse` (m_menu.c:719).
    fn m_quick_load_response(&mut self, key: i32) {
        if key == KEY_MENU_CONFIRM {
            self.m_load_select(self.quick_save_slot);
            self.s_start_sound(-1, sfx_swtchx);
        }
    }

    /// `M_QuickLoad` (m_menu.c:730).
    fn m_quick_load(&mut self) {
        if self.netgame {
            self.m_start_message(QLOADNET, None, false);
            return;
        }
        if self.quick_save_slot < 0 {
            self.m_start_message(QSAVESPOT, None, false);
            return;
        }
        let prompt = QLPROMPT.replacen("%s", c_str(&self.savegamestrings[self.quick_save_slot as usize]), 1);
        self.tempstring = prompt.clone().into_bytes();
        self.m_start_message(&prompt, Some(MessageRoutine::QuickLoadResponse), true);
    }

    /// `M_VerifyNightmare` (m_menu.c:921).
    fn m_verify_nightmare(&mut self, key: i32) {
        if key != KEY_MENU_CONFIRM {
            return;
        }
        self.g_defered_init_new(NIGHTMARE as i32, self.epi + 1, 1);
        self.m_clear_menus();
    }

    /// `M_ChooseSkill` (m_menu.c:929).
    fn m_choose_skill(&mut self, choice: i32) {
        if choice == NIGHTMARE as i32 {
            self.m_start_message(NIGHTMARE_MSG, Some(MessageRoutine::VerifyNightmare), true);
            return;
        }
        self.g_defered_init_new(choice, self.epi + 1, 1);
        self.m_clear_menus();
    }

    /// `M_Episode` (m_menu.c:944).
    fn m_episode(&mut self, choice: i32) {
        if self.gamemode == MODE_SHAREWARE && choice != 0 {
            self.m_start_message(SWSTRING, None, false);
            self.m_setup_next_menu(M_READ1);
            return;
        }

        // Yet another hack...
        let mut choice = choice;
        if self.gamemode == MODE_REGISTERED && choice > 2 {
            eprintln!("M_Episode: 4th episode requires UltimateDOOM\n");
            choice = 0;
        }

        self.epi = choice;
        self.m_setup_next_menu(M_NEW);
    }

    /// `M_NewGame` (m_menu.c:900).
    fn m_new_game(&mut self, _choice: i32) {
        if self.netgame && !self.demoplayback {
            self.m_start_message(NEWGAME_MSG, None, false);
            return;
        }

        // Chex Quest disabled the episode select screen, as did Doom II.
        if self.gamemode == MODE_COMMERCIAL || self.gameversion == EXE_CHEX {
            self.m_setup_next_menu(M_NEW);
        } else {
            self.m_setup_next_menu(M_EPI);
        }
    }

    /// `M_Options` (m_menu.c:1007).
    fn m_options(&mut self, _choice: i32) {
        self.m_setup_next_menu(M_OPTIONS);
    }

    /// `M_ChangeMessages` (m_menu.c:1015).
    fn m_change_messages(&mut self, _choice: i32) {
        self.show_messages = !self.show_messages;
        self.players[self.consoleplayer as usize].message =
            Some(if !self.show_messages { MSGOFF } else { MSGON }.to_string());
        self.hu.message_dontfuckwithme = true;
    }

    /// `M_EndGameResponse` (m_menu.c:1032).
    fn m_end_game_response(&mut self, key: i32) {
        if key != KEY_MENU_CONFIRM {
            return;
        }
        self.menus[self.current_menu].last_on = self.item_on;
        self.m_clear_menus();
        self.d_start_title();
    }

    /// `M_EndGame` (m_menu.c:1043).
    fn m_end_game(&mut self, _choice: i32) {
        if !self.usergame {
            self.s_start_sound(-1, sfx_oof);
            return;
        }
        if self.netgame {
            self.m_start_message(NETEND, None, false);
            return;
        }
        self.m_start_message(ENDGAME_MSG, Some(MessageRoutine::EndGameResponse), true);
    }

    /// `M_ReadThis` (m_menu.c:1062).
    fn m_read_this(&mut self, _choice: i32) {
        self.m_setup_next_menu(M_READ1);
    }

    /// `M_ReadThis2` (m_menu.c:1068).
    fn m_read_this2(&mut self, _choice: i32) {
        // Doom 1.9 had two menus when playing Doom 1; all others had one.
        if self.gameversion <= EXE_DOOM_1_9 && self.gamemode != MODE_COMMERCIAL {
            self.m_setup_next_menu(M_READ2);
        } else {
            // Close the menu
            self.m_finish_read_this(0);
        }
    }

    /// `M_FinishReadThis` (m_menu.c:1086).
    fn m_finish_read_this(&mut self, _choice: i32) {
        self.m_setup_next_menu(M_MAIN);
    }

    /// `M_QuitResponse` (m_menu.c:1131).
    fn m_quit_response(&mut self, key: i32) {
        if key != KEY_MENU_CONFIRM {
            return;
        }
        if !self.netgame {
            if self.gamemode == MODE_COMMERCIAL {
                self.s_start_sound(-1, QUIT_SOUNDS2[(self.gametic >> 2) as usize & 7]);
            } else {
                self.s_start_sound(-1, QUIT_SOUNDS[(self.gametic >> 2) as usize & 7]);
            }
            self.i_wait_vbl(105);
        }
        self.i_quit();
    }

    /// `M_QuitDOOM` (m_menu.c:1166).
    fn m_quit_doom(&mut self, _choice: i32) {
        let msg = m_select_end_message(self);
        let mut out = String::with_capacity(msg.len() + 32);
        out.push_str(msg);
        out.push_str("\n\n");
        out.push_str(DOSY);
        self.endstring = out.clone().into_bytes();
        self.m_start_message(&out, Some(MessageRoutine::QuitResponse), true);
    }

    /// `M_ChangeSensitivity` (m_menu.c:1176).
    fn m_change_sensitivity(&mut self, choice: i32) {
        match choice {
            0 => {
                if self.mouse_sensitivity != 0 {
                    self.mouse_sensitivity -= 1;
                }
            }
            1 => {
                if self.mouse_sensitivity < 9 {
                    self.mouse_sensitivity += 1;
                }
            }
            _ => {}
        }
    }

    /// `M_ChangeDetail` (m_menu.c:1196).
    fn m_change_detail(&mut self, _choice: i32) {
        self.detail_level = 1 - self.detail_level;
        self.r_set_view_size(self.screenblocks, self.detail_level);
        self.players[self.consoleplayer as usize].message =
            Some(if self.detail_level == 0 { DETAILHI } else { DETAILLO }.to_string());
    }

    /// `M_SizeDisplay` (m_menu.c:1211).
    fn m_size_display(&mut self, choice: i32) {
        match choice {
            0 => {
                if self.screen_size > 0 {
                    self.screenblocks -= 1;
                    self.screen_size -= 1;
                }
            }
            1 => {
                if self.screen_size < 8 {
                    self.screenblocks += 1;
                    self.screen_size += 1;
                }
            }
            _ => {}
        }
        self.r_set_view_size(self.screenblocks, self.detail_level);
    }

    /// `M_Sound` (m_menu.c:851).
    fn m_sound(&mut self, _choice: i32) {
        self.m_setup_next_menu(M_SOUND);
    }

    /// `M_SfxVol` (m_menu.c:856).
    fn m_sfx_vol(&mut self, choice: i32) {
        match choice {
            0 => {
                if self.sfx_volume != 0 {
                    self.sfx_volume -= 1;
                }
            }
            1 => {
                if self.sfx_volume < 15 {
                    self.sfx_volume += 1;
                }
            }
            _ => {}
        }
        self.s_set_sfx_volume(self.sfx_volume * 8);
    }

    /// `M_MusicVol` (m_menu.c:871).
    fn m_music_vol(&mut self, choice: i32) {
        match choice {
            0 => {
                if self.music_volume != 0 {
                    self.music_volume -= 1;
                }
            }
            1 => {
                if self.music_volume < 15 {
                    self.music_volume += 1;
                }
            }
            _ => {}
        }
        self.s_set_music_volume(self.music_volume * 8);
    }
}

/// `c_str`: the bytes up to the first NUL (the C's `char*` view).
pub fn c_str(buf: &[u8]) -> &str {
    std::str::from_utf8(&buf[..c_strlen(buf)]).unwrap_or("")
}