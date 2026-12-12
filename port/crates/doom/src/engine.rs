//! `d_main.c` + `d_iwad.c` + `d_mode.c` + `w_main.c`: the engine
//! orchestration — `D_DoomMain`'s title path, `D_DoomLoop`,
//! `doomgeneric_Tick`, `D_Display`, the title-page flow, IWAD identification
//! and the game description. The `Engine` struct also carries the state the
//! harness's `state_hash` reads (gametic, gamestate, players, thinkers,
//! sectors, the random indexes), so the runner can hash it directly.
//!
//! The boot order below is the C's, in the C's order; steps that are silent
//! at the title screen are stubbed in `stubs.rs` with a note about what the
//! C really does.

use crate::game::*;
use crate::hu::Hu;
use crate::m_random::Random;
use crate::p_maputl::{DivLine, Intercept};
use crate::p_setup::Level;
use crate::sound::{Channel, MusicInfo, NUMMUSIC, NUMSFX, SNDDEVICE_SB};
use crate::stubs::*;
use crate::w_wad::Wads;
use crate::video::Video;
use crate::Platform;

// `Wads` and the sound module call this as a free function (the C's
// I_Error is one too).
pub use crate::stubs::i_error;

/// The attached platform, as a `&mut dyn Platform`. A macro rather than a
/// method so the borrow is of the `plat` field alone: a method taking
/// `&mut self` would block every other field access in the same expression.
#[macro_export]
macro_rules! plat {
    ($e:expr) => {
        $e.plat.as_mut().expect("Engine: no platform attached").as_mut()
    };
}

/// Every global the title path touches, in one struct. Field comments give
/// the C declaration they mirror.
pub struct Engine {
    // ---- m_argv.c ----
    /// `myargv` (the case's argv: ["doom", "-iwad", <path>, ...]).
    pub args: Vec<String>,

    // ---- w_wad.c / v_video.c / m_random.c ----
    pub wads: Wads,
    pub video: Video,
    pub random: Random,

    // ---- the machine ----
    /// The platform the engine drives itself through, installed by
    /// [`Engine::attach_platform`] before `doom_main`. Every `DG_*` /
    /// `Snd_*` / `Mus_*` call goes through it, so level-play code that has
    /// no platform parameter of its own (`p_mobj`, `p_map`, `hu`) can still
    /// reach sound. [`plat!`] is the accessor.
    pub plat: Option<Box<dyn Platform>>,

    // ---- i_timer.c ----
    /// `basetime` — latched by the first I_GetTimeMS.
    pub basetime: u32,
    pub timer_started: bool,

    // ---- d_loop.c ----
    /// `new_sync` (false: D_StartNetGame's non-ORIGCODE branch).
    pub new_sync: bool,
    /// `ticdup` (1).
    pub ticdup: i32,
    /// `lasttime` — NetUpdate's high-water mark.
    pub lasttime: i32,
    /// `skiptics` — NetUpdate's catch-down counter (static in the C).
    pub skiptics: i32,
    /// TryRunTics' `entertic` high-water mark (static in the C).
    pub oldentertics: i32,
    /// `singletics` (false).
    pub singletics: bool,
    /// `drone` (false — never a network drone here).
    pub drone: bool,
    /// `local_playeringame[NET_MAXPLAYERS]`.
    pub local_playeringame: [bool; NET_MAXPLAYERS],
    /// `player_class` (PLAYER_FIST? — set by D_StartNetGame's settings;
    /// unobservable at the title screen).
    pub player_class: i32,

    // ---- d_net.c ----
    /// `netcmds[MAXPLAYERS]` — RunTic publishes the tic's commands here.
    pub netcmds: [TicCmd; MAXPLAYERS],

    // ---- g_game.c globals ----
    /// `gamestate` — GS_LEVEL (0) until D_DoAdvanceDemo sets GS_DEMOSCREEN.
    pub gamestate: i32,
    pub gameaction: i32,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub paused: bool,
    pub sendpause: bool,
    pub sendsave: bool,
    pub usergame: bool,
    pub timingdemo: bool,
    pub nodrawers: bool,
    pub viewactive: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub playeringame: [bool; MAXPLAYERS],
    pub players: Vec<Player>,
    pub turbodetected: [bool; MAXPLAYERS],
    pub consoleplayer: i32,
    pub displayplayer: i32,
    /// `localplayer` (0).
    pub localplayer: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub demoname: String,
    pub demorecording: bool,
    pub longtics: bool,
    pub lowres_turn: bool,
    pub demoplayback: bool,
    pub netdemo: bool,
    pub singledemo: bool,
    pub precache: bool,
    pub testcontrols: bool,
    pub testcontrols_mousespeed: i32,
    /// `gametic` / `maketic` (d_loop.c's static `maketic`).
    pub gametic: i32,
    pub maketic: i32,
    /// `ticdata[BACKUPTICS]` (d_loop.c's static).
    pub ticdata: Vec<TicCmdSet>,
    /// `consistancy[MAXPLAYERS][BACKUPTICS]`.
    pub consistancy: Vec<Vec<u8>>,
    /// g_game.c's `oldgamestate` (init 0 = GS_LEVEL) — distinct from
    /// D_Display's static `oldgamestate` (-1).
    pub oldgamestate: i32,
    /// `gamekeydown[NUMKEYS]`.
    pub gamekeydown: Vec<bool>,
    pub turnheld: i32,
    pub mousex: i32,
    pub mousey: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub joystrafemove: i32,
    pub joybuttons: Vec<bool>,
    pub savegameslot: i32,
    /// `savedescription[32]`.
    pub savedescription: [u8; 32],
    pub next_weapon: i32,
    pub timelimit: i32,

    // ---- i_input.c ----
    /// `shiftdown`.
    pub shiftdown: i32,

