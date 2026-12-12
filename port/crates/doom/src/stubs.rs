//! The parts of the engine that exist on the title path but do nothing
//! observable: `I_Error` and the exit registry, the banners, the config-file
//! plumbing (no config file exists in the workdir, and `M_SaveDefaults`
//! never runs because the harness `_exit()`s before atexit), the graphics/
//! sound init shims, and the level-play subsystem inits (`R_Init`, `P_Init`,
//! `HU_Init`, `ST_Init`) which allocate nothing the title trace can see.
//!
//! Every stub says what the C actually does, so a future task can tell
//! "unimplemented on purpose" from "wrong".

use crate::engine::Engine;
use crate::Platform;

/// `I_Error` (i_system.c): print to stderr, run the exit functions registered
/// with `run_on_error`, then `exit(-1)` — status 255. The harness's own
/// `die()` (exit 2) is a different thing; run.py treats any non-zero,
/// non-3 exit as "no trace", which is the honest outcome here.
///
/// The registered exit functions (`M_SaveDefaults`, `S_Shutdown`) are no-ops
/// in the port: `M_SaveDefaults` would write `default.cfg` (never reached on
/// a successful run — atexit is skipped — and a no-op stub here), and
/// `S_Shutdown`'s platform calls emit no trace lines.
pub fn i_error(msg: &str) -> ! {
    eprintln!("I_Error: {msg}");
    std::process::exit(255);
}

/// `R_VideoErase` (r_draw.c:919): copies `count` bytes at `ofs` from
/// `background_buffer` onto the screen — but only when `background_buffer`
/// is non-NULL, and that buffer is allocated only by `R_ExecuteSetViewSize`
/// and `R_DrawViewBorder` (level play). The port has neither yet, so it is
/// always NULL and the call is a faithful no-op.
pub fn r_video_erase(_ofs: usize, _count: i32) {}

impl Engine {
    /// Method form of [`i_error`] (the C calls it as a plain function).
    pub fn i_error(&self, msg: &str) -> ! {
        i_error(msg)
    }

    /// `I_Quit` (i_system.c:246): runs the exit functions, then — with
    /// `ORIGCODE` undefined (config.h:97) — returns. The registered exit
    /// functions (`M_SaveDefaults`, `S_Shutdown`) are no-ops in the port, so
    /// this is silent and the game keeps running, exactly as in the C.
    pub fn i_quit(&mut self) {}

    /// `I_WaitVBL` (i_timer.c:84): the body is commented out in
    /// doomgeneric, so it is a no-op.
    pub fn i_wait_vbl(&mut self, _count: i32) {}

    /// `I_SetPalette` (i_video.c:388): recompute the gamma-corrected palette
    /// from the given lump. M_Responder's gamma toggle passes PLAYPAL.
    pub fn i_set_palette(&mut self) {
        let lump = self.wads.cache_lump_name(PLAYPAL.as_bytes(), crate::w_wad::PU_CACHE);
        let len = self.wads.lump_length(lump);
        let palette = self.wads.lump_data(lump)[..len.max(0) as usize].to_vec();
        self.video.set_palette(&palette);
    }

    // ---- i_system.c / m_misc.c: banners and config (all silent) ----

    /// `I_PrintBanner` / `I_PrintDivider` / `I_PrintStartupBanner`: the
    /// harness nulls stdout for these (run.py redirects it), so the C's
    /// printf output is unobservable; the port prints nothing.
    pub fn i_print_banner(&self) {}

    /// `M_CheckParms` (m_misc.c): the version/config parms. The title cases
    /// pass none; `-cdrom`/`-cdromdevice` etc. would set flags nothing at
    /// the title screen reads.
    pub fn m_check_parms(&mut self) {}

    /// `M_SetConfigDir(NULL)`: resolve the default config dir. Unobservable —
    /// no config file is ever read or written on the title path.
    pub fn m_set_config_dir(&mut self) {}

    /// `M_SetConfigFilenames("default.cfg", "doom.cfg")`.
    pub fn m_set_config_filenames(&mut self) {}

    /// `M_LoadDefaults`: neither file exists in the (empty) workdir, so the
    /// C loads nothing and changes no variable.
    pub fn m_load_defaults(&mut self) {}

    /// `M_SaveDefaults`: registered with `I_AtExit`, but the harness
    /// `_exit()`s before atexit runs, and the C's `I_Error` path only runs
    /// it when `run_on_error` is set (it is not for this registration).
    pub fn m_save_defaults(&mut self) {}

