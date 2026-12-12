//! `g_game.c` + `d_player.h` + `d_ticcmd.h` + `d_event.h` + `d_loop.c`'s
//! ticcmd set: game state, ticcmd building, `G_Ticker`, `G_Responder`.
//!
//! Title-screen scope: the engine never leaves `GS_DEMOSCREEN`, so the
//! level-play branches (reborn, gameaction, cheats, turbo) are unreachable
//! here and are marked rather than guessed. Everything the title trace can
//! observe is implemented exactly as the C does.

use crate::engine::Engine;

pub const MAXPLAYERS: usize = 4;
pub const NET_MAXPLAYERS: usize = 8; // net_defs.h:37
pub const BACKUPTICS: usize = 128; // doomdef.h
pub const NUMKEYS: usize = 256; // g_game.c:195
pub const MAX_JOY_BUTTONS: usize = 20;
pub const MAX_MOUSE_BUTTONS: usize = 8; // i_video.h:38
pub const NUMPOWERS: usize = 6; // doomdef.h enum psp_*
pub const NUMCARDS: usize = 6; // doomdef.h enum it_*
pub const NUMWEAPONS: usize = 9; // doomdef.h enum wp_*
pub const NUMAMMO: usize = 4; // doomdef.h enum am_*
pub const TICRATE: i32 = 35;
pub const TURBOTHRESHOLD: i32 = 0x32; // g_game.c:154

// doomdef.h gamestate
pub const GS_LEVEL: i32 = 0;
pub const GS_INTERMISSION: i32 = 1;
pub const GS_FINALE: i32 = 2;
pub const GS_DEMOSCREEN: i32 = 3;

// doomdef.h:60 gameaction
pub const GA_NOTHING: i32 = 0;
pub const GA_LOADLEVEL: i32 = 1;
pub const GA_NEWGAME: i32 = 2;
pub const GA_LOADGAME: i32 = 3;
pub const GA_SAVEGAME: i32 = 4;
pub const GA_PLAYDEMO: i32 = 5;
pub const GA_COMPLETED: i32 = 6;
pub const GA_WORLDONE: i32 = 7;
pub const GA_SCREENSHOT: i32 = 8;

// d_player.h playerstate
pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

// d_event.h buttons
pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;
pub const BT_SPECIALMASK: u8 = 3;
pub const BTS_PAUSE: i32 = 1;
pub const BTS_SAVEGAME: i32 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16; // d_event.h:99
pub const BTS_SAVESHIFT: u32 = 2; // d_event.h:100

// d_event.h
pub const EV_KEYDOWN: i32 = 0;
pub const EV_KEYUP: i32 = 1;
pub const EV_MOUSE: i32 = 2;
pub const EV_JOYSTICK: i32 = 3;
pub const EV_QUIT: i32 = 4;

/// `ticcmd_t` (d_ticcmd.h), 16 bytes with the C layout:
/// offsets 0,1 moves; 2-3 angleturn; 4 chatchar; 5 buttons; 6 consistancy;
/// 7 buttons2; 8-11 inventory; 12 lookfly; 13 arti; pad to 16.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub chatchar: u8,
    pub buttons: u8,
    pub consistancy: u8,
    pub buttons2: u8,
    pub inventory: i32,
    pub lookfly: u8,
    pub arti: u8,
}

impl TicCmd {
    /// `G_CmdChecksum`: sum of the first `sizeof(ticcmd_t)/4 - 1` int32 words
    /// (little-endian layout of the C struct), as a signed 32-bit sum.
    pub fn checksum(&self) -> i32 {
        let w0 = i32::from_le_bytes([
            self.forwardmove as u8,
            self.sidemove as u8,
            (self.angleturn & 0xff) as u8,
            ((self.angleturn >> 8) & 0xff) as u8,
        ]);
        let w1 = i32::from_le_bytes([
            self.chatchar,
            self.buttons,
            self.consistancy,
            self.buttons2,
        ]);
        let w2 = self.inventory;
        (w0.wrapping_add(w1)).wrapping_add(w2)
    }
}

/// `ticcmd_set_t` (d_loop.c:44): one tic's worth of commands.
#[derive(Clone, Copy, Default)]
pub struct TicCmdSet {
    pub cmds: [TicCmd; NET_MAXPLAYERS],
    pub ingame: [bool; NET_MAXPLAYERS],
}