    // ---- d_event.c ----
    /// The event queue.
    pub events: Vec<Event>,

    // ---- m_menu.c ----
    pub menuactive: bool,
    pub item_on: i16,
    pub last_on: i16,
    pub which_skull: i16,
    pub skull_anim_counter: i16,
    pub screen_size: i32,
    pub message_to_print: i32,
    pub message_string: Option<String>,
    pub quick_save_slot: i32,
    pub inhelpscreens: bool,
    pub message_last_menu_active: bool,
    /// `screenblocks` (m_menu.c:78 init 10; M_Init reads it).
    pub screenblocks: i32,
    /// `currentMenu` — an index into [`Engine::menus`] (the C's pointer).
    pub current_menu: usize,
    /// The nine `menu_t` tables. `M_Init` mutates MainDef/EpiDef/NewDef,
    /// `M_DrawReadThis1` mutates ReadDef1's x/y, and every routine writes
    /// `lastOn`, so they live here rather than in a const table.
    pub menus: Vec<crate::menu::MenuDef>,
    /// `messageRoutine` — the C's `void (*)(int)`.
    pub message_routine: Option<crate::menu::MessageRoutine>,
    /// `messageNeedsInput`.
    pub message_needs_input: bool,
    /// `saveStringEnter` / `saveSlot` / `saveCharIndex` / `saveOldString`.
    pub save_string_enter: i32,
    pub save_slot: i32,
    pub save_char_index: i32,
    pub save_old_string: [u8; crate::menu::SAVESTRINGSIZE],
    /// `savegamestrings[10][SAVESTRINGSIZE]`.
    pub savegamestrings: Vec<[u8; crate::menu::SAVESTRINGSIZE]>,
    /// `epi` (M_Episode's episode index).
    pub epi: i32,
    /// `usegamma` (M_Responder's gamma toggle).
    pub usegamma: i32,
    /// `mouseSensitivity` (init 5, m_controls.c).
    pub mouse_sensitivity: i32,
    /// `detailLevel` (init 0).
    pub detail_level: i32,
    /// `devparm` (W_ParseCommandLine sets it from -devparm).
    pub devparm: bool,
    /// `vanilla_keyboard_mapping` (init true).
    pub vanilla_keyboard_mapping: bool,
    /// `endstring[160]` / `tempstring[80]`.
    pub endstring: Vec<u8>,
    pub tempstring: Vec<u8>,
    /// `d_skill` / `d_episode` / `d_map` (G_DeferedInitNew).
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    /// `savename[256]` (G_LoadGame's destination).
    pub savename: Vec<u8>,
    /// `savegamedir` (d_main.c; M_GetSaveGameDir's result).
    pub savegamedir: Vec<u8>,
    /// M_Responder's statics: `joywait`, `mousewait`, `mousey`, `lasty`,
    /// `mousex`, `lastx`. Prefixed `menu_` because i_input.c already owns
    /// `mousex`/`mousey`.
    pub joy_wait: i32,
    pub mouse_wait: i32,
    pub menu_mousey: i32,
    pub lasty: i32,
    pub menu_mousex: i32,
    pub lastx: i32,

    // ---- s_sound.c / i_sound.c ----
    /// s_sound.c's `sfxVolume` / `musicVolume` globals (init 8) — D_DoomMain
    /// passes `sfxVolume*8, musicVolume*8` to S_Init.
    pub sfx_volume: i32,
    pub music_volume: i32,
    /// `snd_SfxVolume` (set by S_SetSfxVolume).
    pub snd_sfx_volume: i32,
    /// `snd_musicdevice` / `snd_sfxdevice` (init SNDDEVICE_SB).
    pub snd_musicdevice: i32,
    pub snd_sfxdevice: i32,
    /// The selected modules (i_sound.c's static pointers).
    pub sound_module: bool,
    pub music_module: bool,
    /// `mus_playing` (index into S_music, None = NULL).
    pub mus_playing: Option<usize>,
    /// `mus_paused` (static in s_sound.c).
    pub mus_paused: bool,
    /// `channels[snd_channels]` (Z_Malloc'd in S_Init).
    pub channels: Vec<Channel>,
    /// `S_sfx[NUMSFX]`'s runtime half (`usefulness`, `lumpnum`); the static
    /// half is [`S_SFX`](crate::sound::S_SFX).
    pub s_sfx: Vec<crate::sound::SfxRuntime>,
    /// `sfx_prefix` — the harness's `Snd_Init` flag, kept so
    /// `I_GetSfxLumpNum` can build the same lump name.
    pub sfx_prefix: bool,
    /// `S_music[NUMMUSIC]` (static table; lumpnum/data/handle cache).
    pub s_music: Vec<MusicInfo>,

    // ---- d_main.c ----
    /// `gamemode` / `gamemission` (d_mode.h enums).
    pub gamemode: i32,
    pub gamemission: i32,
    /// `gameversion` (set by InitGameVersion).
    pub gameversion: i32,
    /// `gamedescription` (char* in the C; the **T** line's title).
    pub gamedescription: String,
    /// `pagetic` / `pagename` (d_main.c's page flow).
    pub pagetic: i32,
    pub pagename: &'static str,
    pub demosequence: i32,
    pub advancedemo: bool,
    /// f_wipe.c's `wipegamestate` (init GS_DEMOSCREEN).
    pub wipegamestate: i32,
    /// `bfgedition` (false).
    pub bfgedition: bool,
    /// am_map.c's `automapactive` (false) — read by the state hash.
    pub automapactive: bool,
    pub storedemo: bool,
    pub startloadgame: i32,
    pub autostart: bool,
    pub startskill: i32,
    pub startepisode: i32,
    pub startmap: i32,
    /// r_main.c's `setsizeneeded`.
    pub setsizeneeded: bool,
    /// D_Display's static `borderdrawcount`.
    pub borderdrawcount: i32,
    /// D_Display's static `oldgamestate` (init -1) — distinct from g_game's.
    pub display_oldgamestate: i32,
    /// i_system.c's `screensaver_mode`.
    pub screensaver_mode: bool,
    /// d_loop.c's `net_client_connected`.
    pub net_client_connected: bool,