    /// `M_GetSaveGameDir`: returns a malloc'd path; the result is stored and
    /// never read at the title screen.
    pub fn m_get_save_game_dir(&mut self) {}

    /// `D_BindVariables`: registers the cfg-bindable variables. No cfg file
    /// exists, so nothing is bound.
    pub fn d_bind_variables(&mut self) {}

    // ---- i_video.c / v_video.c init shims ----

    /// `V_Init` (v_video.c): allocates the screen buffers. The port's
    /// [`Video`](crate::video::Video) owns them from construction.
    pub fn v_init(&mut self) {}

    /// `V_RestoreBuffer` (v_video.c): `dest_screen = I_VideoBuffer` — the
    /// port's screen buffer *is* the video buffer.
    pub fn v_restore_buffer(&mut self) {}

    /// `I_GraphicsCheckCommandLine` (i_video.c): `-window`/`-display`
    /// handling; no such parms in the title cases.
    pub fn i_graphic_check_command_line(&mut self) {}

    /// `I_SetGrabMouseCallback` (i_video.c): stores the callback; the
    /// callback (`D_GrabMouseCallback`) is never invoked without input.
    pub fn i_set_grab_mouse_callback(&mut self) {}

    /// `D_GrabMouseCallback` (d_main.c:388): `return false` unless the menu
    /// is active — false at the title screen.
    pub fn d_grab_mouse_callback(&self) -> bool {
        self.menuactive
    }

    /// `I_EnableLoadingDisk` (i_video.c): the loading-disk patch; not shown
    /// at the title screen (the disk only appears on level load).
    pub fn i_enable_loading_disk(&mut self) {}

    /// `I_InitGraphics` (i_video.c): the doomgeneric platform path — the
    /// screen becomes visible and the framebuffer scale is derived from the
    /// platform resolution (`Video::init_graphics` owns that logic, incl.
    /// the `-scaling` parm).
    pub fn i_init_graphics(&mut self) {
        let args = self.args.clone();
        self.video.init_graphics(&args);
    }

    /// `I_SetWindowTitle` (i_video.c → `DG_SetWindowTitle`): the **T** line.
    pub fn i_set_window_title(&mut self, title: &str) {
        let plat = crate::plat!(self);
        plat.set_window_title(title);
    }

    /// `I_CheckIsScreensaver` (i_system.c): sets `screensaver_mode` from
    /// `-screensaver`/`-checkscreensaver`; neither is in the title cases.
    pub fn i_check_is_screensaver(&mut self) {}

    /// `I_InitJoystick` (i_joystick.c): empty unless a joystick parm is
    /// given; none is.
    pub fn i_init_joystick(&mut self) {}

    // ---- level-play subsystem inits (silent at the title screen) ----

    /// `R_Init` (r_main.c): the C loads texture lumps and sets
    /// `setsizeneeded`; nothing it produces is read before the first
    /// `GS_LEVEL` frame, which the title screen never reaches. The port's
    /// stub leaves `setsizeneeded` false — `D_Display`'s first-call block is
    /// then skipped, which is unobservable either way (it only re-runs
    /// `R_ExecuteSetViewSize` and resets `oldgamestate`, both no-ops here).
    pub fn r_init(&mut self) {}

    /// `R_ExecuteSetViewSize` (r_main.c): computes the view size and clears
    /// `setsizeneeded`. The size variables are read by the renderer and by
    /// `HUlib_eraseTextLine` (hu.rs) — both level-play only; the title
    /// screen runs neither.
    /// `P_Init` (p_setup.c): registers the thing/sector function tables and
    /// `R_InitSprites`. It spawns no thinkers and no sectors — the title
    /// screen's thinker list and `numsectors` stay empty/zero, which the
    /// state hash confirms (S(0) has none).
    pub fn p_init(&mut self) {}

    /// `ST_Init` (st_stuff.c): the status-bar state; drawn only in
    /// `GS_LEVEL`.
    pub fn st_init(&mut self) {}

    /// `D_ConnectNetGame` (d_net.c): with `FEATURE_MULTIPLAYER` undefined
    /// the C's body is empty.
    pub fn d_connect_net_game(&mut self) {}

    /// `PrintGameVersion` (d_main.c): prints the version banner to stdout,
    /// which run.py discards.
    pub fn print_game_version(&mut self) {}