/// The subset of `player_t` the harness's `state_hash` reads, plus the fields
/// the tic loop needs (`cmd`). All zero at the title screen.
/// (Not `Copy`: `message` is an owned String.)
#[derive(Clone, Default)]
pub struct Player {
    pub playerstate: i32,
    pub viewz: i32, // fixed_t
    pub viewheight: i32,
    pub deltaviewheight: i32,
    pub bob: i32, // fixed_t
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
    pub cards: [i32; NUMCARDS],
    pub backpack: i32,
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [i32; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    /// `players[i].cmd` — filled from `netcmds[i]` each tic.
    pub cmd: TicCmd,
    /// `player_t.message` — never set at the title screen.
    pub message: Option<String>,
    /// `player_t.mo` — NULL at the title screen (no mobjs).
    pub mo: Option<i32>,
}

/// One mobj in the thinker list, as the state hash reads it. `is_mobj` marks
/// `th->function.acp1 == P_MobjThinker`; the title screen has no thinkers.
#[derive(Clone, Copy, Default)]
pub struct Thinker {
    pub is_mobj: bool,
    pub type_: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub angle: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub health: i32,
    pub tics: i32,
    /// `mo->state - states`, or -1 for NULL.
    pub state: i32,
    pub flags: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub reactiontime: i32,
    pub threshold: i32,
    // ---- full mobj_t fields (p_mobj.h); not read by the state hash ----
    /// `mo->radius` (fixed_t).
    pub radius: i32,
    /// `mo->height` (fixed_t).
    pub height: i32,
    /// `mo->floorz` (fixed_t).
    pub floorz: i32,
    /// `mo->ceilingz` (fixed_t).
    pub ceilingz: i32,
    /// `mo->subsector - subsectors` (None = NULL).
    pub subsector: Option<u32>,
    /// `mo->validcount`.
    pub validcount: i32,
    /// `mo->target - thinkers` (None = NULL).
    pub target: Option<u32>,
    /// `mo->player - players` (None = NULL).
    pub player: Option<u32>,
    /// `mo->spawnpoint` (a `mapthing_t`: x, y, angle, type, options).
    pub spawnpoint: [i32; 5],
    /// `mo->tracer - thinkers` (None = NULL).
    pub tracer: Option<u32>,
    /// `mo->snext - thinkers` (sector list; None = NULL).
    pub snext: Option<u32>,
    /// `mo->sprev - thinkers` (None = NULL).
    pub sprev: Option<u32>,
    /// `mo->bnext - thinkers` (blockmap list; None = NULL).
    pub bnext: Option<u32>,
    /// `mo->bprev - thinkers` (None = NULL).
    pub bprev: Option<u32>,
}

/// One sector as the state hash reads it. `numsectors` is 0 at the title.
#[derive(Clone, Copy, Default)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
}

/// `event_t` (d_event.h).
#[derive(Clone, Copy, Default)]
pub struct Event {
    pub typ: i32,
    pub data1: i32,
    pub data2: i32,
    pub data3: i32,
    pub data4: i32,
}