    // ---- hu_stuff.c / hu_lib.c ----
    /// The heads-up display: STCFN font, widgets, message state and the
    /// chatmail queue (hu_stuff.c's statics).
    pub hu: Hu,
    /// r_main.c's view-window globals — `HUlib_eraseTextLine` reads them;
    /// `R_ExecuteSetViewSize` sets them (level play), so they are zero
    /// until then, matching the C's zero-initialised globals.
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    /// m_menu.c's `showMessages` (init 1) — `HU_Ticker` reads it.
    pub show_messages: bool,

    // ---- level state (empty at the title screen; the state hash reads it) ----
    /// The thinker list (thinkercap in the C). Empty: P_Init spawns none.
    pub thinkers: Vec<Thinker>,
    /// The sector list. Empty: no level is ever loaded.
    pub sectors: Vec<Sector>,
    /// `numsectors` (0).
    pub numsectors: i32,
    /// `leveltime` (0 at the title screen — only P_Ticker advances it).
    pub leveltime: i32,

    // ---- p_mobj.c / p_map.c / p_maputl.c / r_main.c (movement + view) ----
    /// The loaded level (`P_SetupLevel`). `None` at the title screen.
    pub level: Option<Level>,
    /// `blocklinks[bmapwidth*bmapheight]`: head of each blockmap cell's thing
    /// list (index into `thinkers`, -1 = NULL).
    pub blocklinks: Vec<i32>,
    /// `sector->thinglist` per sector (index into `thinkers`, -1 = NULL).
    pub sector_thinglist: Vec<i32>,
    /// `validcount` (p_maputl.c).
    pub validcount: i32,
    /// `onground` (p_user.c).
    pub onground: bool,
    /// `intercepts[MAXINTERCEPTS]` (p_maputl.c).
    pub intercepts: Vec<Intercept>,
    /// `intercept_p` (p_maputl.c).
    pub intercept_p: usize,
    /// `trace` (p_maputl.c's divline_t).
    pub trace: DivLine,
    /// `earlyout` (PT_EARLYOUT, p_maputl.c).
    pub earlyout: bool,
    /// `opentop`/`openbottom`/`openrange`/`lowfloor` (P_LineOpening).
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    /// P_CheckPosition / P_TryMove scratch (p_map.c).
    pub tmbbox: [i32; 4],
    pub tmthing: Option<u32>,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub floatok: bool,
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    /// P_SlideMove scratch (p_map.c).
    pub leadx: i32,
    pub leady: i32,
    pub trailx: i32,
    pub traily: i32,
    pub bestslidefrac: i32,
    pub secondslidefrac: i32,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: Option<u32>,
    pub tmxmove: i32,
    pub tmymove: i32,
    /// P_AimLineAttack / P_LineAttack scratch (p_map.c).
    pub linetarget: Option<u32>,
    pub shootthing: Option<u32>,
    pub shootz: i32,
    pub la_damage: i32,
    pub attackrange: i32,
    pub aimslope: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    /// P_UseLines (p_map.c).
    pub usething: Option<u32>,
    /// P_RadiusAttack (p_map.c).
    pub bombspot: Option<u32>,
    pub bombsource: Option<u32>,
    pub bombdamage: i32,
    /// P_ChangeSector (p_map.c).
    pub crushchange: bool,
    pub nofit: bool,
    /// r_main.c view globals (R_SetupFrame / R_ExecuteSetViewSize).
    pub viewangleoffset: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: i32,
    pub centeryfrac: i32,
    pub projection: i32,
    pub framecount: i32,
    pub viewx: i32,
    pub viewy: i32,
    pub viewz: i32,
    pub viewangle: i32,
    pub viewcos: i32,
    pub viewsin: i32,
    pub viewplayer: Option<u32>,
    pub detailshift: i32,
    pub clipangle: i32,
    pub setblocks: i32,
    pub setdetail: i32,
    pub scaledviewwidth: i32,
    pub viewangletox: Vec<i32>,
    pub xtoviewangle: Vec<i32>,
    /// `itemrespawnque[ITEMQUESIZE]` / `itemrespawntime[ITEMQUESIZE]` /
    /// `iquehead` / `iquetail` (p_mobj.c): the dropped-item respawn queue.
    pub itemrespawnque: Vec<[i32; 5]>,
    pub itemrespawntime: Vec<i32>,
    pub iquehead: i32,
    pub iquetail: i32,
    /// `respawnmonsters` (g_game.c; nightmare respawns).
    pub respawnmonsters: bool,
    /// `usedown` (p_user.c static): the use-button edge detector.
    pub usedown: bool,
}

