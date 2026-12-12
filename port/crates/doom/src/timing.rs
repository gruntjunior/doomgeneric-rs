//! `i_timer.c` + `i_input.c` + `i_video.c`'s tic entry points + `d_loop.c` +
//! `d_net.c`'s `RunTic`: the clock, the key-event path and the whole tic
//! loop (`TryRunTics` → `NetUpdate` → `BuildNewTic` → `RunTic`).
//!
//! Timing model (hand-verified against the reference trace): the harness
//! clock starts at 1 and only `DG_SleepMs` advances it; `I_GetTimeMS` is
//! `clock - basetime` with `basetime` latched on the first call (= 1), so
//! `I_GetTime = (clock-1)*35/1000`. A tic is built when that value advances;
//! the wait loop sleeps 1 ms per iteration and escapes without a tic when
//! `I_GetTime` advances first — hence tics on frames 0, 2, 4, … and
//! `gametic == 1` after frame 0.

use crate::engine::Engine;
use crate::game::*;
use crate::Platform;

/// doomkeys.h:57 — the right shift key (i_input.c's shift tracking).
pub const KEY_RSHIFT: u8 = 0x80 + 0x36;

/// i_input.c's `shiftxform[]`: the character a key produces while shift is
/// held. Index 0..127; anything past the end types nothing.
pub const SHIFTXFORM: [u8; 128] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, b' ', b'!', b'"', b'#', b'$', b'%', b'&', b'"', b'(', b')', b'*', b'+',
    b'<', b'_', b'>', b'?', b')', b'!', b'@', b'#', b'$', b'%', b'^', b'&', b'*', b'(', b':', b':',
    b'<', b'+', b'>', b'?', b'@', b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K',
    b'L', b'M', b'N', b'O', b'P', b'Q', b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z', b'[',
    b'!', b']', b'"', b'_', b'\'', b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K',
    b'L', b'M', b'N', b'O', b'P', b'Q', b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z', b'{',
    b'|', b'}', b'~', 127,
];

impl Engine {
    // ---- i_timer.c ----

    /// `I_InitTimer`: the C version only prints; `basetime` is latched
    /// lazily by the first `I_GetTimeMS`.
    pub fn i_init_timer(&mut self) {}

    /// `I_GetTimeMS` (i_timer.c:62): latch `basetime` on first call, then
    /// `DG_GetTicksMs() - basetime` (wrapping u32, as C does).
    pub fn i_get_time_ms(&mut self) -> i32 {
        let plat = crate::plat!(self);
        let ticks = plat.ticks_ms();
        if !self.timer_started {
            self.basetime = ticks;
            self.timer_started = true;
        }
        ticks.wrapping_sub(self.basetime) as i32
    }

    /// `I_GetTime` (i_timer.c): `(I_GetTimeMS()*TICRATE)/1000`, integer
    /// arithmetic as in C.
    pub fn i_get_time(&mut self) -> i32 {
        let ms = self.i_get_time_ms() as i64;
        ((ms * TICRATE as i64) / 1000) as i32
    }

    /// `I_Sleep` (i_timer.c:76): `DG_SleepMs` — the only thing that moves
    /// the harness clock.
    pub fn i_sleep(&mut self, ms: u32) {
        let plat = crate::plat!(self);
        plat.sleep_ms(ms);
    }

    /// `I_StartFrame` (i_video.c): empty in the C.
    pub fn i_start_frame(&mut self) {}

    // ---- i_input.c / i_video.c ----

    /// `I_StartTic` (i_video.c): one `I_GetEvent`.
    pub fn i_start_tic(&mut self) {
        self.i_get_event();
    }

    /// `I_GetEvent` (i_input.c:279): drain pending key events into the
    /// event queue. `TranslateKey` is the identity for the doomgeneric
    /// platform (the at-keyboard mapping is commented out in the C), so
    /// `data1` is the raw key and `data2` is [`SHIFTXFORM`][key] when the
    /// shift key is down and the key itself otherwise. The C breaks out of
    /// the loop after a key-up event.
    pub fn i_get_event(&mut self) {
        loop {
            let Some((pressed, key)) = crate::plat!(self).get_key() else { break };
            let mut ev = Event::default();
            ev.typ = if pressed { EV_KEYDOWN } else { EV_KEYUP };
            ev.data1 = key as i32;
            if key == KEY_RSHIFT {
                self.shiftdown += if pressed { 1 } else { -1 };
            }
            if pressed {
                ev.data2 = self.get_typed_char(key) as i32;
            } else {
                ev.data2 = 0;
            }
            if ev.data1 != 0 {
                self.d_post_event(&ev);
            }
            if !pressed {
                break;
            }
        }
    }

    /// `GetTypedChar` (i_input.c:241): the shift-translated character for a
    /// key, or the key itself when shift is up.
    fn get_typed_char(&self, key: u8) -> u8 {
        if self.shiftdown > 0 {
            SHIFTXFORM.get(key as usize).copied().unwrap_or(0)
        } else {
            key
        }
    }

    // ---- d_loop.c ----

    /// `GetAdjustedTime` (d_loop.c): `I_GetTimeMS*TICRATE/1000` — the same
    /// value as `I_GetTime` under this platform.
    pub fn get_adjusted_time(&mut self) -> i32 {
        self.i_get_time()
    }

    /// `PlayersInGame` (d_loop.c): with no network client connected, "as
    /// long as we're not running as a drone, we're in the game".
    pub fn players_in_game(&self) -> bool {
        !self.net_client_connected
    }

    /// `GetLowTic` (d_loop.c): single-player — just `maketic`.
    pub fn get_low_tic(&self) -> i32 {
        self.maketic
    }

    /// `SinglePlayerClear` (d_loop.c): clear every `ingame` flag but the
    /// local player's.
    pub fn single_player_clear(&mut self, set_idx: usize) {
        for i in 0..NET_MAXPLAYERS {
            if i != self.localplayer as usize {
                self.ticdata[set_idx].ingame[i] = false;
            }
        }
    }

    /// `TicdupSquash` (d_loop.c): a tic used more than once loses its chat
    /// char and special buttons.
    pub fn ticdup_squash(&mut self, set_idx: usize) {
        for i in 0..NET_MAXPLAYERS {
            self.ticdata[set_idx].cmds[i].chatchar = 0;
            if self.ticdata[set_idx].cmds[i].buttons & BT_SPECIAL != 0 {
                self.ticdata[set_idx].cmds[i].buttons = 0;
            }
        }
    }

    /// `BuildNewTic` (d_loop.c:100): pump input, run the menu ticker, apply
    /// the overflow limit, build one zeroed ticcmd with its consistancy
    /// byte, store it, advance `maketic`.
    fn build_new_tic(&mut self) -> bool {
        let gameticdiv = self.gametic / self.ticdup;

        // read events from the OS
        self.i_start_tic();
        // process them (D_ProcessEvents → M_Responder/G_Responder)
        self.d_process_events();
        // run the menu ticker (M_Ticker: the skull counter)
        self.m_ticker();

        if self.drone {
            return false;
        }

        if self.new_sync {
            // Don't build more than one tic ahead of the game.
            if self.maketic - gameticdiv >= 1 {
                return false;
            }
        } else {
            // Don't fall more than half a buffer behind.
            if self.maketic - gameticdiv >= BACKUPTICS as i32 / 2 {
                return false;
            }
        }

        let mut cmd = TicCmd::default(); // memset(cmd, 0, sizeof(*cmd))
        self.g_build_ticcmd(&mut cmd, self.maketic);

        let idx = (self.maketic as usize) % BACKUPTICS;
        self.ticdata[idx].cmds[self.localplayer as usize] = cmd;
        self.ticdata[idx].ingame[self.localplayer as usize] = true;
        self.maketic += 1;
        true
    }

    /// `NetUpdate` (d_loop.c:~202): build tics to catch the clock up, with
    /// the `skiptics` catch-down the C keeps across calls.
    pub fn net_update(&mut self) {
        if self.singletics {
            return;
        }
        let nowtime = self.get_adjusted_time() / self.ticdup;
        if nowtime == self.lasttime {
            return;
        }
        let mut newtics = nowtime - self.lasttime;
        self.lasttime = nowtime;

        if newtics < 0 {
            self.skiptics = -newtics;
            newtics = 0;
        } else {
            self.skiptics = 0;
        }

        if self.skiptics <= newtics {
            newtics -= self.skiptics;
            self.skiptics = 0;
        } else {
            self.skiptics -= newtics;
            newtics = 0;
        }

        for _ in 0..newtics {
            if !self.build_new_tic() {
                break;
            }
        }
    }

    /// `TryRunTics` (d_loop.c:706): the whole wait-and-run loop, exactly as
    /// the C — including the 1 ms sleep granularity that puts a tic on every
    /// other frame under the harness clock.
    pub fn try_run_tics(&mut self) {
        let plat = crate::plat!(self);
        let entertic = self.i_get_time() / self.ticdup;
        let realtics = entertic - self.oldentertics;
        self.oldentertics = entertic;

        if self.singletics {
            self.build_new_tic();
        } else {
            self.net_update();
        }

        let mut lowtic = self.get_low_tic();
        let availabletics = lowtic - self.gametic / self.ticdup;
        let mut counts;
        if self.new_sync {
            counts = availabletics;
        } else {
            if realtics < availabletics - 1 {
                counts = realtics + 1;
            } else if realtics < availabletics {
                counts = realtics;
            } else {
                counts = availabletics;
            }
            if counts < 1 {
                counts = 1;
            }
            // OldNetSync: needs a network client; never at the title screen.
        }
        if counts < 1 {
            counts = 1;
        }

        // wait for enough tics to be available
        while !self.players_in_game() || lowtic < self.gametic / self.ticdup + counts {
            self.net_update();
            lowtic = self.get_low_tic();
            if lowtic < self.gametic / self.ticdup {
                self.i_error("TryRunTics: lowtic < gametic");
            }
            // if the clock ran past the target, give up on this call
            if self.i_get_time() / self.ticdup - entertic > 0 {
                return;
            }
            self.i_sleep(1);
        }

        // run the tics
        while counts > 0 {
            counts -= 1;
            if !self.players_in_game() {
                return;
            }
            let set_idx = ((self.gametic / self.ticdup) as usize) % BACKUPTICS;
            self.single_player_clear(set_idx);
            for _ in 0..self.ticdup {
                if self.gametic / self.ticdup > lowtic {
                    self.i_error("TryRunTics: gametic > lowtic");
                }
                // memcpy(local_playeringame, set->ingame, sizeof(...))
                for i in 0..NET_MAXPLAYERS {
                    self.local_playeringame[i] = self.ticdata[set_idx].ingame[i];
                }
                let cmds = self.ticdata[set_idx].cmds;
                let ingame = self.ticdata[set_idx].ingame;
                self.run_tic(&cmds, &ingame);
                self.gametic += 1;
                self.ticdup_squash(set_idx);
            }
            self.net_update();
        }
    }

    /// `D_StartNetGame`'s non-ORIGCODE single-player branch (d_loop.c):
    /// consoleplayer 0, one player, new_sync off, ticdup 1.
    pub fn d_start_net_game(&mut self) {
        self.consoleplayer = 0;
        self.new_sync = false;
        self.ticdup = 1;
        // LoadGameSettings (d_net.c): playeringame[i] = i < num_players.
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = i == 0;
        }
        self.localplayer = 0;
        self.displayplayer = 0;
    }

    /// `D_StartGameLoop` (d_loop.c): latch the loop's start time. Under the
    /// harness clock this is 1 at frame 0 (clock has reached 30 by then).
    pub fn d_start_game_loop(&mut self) {
        self.lasttime = self.get_adjusted_time() / self.ticdup;
    }

    // ---- d_net.c ----

    /// `RunTic` (d_net.c:60): publish the tic's commands, run the demo
    /// advance if flagged, then `G_Ticker`. The PlayerQuitGame loop is a
    /// no-op here: the only player in the game has `ingame` set by
    /// `BuildNewTic`, and the others are not `playeringame`.
    pub fn run_tic(&mut self, cmds: &[TicCmd; NET_MAXPLAYERS], _ingame: &[bool; NET_MAXPLAYERS]) {
        for i in 0..MAXPLAYERS {
            self.netcmds[i] = cmds[i];
        }
        if self.advancedemo {
            self.d_do_advance_demo();
        }
        self.g_ticker();
    }
}