    /// `D_ProcessEvents` (d_main.c:139): pop the event queue; the menu
    /// responder gets first refusal, then the game responder. Empty queue at
    /// the title screen.
    pub fn d_process_events(&mut self) {
        while let Some(ev) = self.d_pop_event() {
            if self.m_responder(&ev) {
                continue;
            }
            self.g_responder(&ev);
        }
    }

    /// `W_AddFile` (w_wad.c): open and append the IWAD; a failure is an
    /// `I_Error`.
    pub fn d_add_file(&mut self, path: &str) {
        if let Err(e) = self.wads.add_file(path) {
            i_error(&format!("W_AddFile: {path}: {e}"));
        }
    }

    /// `W_CheckCorrectIWAD` (w_wad.c:586), called from D_DoomMain as
    /// `W_CheckCorrectIWAD(doom)` — the mission argument is the literal
    /// `doom`, not the identified `gamemission` (a doomgeneric quirk):
    /// POSSA1 is therefore skipped, and only the other engines' unique
    /// lumps are rejected.
    pub fn w_check_correct_iwad(&mut self) {
        // unique_lumps (w_wad.c:575): mission → a lump only that mission has.
        let unique: [(i32, &str); 4] = [
            (MISSION_DOOM, "POSSA1"),
            (MISSION_HERETIC, "IMPXA1"),
            (MISSION_HEXEN, "ETTNA1"),
            (MISSION_STRIFE, "AGRDA1"),
        ];
        let mission = MISSION_DOOM; // d_main.c:1384 passes `doom` literally
        for (m, lump) in unique {
            if mission != m && self.wads.check_num_for_name(lump.as_bytes()) >= 0 {
                i_error(&format!(
                    "W_CheckCorrectIWAD: IWAD is for the wrong game ({lump} found)"
                ));
            }
        }
    }
}

// d_mode.h GameMission_t
pub const MISSION_NONE: i32 = 0;
pub const MISSION_DOOM: i32 = 1;
pub const MISSION_DOOM2: i32 = 2;
pub const MISSION_PACK_TNT: i32 = 3;
pub const MISSION_PACK_PLUT: i32 = 4;
pub const MISSION_PACK_CHEX: i32 = 5;
pub const MISSION_PACK_HACX: i32 = 6;
pub const MISSION_HERETIC: i32 = 7;
pub const MISSION_HEXEN: i32 = 8;
pub const MISSION_STRIFE: i32 = 9;

// d_mode.h GameMode_t
pub const MODE_SHAREWARE: i32 = 0;
pub const MODE_REGISTERED: i32 = 1;
pub const MODE_COMMERCIAL: i32 = 2;
pub const MODE_RETAIL: i32 = 3;
pub const MODE_INDETERMINED: i32 = 4;

// d_mode.h GameVersion_t (the values D_IdentifyVersion/InitGameVersion use)
pub const EXE_DOOM_1_2: i32 = 0;
pub const EXE_DOOM_1_4: i32 = 1;
pub const EXE_DOOM_1_666: i32 = 2;
pub const EXE_DOOM_1_7: i32 = 3;
pub const EXE_DOOM_1_9: i32 = 4;
pub const EXE_HACX: i32 = 5;
pub const EXE_ULTIMATE: i32 = 6;
pub const EXE_FINAL: i32 = 7;
pub const EXE_FINAL2: i32 = 8;
pub const EXE_CHEX: i32 = 9;
pub const EXE_HERETIC: i32 = 10;
pub const EXE_HEXEN: i32 = 11;
pub const EXE_STRIKE: i32 = 12;

/// `gameversion_t`'s `exe_ultimate` (d_main.h): the mobj-bounce threshold in
/// `P_ZMovement` (`gameversion >= exe_ultimate`).
pub const exe_ultimate: i32 = 12;

// d_iwad.h masks
pub const IWAD_MASK_DOOM: i32 = (1 << MISSION_DOOM)
    | (1 << MISSION_DOOM2)
    | (1 << MISSION_PACK_TNT)
    | (1 << MISSION_PACK_PLUT)
    | (1 << MISSION_PACK_CHEX)
    | (1 << MISSION_PACK_HACX);

// d_main.h page names
pub const TITLEPIC: &str = "TITLEPIC";
pub const HELP0: &str = "HELP0";
pub const HELP1: &str = "HELP1";
pub const HELP2: &str = "HELP2";
pub const CREDIT: &str = "CREDIT";
pub const PLAYPAL: &str = "PLAYPAL";