impl Engine {
    /// Build the engine with every global at its C initial value.
    pub fn new(args: Vec<String>) -> Self {
        Self {
            args,
            wads: Wads::new(),
            video: Video::new(),
            random: Random::new(),
            plat: None,
            basetime: 0,
            timer_started: false,
            new_sync: false,
            ticdup: 1,
            lasttime: 0,
            skiptics: 0,
            oldentertics: 0,
            singletics: false,
            drone: false,
            local_playeringame: [false; NET_MAXPLAYERS],
            player_class: 0,
            netcmds: [TicCmd::default(); MAXPLAYERS],
            gamestate: GS_LEVEL,
            gameaction: GA_NOTHING,
            gameskill: 0,
            gameepisode: 0,
            gamemap: 0,
            paused: false,
            sendpause: false,
            sendsave: false,
            usergame: false,
            timingdemo: false,
            nodrawers: false,
            viewactive: false,
            deathmatch: 0,
            netgame: false,
            playeringame: [false; MAXPLAYERS],
            players: vec![Player::default(); MAXPLAYERS],
            turbodetected: [false; MAXPLAYERS],
            consoleplayer: 0,
            displayplayer: 0,
            localplayer: 0,
            levelstarttic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            demoname: String::new(),
            demorecording: false,
            longtics: false,
            lowres_turn: false,
            demoplayback: false,
            netdemo: false,
            singledemo: false,
            precache: false,
            testcontrols: false,
            testcontrols_mousespeed: 0,
            gametic: 0,
            maketic: 0,
            ticdata: vec![TicCmdSet::default(); BACKUPTICS],
            consistancy: vec![vec![0u8; BACKUPTICS]; MAXPLAYERS],
            oldgamestate: GS_LEVEL,
            gamekeydown: vec![false; NUMKEYS],
            turnheld: 0,
            mousex: 0,
            mousey: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: false,
            dclicks2: 0,
            joyxmove: 0,
            joyymove: 0,
            joystrafemove: 0,
            joybuttons: vec![false; MAX_JOY_BUTTONS],
            savegameslot: 0,
            savedescription: [0u8; 32],
            next_weapon: 0,
            timelimit: 0,
            shiftdown: 0,
            events: Vec::new(),
            menuactive: false,
            item_on: 0,
            last_on: 0,
            which_skull: 0,
            skull_anim_counter: 0,
            screen_size: 0,
            message_to_print: 0,
            message_string: None,
            quick_save_slot: 0,
            inhelpscreens: false,
            message_last_menu_active: false,
            screenblocks: 10,
            current_menu: 0,
            menus: Vec::new(),
            message_routine: None,
            message_needs_input: false,
            save_string_enter: 0,
            save_slot: 0,
            save_char_index: 0,
            save_old_string: [0u8; crate::menu::SAVESTRINGSIZE],
            savegamestrings: vec![[0u8; crate::menu::SAVESTRINGSIZE]; 10],
            epi: 0,
            usegamma: 0,
            mouse_sensitivity: 5,
            detail_level: 0,
            devparm: false,
            vanilla_keyboard_mapping: true,
            endstring: Vec::new(),
            tempstring: Vec::new(),
            d_skill: 0,
            d_episode: 0,
            d_map: 0,
            savename: Vec::new(),
            savegamedir: Vec::new(),
            joy_wait: 0,
            mouse_wait: 0,
            menu_mousey: 0,
            lasty: 0,
            menu_mousex: 0,
            lastx: 0,
            sfx_volume: 8,
            music_volume: 8,
            snd_sfx_volume: 0,
            snd_musicdevice: SNDDEVICE_SB,
            snd_sfxdevice: SNDDEVICE_SB,
            sound_module: false,
            music_module: false,
            mus_playing: None,
            mus_paused: false,
            channels: Vec::new(),
            s_sfx: vec![crate::sound::SfxRuntime::default(); NUMSFX as usize],
            sfx_prefix: false,
            s_music: vec![MusicInfo::default(); NUMMUSIC as usize],
            gamemode: MODE_INDETERMINED,
            gamemission: MISSION_NONE,
            gameversion: 0,
            gamedescription: String::new(),
            pagetic: 0,
            pagename: TITLEPIC,
            demosequence: 0,
            advancedemo: false,
            wipegamestate: GS_DEMOSCREEN,
            bfgedition: false,
            automapactive: false,
            storedemo: false,
            startloadgame: 0,
            autostart: false,
            startskill: 0,
            startepisode: 0,
            startmap: 0,
            setsizeneeded: false,
            borderdrawcount: 0,
            display_oldgamestate: -1,
            screensaver_mode: false,
            net_client_connected: false,
            hu: Hu::new(),
            viewwindowx: 0,
            viewwindowy: 0,
            viewwidth: 0,
            viewheight: 0,
            show_messages: true, // m_menu.c: showMessages = 1
            thinkers: Vec::new(),
            sectors: Vec::new(),
            numsectors: 0,
            leveltime: 0,
            level: None,
            blocklinks: Vec::new(),
            sector_thinglist: Vec::new(),
            validcount: 1,
            onground: false,
            intercepts: Vec::new(),
            intercept_p: 0,
            trace: DivLine::default(),
            earlyout: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            tmbbox: [0; 4],
            tmthing: None,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            floatok: false,
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            spechit: Vec::new(),
            numspechit: 0,
            leadx: 0,
            leady: 0,
            trailx: 0,
            traily: 0,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: None,
            secondslideline: None,
            slidemo: None,
            tmxmove: 0,
            tmymove: 0,
            linetarget: None,
            shootthing: None,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            usething: None,
            bombspot: None,
            bombsource: None,
            bombdamage: 0,
            crushchange: false,
            nofit: false,
            viewangleoffset: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            framecount: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewcos: 0,
            viewsin: 0,
            viewplayer: None,
            detailshift: 0,
            clipangle: 0,
            setblocks: 0,
            setdetail: 0,
            scaledviewwidth: 0,
            viewangletox: Vec::new(),
            xtoviewangle: Vec::new(),
            itemrespawnque: Vec::new(),
            itemrespawntime: Vec::new(),
            iquehead: 0,
            iquetail: 0,
            respawnmonsters: false,
            usedown: false,
        }
    }

    // ---- D_DoomMain (d_main.c:1163), title path ----