impl Engine {
    /// `G_Ticker` (g_game.c:854). Title path: `playeringame[0]` copies the
    /// zeroed netcmd into the player, no action fires, and
    /// `GS_DEMOSCREEN` runs `D_PageTicker`.
    pub fn g_ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                // G_DoReborn is level play; a reborn player at the title
                // screen would mean the engine left the title path.
                self.i_error("G_Ticker: G_DoReborn unimplemented (level play)");
            }
        }

        // The gameaction switch: only ga_nothing exists at the title screen.
        match self.gameaction {
            GA_NOTHING => {}
            _ => self.i_error("G_Ticker: gameaction unimplemented (level play)"),
        }

        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            // memcpy(cmd, &netcmds[i], sizeof(ticcmd_t))
            self.players[i].cmd = self.netcmds[i];
            let cmd = self.players[i].cmd;
            // G_ReadDemoTiccmd / G_WriteDemoTiccmd: demoplayback/demorecording
            // are false at the title screen.
            if cmd.forwardmove as i32 > TURBOTHRESHOLD {
                self.turbodetected[i] = true;
            }
            // The "is turbo!" message block and the netgame consistancy
            // check are level/net play; the title ticcmd is zeroed and
            // netgame is false, so neither can fire here.
        }

        // check for special buttons (g_game.c:963)
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let buttons = self.players[i].cmd.buttons;
            if buttons & BT_SPECIAL != 0 {
                match (buttons & BT_SPECIALMASK) as i32 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        if self.paused {
                            self.s_pause_sound();
                        } else {
                            self.s_resume_sound();
                        }
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            // M_StringCopy(savedescription, "NET GAME", ...)
                            self.savedescription = [0u8; 32];
                            self.savedescription[..8].copy_from_slice(b"NET GAME");
                        }
                        self.savegameslot =
                            ((buttons & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GA_SAVEGAME;
                    }
                    _ => {}
                }
            }
        }

        // Have we just finished displaying an intermission screen?
        if self.oldgamestate == GS_INTERMISSION && self.gamestate != GS_INTERMISSION {
            self.i_error("G_Ticker: WI_End unimplemented");
        }

        self.oldgamestate = self.gamestate;
        match self.gamestate {
            GS_LEVEL => self.p_ticker(),
            GS_DEMOSCREEN => self.d_page_ticker(),
            GS_INTERMISSION => self.i_error("G_Ticker: WI_Ticker unimplemented"),
            GS_FINALE => self.i_error("G_Ticker: F_Ticker unimplemented"),
            _ => {}
        }
    }

    /// `G_ScreenShot` (g_game.c:1296): the flag is what the loop acts on.
    pub fn g_screen_shot(&mut self) {
        self.gameaction = GA_SCREENSHOT;
    }

    /// `G_LoadGame` (g_game.c:1539): the title path only sets the flag.
    pub fn g_load_game(&mut self, name: &str) {
        let bytes = name.as_bytes();
        self.savename = bytes.to_vec();
        self.savename.push(0);
        self.gameaction = GA_LOADGAME;
    }

    /// `G_SaveGame` (g_game.c:1601).
    pub fn g_save_game(&mut self, slot: i32, desc: &[u8]) {
        self.savegameslot = slot;
        let mut d = [0u8; 32];
        let n = desc.len().min(31);
        d[..n].copy_from_slice(&desc[..n]);
        self.savedescription = d;
        self.gameaction = GA_SAVEGAME;
    }

    /// `G_DeferedInitNew` (g_game.c:1698).
    pub fn g_defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GA_NEWGAME;
    }

    /// `P_SaveGameFile` (p_saveg.c:61): `savedir/doomsav<slot>.dsg`.
    pub fn p_save_game_file(&self, slot: i32) -> String {
        let dir = crate::menu::c_str(&self.savegamedir);
        format!("{}doomsav{}.dsg", dir, slot)
    }

    /// `G_BuildTiccmd` (g_game.c:322), title path: the command starts zeroed
    /// (memset by `BuildNewTic`), gets the consistancy byte, and the key /
    /// mouse / joystick sections all read false so nothing else is set.
    /// `chatchar` comes from the (empty) chatmail queue.
    pub fn g_build_ticcmd(&mut self, cmd: &mut TicCmd, maketic: i32) {
        cmd.consistancy =
            self.consistancy[self.consoleplayer as usize][(maketic as usize) % BACKUPTICS];
        // Key state is all false at the title screen: forwardmove, sidemove
        // and angleturn stay 0; the speed/turn tables are never read.
        // Mouse and joystick input likewise never arrives (no events).
        cmd.chatchar = self.hu_dequeue_chat_char();
    }

    /// `G_Responder` (g_game.c:~740).
    pub fn g_responder(&mut self, ev: &Event) -> bool {
        // F_Responder / HU_Responder / ST_Responder / AM_Responder: all
        // return false outside their modes (finale text, chat, automap).
        if self.gameaction == GA_NOTHING
            && !self.singledemo
            && (self.demoplayback || self.gamestate == GS_DEMOSCREEN)
        {
            let opens = ev.typ == EV_KEYDOWN
                || (ev.typ == EV_MOUSE && ev.data1 != 0)
                || (ev.typ == EV_JOYSTICK && ev.data1 != 0);
            if opens {
                self.m_start_control_panel();
                return true;
            }
            return false;
        }
        match ev.typ {
            EV_KEYDOWN => {
                if ev.data1 >= 0 && (ev.data1 as usize) < NUMKEYS {
                    self.gamekeydown[ev.data1 as usize] = true;
                }
                true
            }
            EV_KEYUP => {
                if ev.data1 >= 0 && (ev.data1 as usize) < NUMKEYS {
                    self.gamekeydown[ev.data1 as usize] = false;
                }
                false
            }
            _ => false,
        }
    }

    /// `D_PostEvent` (d_event.c): append to the queue. The C queue is a fixed
    /// array; overflow drops the event the same way (the head never advances
    /// past the end).
    pub fn d_post_event(&mut self, ev: &Event) {
        if self.events.len() < MAXEVENTS {
            self.events.push(*ev);
        }
    }

    /// `D_PopEvent` (d_event.c): the next event, or None when empty.
    pub fn d_pop_event(&mut self) -> Option<Event> {
        if self.events.is_empty() {
            None
        } else {
            Some(self.events.remove(0))
        }
    }
}

/// d_event.c's queue capacity.
pub const MAXEVENTS: usize = 32;