    /// `P_SetupLevel`'s map-load + thing-spawn core (p_setup.c / p_mobj.c):
    /// load `episode`/`map`, size the blockmap / sector-thinglist arrays, then
    /// spawn every map thing. Returns the loaded [`Level`].
    pub fn load_level(&mut self, episode: i32, map: i32, commercial: bool) {
        let lvl = crate::p_setup::Level::load(&mut self.wads, episode, map, commercial);
        // blocklinks: one i32 per blockmap cell, -1 = NULL.
        let cells = (lvl.blockmap.width * lvl.blockmap.height) as usize;
        self.blocklinks = vec![-1i32; cells];
        // sector_thinglist: one i32 per sector, -1 = NULL.
        self.sector_thinglist = vec![-1i32; lvl.sectors.len()];
        self.gamemap = map;
        self.level = Some(lvl);
        // Spawn everything. p_spawn_map_thing derives the level from
        // self.level, so keep it installed and iterate over a copy.
        let things = self.level.as_ref().unwrap().things.clone();
        for mt in &things {
            self.p_spawn_map_thing(mt);
        }
    }

    /// Install the platform. Must happen before [`Engine::doom_main`];
    /// every platform call in the engine goes through [`crate::plat!`].
    pub fn attach_platform(&mut self, plat: Box<dyn Platform>) {
        self.plat = Some(plat);
    }

    /// The boot sequence, in the C's order. Every step that is silent at the
    /// title screen is a documented stub in `stubs.rs`.
    pub fn doom_main(&mut self) {
        // Z_Init: the zone allocator. The port owns its state directly;
        // there is nothing to initialise.
        self.m_check_parms();
        self.m_set_config_dir();
        self.v_init();
        self.m_set_config_filenames();
        self.d_bind_variables();
        self.m_load_defaults();
        // I_AtExit(M_SaveDefaults): registered, but the harness _exit()s
        // before atexit and the port's M_SaveDefaults is a no-op anyway.

        // Find and add the IWAD.
        let iwad = self.d_find_iwad();
        // D_AddFile is the printf wrapper around W_AddFile.
        self.d_add_file(&iwad);
        self.w_check_correct_iwad();
        self.d_identify_version();
        self.init_game_version();
        self.w_parse_command_line();
        self.wads.generate_hash_table();
        self.d_set_game_description();
        self.m_get_save_game_dir();

        self.i_check_is_screensaver();
        self.i_init_timer();
        self.i_init_joystick();
        self.i_init_sound();
        self.i_init_music();
        self.d_connect_net_game();

        // Parameter parsing: -skill/-episode/-map/-timer/... The title
        // cases carry none; the parsed values only feed level play.
        self.parse_params();

        self.m_init();
        self.r_init();
        self.p_init();
        // S_Init(sfxVolume*8, musicVolume*8) — the globals are 8, 8.
        let sfx = self.sfx_volume * 8;
        let music = self.music_volume * 8;
        self.s_init(sfx, music);

        // D_CheckNetGame: register the loop callbacks (direct calls in the
        // port) and D_StartNetGame.
        self.d_start_net_game();
        self.print_game_version();
        self.hu_init();
        self.st_init();

        // storedemo / -playdemo / -warped / startloadgame: none apply.
        self.storedemo = false;
        self.startloadgame = -1;

        self.d_start_title();
        self.d_doom_loop();
    }

    /// D_DoomMain's parameter section (d_main.c:~1500): the level/skill/
    /// demo parms. All absent in the title cases; each one only feeds level
    /// play, so the parser records nothing observable here.
    fn parse_params(&mut self) {
        // -skill / -attack / -proxy ... : level play.
        // -timer : leveltime display.
        // -playdemo/-weludemo/-fastdemo/-emergy: demo play (not title).
        // The title cases pass only -iwad, handled in d_find_iwad.
    }

    /// `D_FindIWAD(IWAD_MASK_DOOM, &gamemission)` (d_iwad.c:702). The title
    /// cases always pass `-iwad <absolute path>`; `D_FindWADByName` returns
    /// an existing path unchanged, else it would search the IWAD dirs (the
    /// port checks the environment's DOOMWADDIR/DOOMWADPATH, then errors —
    /// the C's compiled-in defaults are not reachable from the harness).
    fn d_find_iwad(&mut self) -> String {
        let p = crate::argv::check_parm_with_args(&self.args, "-iwad", 1);
        let result;
        if p > 0 {
            let iwadfile = self.args[p + 1].clone();
            result = self.d_find_wad_by_name(&iwadfile).unwrap_or_else(|| {
                i_error(&format!("IWAD file '{iwadfile}' not found!"))
            });
        } else {
            // No -iwad: search the dirs for any masked IWAD. The harness
            // always passes -iwad, so this path is unreachable in tests.
            let dirs = self.build_iwad_dir_list();
            let mut found: Option<String> = None;
            for dir in dirs {
                if let Some(name) = self.search_directory_for_iwad(&dir) {
                    found = Some(name);
                    break;
                }
            }
            result = found.unwrap_or_else(|| i_error("-iwad not specified and no IWAD found"));
        }
        self.gamemission = self.identify_iwad_by_name(&result, IWAD_MASK_DOOM);
        result
    }

    /// `D_FindWADByName` (d_iwad.c:628): absolute existing path → itself;
    /// else search the IWAD dir list (with the DirIsFile special case).
    fn d_find_wad_by_name(&self, name: &str) -> Option<String> {
        if crate::argv::file_exists(name) {
            return Some(name.to_string());
        }
        for dir in self.build_iwad_dir_list() {
            // DirIsFile: the "directory" may itself be the IWAD file.
            if std::path::Path::new(&dir).is_file() && crate::argv::file_exists(&dir) {
                return Some(dir);
            }
            let path = format!("{dir}/{}", name);
            if crate::argv::file_exists(&path) {
                return Some(path);
            }
        }
        None
    }

    /// `BuildIWADDirList` (d_iwad.c): DOOMWADDIR, DOOMWADPATH, then the
    /// compiled-in defaults (which the harness environment does not have).
    fn build_iwad_dir_list(&self) -> Vec<String> {
        let mut dirs = Vec::new();
        if let Ok(d) = std::env::var("DOOMWADDIR") {
            dirs.push(d);
        }
        if let Ok(p) = std::env::var("DOOMWADPATH") {
            for d in p.split(':') {
                if !d.is_empty() {
                    dirs.push(d.to_string());
                }
            }
        }
        dirs
    }

    /// `SearchDirectoryForIWAD` (d_iwad.c): a masked IWAD in the directory.
    fn search_directory_for_iwad(&self, dir: &str) -> Option<String> {
        let entries = std::fs::read_dir(dir).ok()?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let mission = self.identify_iwad_by_name(&name, IWAD_MASK_DOOM);
            if mission != MISSION_NONE {
                return Some(entry.path().to_string_lossy().into_owned());
            }
        }
        None
    }

    /// `IdentifyIWADByName` (d_iwad.c): basename, case-insensitive exact
    /// match against the iwads table, masked to the supported missions.
    fn identify_iwad_by_name(&self, name: &str, mask: i32) -> i32 {
        let base = match name.rfind('/') {
            Some(i) => &name[i + 1..],
            None => name,
        };
        for entry in IWADS {
            if (1 << entry.1) & mask == 0 {
                continue;
            }
            if base.eq_ignore_ascii_case(entry.0) {
                return entry.1;
            }
        }
        MISSION_NONE
    }

    /// `D_IdentifyVersion` (d_main.c:722): the mission fallback scan, then
    /// the doom-1 lump checks (E4M1 → retail, E3M1 → registered, else
    /// shareware); every non-doom-1 mission is commercial (with the -pack
    /// override, absent here).
    fn d_identify_version(&mut self) {
        if self.gamemission == MISSION_NONE {
            // Identify by contents: MAP01 → doom2, E1M1 → doom. The C's
            // strncasecmp over the 8-byte name is an exact case-insensitive
            // name match, which check_num_for_name already is.
            if self.wads.check_num_for_name(b"MAP01") >= 0 {
                self.gamemission = MISSION_DOOM2;
            } else if self.wads.check_num_for_name(b"E1M1") >= 0 {
                self.gamemission = MISSION_DOOM;
            }
            if self.gamemission == MISSION_NONE {
                i_error("Unknown or invalid IWAD file.");
            }
        }

        if self.logical_gamemission() == MISSION_DOOM {
            // W_CheckNumForName > 0 — note the C's strict >.
            if self.wads.check_num_for_name(b"E4M1") > 0 {
                self.gamemode = MODE_RETAIL;
            } else if self.wads.check_num_for_name(b"E3M1") > 0 {
                self.gamemode = MODE_REGISTERED;
            } else {
                self.gamemode = MODE_SHAREWARE;
            }
        } else {
            // Doom 2 of some kind.
            self.gamemode = MODE_COMMERCIAL;
            let p = crate::argv::check_parm_with_args(&self.args, "-pack", 1);
            if p > 0 {
                self.set_mission_for_pack_name(&self.args[p + 1].clone());
            }
        }
    }

    /// doomstat.h:69's `logical_gamemission` macro.
    pub fn logical_gamemission(&self) -> i32 {
        if self.gamemission == MISSION_PACK_CHEX {
            MISSION_DOOM
        } else if self.gamemission == MISSION_PACK_HACX {
            MISSION_DOOM2
        } else {
            self.gamemission
        }
    }

    /// `SetMissionForPackName` (d_iwad.c), the -pack override.
    fn set_mission_for_pack_name(&mut self, name: &str) {
        if name.eq_ignore_ascii_case("doom2") {
            self.gamemission = MISSION_DOOM2;
        } else if name.eq_ignore_ascii_case("tnt") {
            self.gamemission = MISSION_PACK_TNT;
        } else if name.eq_ignore_ascii_case("plutonia") {
            self.gamemission = MISSION_PACK_PLUT;
        }
    }

    /// `InitGameVersion` (d_main.c:948): the -gameversion parm (absent),
    /// then the automatic determination and the two executable-cap fixes.
    fn init_game_version(&mut self) {
        let p = crate::argv::check_parm_with_args(&self.args, "-gameversion", 1);
        if p > 0 {
            // The gameversions table maps cmdline names; unknown → I_Error.
            let v = self.args[p + 1].as_str();
            self.gameversion = match v {
                "1.9" => EXE_DOOM_1_9,
                "ultimate" => EXE_ULTIMATE,
                "final" => EXE_FINAL,
                "final2" => EXE_FINAL2,
                "hacx" => EXE_HACX,
                "chex" => EXE_CHEX,
                _ => i_error(&format!("Unknown game version '{v}'")),
            };
        } else {
            if self.gamemission == MISSION_PACK_CHEX {
                self.gameversion = EXE_CHEX;
            } else if self.gamemission == MISSION_PACK_HACX {
                self.gameversion = EXE_HACX;
            } else if self.gamemode == MODE_SHAREWARE || self.gamemode == MODE_REGISTERED {
                self.gameversion = EXE_DOOM_1_9;
            } else if self.gamemode == MODE_RETAIL {
                self.gameversion = EXE_ULTIMATE;
            } else if self.gamemode == MODE_COMMERCIAL {
                if self.gamemission == MISSION_DOOM2 {
                    self.gameversion = EXE_DOOM_1_9;
                } else {
                    // Final Doom: tnt or plutonia.
                    self.gameversion = EXE_FINAL;
                }
            }
        }

        // The original exe does not support retail.
        if self.gameversion < EXE_ULTIMATE && self.gamemode == MODE_RETAIL {
            self.gamemode = MODE_REGISTERED;
        }
        // EXEs prior to Final Doom do not support Final Doom.
        if self.gameversion < EXE_FINAL
            && self.gamemode == MODE_COMMERCIAL
            && (self.gamemission == MISSION_PACK_TNT || self.gamemission == MISSION_PACK_PLUT)
        {
            self.gamemission = MISSION_DOOM2;
        }
    }

    /// `D_SetGameDescription` (d_main.c:806): the FREEDOOM/FREEDM lump
    /// checks decide the description; `GetGameName` applies DEH substitutions
    /// (the identity with FEATURE_DEHACKED undefined).
    fn d_set_game_description(&mut self) {
        let is_freedoom = self.wads.check_num_for_name(b"FREEDOOM") >= 0;
        let is_freedm = self.wads.check_num_for_name(b"FREEDM") >= 0;

        let mut desc = "Unknown".to_string();

        if self.logical_gamemission() == MISSION_DOOM {
            if is_freedoom {
                desc = self.get_game_name("Freedoom: Phase 1");
            } else if self.gamemode == MODE_RETAIL {
                desc = self.get_game_name("The Ultimate DOOM");
            } else if self.gamemode == MODE_REGISTERED {
                desc = self.get_game_name("DOOM Registered");
            } else if self.gamemode == MODE_SHAREWARE {
                desc = self.get_game_name("DOOM Shareware");
            }
        } else {
            if is_freedoom {
                if is_freedm {
                    desc = self.get_game_name("FreeDM");
                } else {
                    desc = self.get_game_name("Freedoom: Phase 2");
                }
            } else if self.logical_gamemission() == MISSION_DOOM2 {
                desc = self.get_game_name("DOOM 2: Hell on Earth");
            } else if self.logical_gamemission() == MISSION_PACK_PLUT {
                desc = self.get_game_name("DOOM 2: Plutonia Experiment");
            } else if self.logical_gamemission() == MISSION_PACK_TNT {
                desc = self.get_game_name("DOOM 2: TNT - Evilution");
            }
        }
        self.gamedescription = desc;
    }

    /// `GetGameName` (d_main.c:~790): DEH_String substitution — the identity
    /// without a dehacked file.
    fn get_game_name(&self, name: &str) -> String {
        name.to_string()
    }

    /// `W_ParseCommandLine` (w_main.c): the -file/-deh/-devparm scanning.
    /// The title cases carry none, so it returns false (no homebrew added);
    /// a -file/-deh would need the patch loader — marked for its own task.
    fn w_parse_command_line(&mut self) -> bool {
        if crate::argv::parm_exists(&self.args, "-file")
            || crate::argv::parm_exists(&self.args, "-deh")
        {
            self.i_error("W_ParseCommandLine: -file/-deh unimplemented (patch task)");
        }
        false
    }

    // ---- D_StartTitle / D_DoomLoop / doomgeneric_Tick ----

    /// `D_StartTitle` (d_main.c:~640).
    pub fn d_start_title(&mut self) {
        self.gameaction = GA_NOTHING;
        self.demosequence = -1;
        self.d_advance_demo();
    }

    /// `D_AdvanceDemo` (d_main.c): flag the next RunTic.
    fn d_advance_demo(&mut self) {
        self.advancedemo = true;
    }

    /// `D_DoomLoop` (d_main.c:424): one TryRunTics (which sleeps the clock
    /// forward ~29 ms without a tic), the window title, the graphics init,
    /// the view setup, the loop start — then frame 0's single Tick. The
    /// harness drives every later frame.
    fn d_doom_loop(&mut self) {
        self.try_run_tics();

        // I_SetWindowTitle(gamedescription) — the T line.
        let title = self.gamedescription.clone();
        self.i_set_window_title(&title);

        self.i_graphic_check_command_line();
        self.i_set_grab_mouse_callback();
        self.i_init_graphics();
        self.i_enable_loading_disk();
        self.v_restore_buffer();
        self.r_execute_set_view_size();
        self.d_start_game_loop();

        // The main game loop: the harness calls doomgeneric_Tick per frame.
        self.doomgeneric_tick();
    }

    /// `doomgeneric_Tick` (doomgeneric.c): start the frame, run the tics,
    /// update the sounds, and draw when the screen is visible.
    pub fn doomgeneric_tick(&mut self) {
        self.i_start_frame();
        self.try_run_tics();
        // S_UpdateSounds(players[consoleplayer].mo) — the listener mobj is
        // NULL at the title screen; the call is silent.
        self.s_update_sounds();
        if self.video.screenvisible {
            self.d_display();
        }
    }

    /// `D_Display` (d_main.c:169), title path: no wipe (gamestate equals
    /// wipegamestate), the page drawer paints TITLEPIC, the palette is set
    /// once (gamestate != oldgamestate), the menu drawer is a no-op, then
    /// NetUpdate and the finished frame (**the V line**).
    fn d_display(&mut self) {
        if self.setsizeneeded {
            self.r_execute_set_view_size();
            self.display_oldgamestate = -1;
            self.borderdrawcount = 3;
        }

        // The wipe check: gamestate == wipegamestate at the title screen
        // (both GS_DEMOSCREEN from D_DoAdvanceDemo / f_wipe's init), so no
        // wipe ever starts and the drawer runs directly.
        let wipe = self.gamestate != self.wipegamestate;
        if wipe {
            // WI_StartWipe + the wipe gamestate tracking: level transitions
            // only. A wipe at the title screen would mean the engine left
            // the title path.
            self.i_error("D_Display: wipe unimplemented (level transitions)");
        }

        // `HU_Erase` (d_main.c:208): the HUD is only erased during a level,
        // and only once a tic has been drawn. The title screen
        // (GS_DEMOSCREEN) never passes the gate.
        if self.gamestate == GS_LEVEL && self.gametic != 0 {
            self.hu_erase();
        }

        match self.gamestate {
            GS_DEMOSCREEN => self.d_page_drawer(),
            GS_LEVEL => self.i_error("D_Display: GS_LEVEL render unimplemented (level play)"),
            _ => {}
        }

        // I_UpdateNoBlit: empty in the C.

        // `HU_Drawer` (d_main.c:247): the same gate as HU_Erase — a level,
        // and a tic drawn. In the C it follows R_RenderPlayerView, which is
        // the port's GS_LEVEL branch of the match above.
        if self.gamestate == GS_LEVEL && self.gametic != 0 {
            self.hu_drawer();
        }

        // Set the palette when the gamestate changes and we are not in a
        // level (the level path uses its own colormaps).
        if self.gamestate != self.display_oldgamestate && self.gamestate != GS_LEVEL {
            let lump = self.wads.cache_lump_name(PLAYPAL.as_bytes(), crate::w_wad::PU_CACHE);
            let len = self.wads.lump_length(lump);
            let palette = self.wads.lump_data(lump)[..len.max(0) as usize].to_vec();
            self.video.set_palette(&palette);
        }
        self.display_oldgamestate = self.wipegamestate;
        self.wipegamestate = self.gamestate;

        // M_Drawer: inhelpscreens=false, no message, menu inactive.
        self.m_drawer();

        // NetUpdate: may build tics (the harness clock only moves in sleeps,
        // so this is usually a no-op inside D_Display).
        self.net_update();

        if !wipe {
            // I_FinishUpdate: scale 2x into the framebuffer and hand it to
            // DG_DrawFrame — the V line.
            self.video.finish_update(crate::plat!(self));
        }
    }

    /// `D_PageDrawer` (d_main.c): paint the current page.
    fn d_page_drawer(&mut self) {
        let lump = self.wads.cache_lump_name(self.pagename.as_bytes(), crate::w_wad::PU_CACHE);
        let data = self.wads.lump_data(lump);
        self.video.draw_patch(0, 0, data);
    }

    /// `D_PageTicker` (d_main.c): count the page down; expiry advances.
    pub fn d_page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.d_advance_demo();
        }
    }

    /// `D_DoAdvanceDemo` (d_main.c:505): the demo-sequence cycle. Case 0 is
    /// the title screen: the page timer (385 tics commercial, 170 otherwise),
    /// GS_DEMOSCREEN, TITLEPIC, and the intro music (the SB swap makes it
    /// d_introa) or dm2ttl. Cases 1–6 are demo playback / credit pages —
    /// unreachable within the title category's frame bound, and marked.
    pub fn d_do_advance_demo(&mut self) {
        self.players[self.consoleplayer as usize].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GA_NOTHING;

        if self.gameversion == EXE_ULTIMATE || self.gameversion == EXE_FINAL {
            self.demosequence = (self.demosequence + 1) % 7;
        } else {
            self.demosequence = (self.demosequence + 1) % 6;
        }

        match self.demosequence {
            0 => {
                if self.gamemode == MODE_COMMERCIAL {
                    self.pagetic = TICRATE * 11;
                } else {
                    self.pagetic = 170;
                }
                self.gamestate = GS_DEMOSCREEN;
                self.pagename = TITLEPIC;
                if self.gamemode == MODE_COMMERCIAL {
                    self.s_start_music(crate::sound::MUS_DM2TTL);
                } else {
                    self.s_start_music(crate::sound::MUS_INTRO);
                }
            }
            1 => self.g_deferred_play_demo("demo1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GS_DEMOSCREEN;
                self.pagename = "CREDIT";
            }
            3 => self.g_deferred_play_demo("demo2"),
            4 => {
                self.gamestate = GS_DEMOSCREEN;
                if self.gamemode == MODE_COMMERCIAL {
                    self.pagetic = TICRATE * 11;
                    self.pagename = TITLEPIC;
                    self.s_start_music(crate::sound::MUS_DM2TTL);
                } else {
                    self.pagetic = 200;
                    if self.gamemode == MODE_RETAIL {
                        self.pagename = "CREDIT";
                    } else {
                        self.pagename = "HELP2";
                    }
                }
            }
            5 => self.g_deferred_play_demo("demo3"),
            6 => self.g_deferred_play_demo("demo4"),
            _ => {}
        }

        // The BFG Edition workaround: no TITLEPIC → INTERPIC.
        if self.bfgedition
            && self.pagename.eq_ignore_ascii_case("TITLEPIC")
            && self.wads.check_num_for_name(b"titlepic") < 0
        {
            self.pagename = "INTERPIC";
        }
    }

    /// `G_DeferedPlayDemo` (g_game.c): queue a demo for playback. The demo
    /// player is the demo task's engine; reaching it from a title case would
    /// mean the page timer expired inside the frame bound.
    fn g_deferred_play_demo(&mut self, _demo: &str) {
        self.i_error("G_DeferedPlayDemo unimplemented (demo task)");
    }
}

/// d_iwad.c:36's `iwads[]` table: (filename, mission). The mode/description
/// columns are not needed — `D_IdentifyVersion` recomputes the mode from
/// lumps, and `D_SetGameDescription` builds its own strings.
const IWADS: [(&str, i32); 14] = [
    ("doom2.wad", MISSION_DOOM2),
    ("plutonia.wad", MISSION_PACK_PLUT),
    ("tnt.wad", MISSION_PACK_TNT),
    ("doom.wad", MISSION_DOOM),
    ("doom1.wad", MISSION_DOOM),
    ("chex.wad", MISSION_PACK_CHEX),
    ("hacx.wad", MISSION_PACK_HACX),
    ("freedm.wad", MISSION_DOOM2),
    ("freedoom2.wad", MISSION_DOOM2),
    ("freedoom1.wad", MISSION_DOOM),
    ("heretic.wad", MISSION_HERETIC),
    ("heretic1.wad", MISSION_HERETIC),
    ("hexen.wad", MISSION_HEXEN),
    ("strife1.wad", MISSION_STRIFE),
];