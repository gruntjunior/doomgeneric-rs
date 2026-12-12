//! doom-headless: the port's side of the comparison with the C reference.
//!
//!   doom-headless run  CASE OUT WORKDIR
//!   doom-headless wad  CASE OUT
//!   doom-headless math CASE OUT
//!
//! Same arguments, case format and trace format as `doomref`
//! (ref/harness/harness.c, specified in ref/HARNESS.md).
//! Exit code 3 means "this mode is not implemented yet".
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;

fn main() -> ExitCode {
    debug_assert_eq!(doom::RESX * doom::RESY, 256_000);
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    match mode {
        "math" if args.len() == 4 => math_mode(&args[2], &args[3]),
        "wad" if args.len() == 4 => wad_mode(&args[2], &args[3]),
        "run" if args.len() == 5 => run_mode(&args[2], &args[3], &args[4]),
        "run" | "wad" | "math" => {
            eprintln!("doom-headless: mode {mode} is not implemented yet");
            ExitCode::from(3)
        }
        _ => {
            eprintln!("usage: doom-headless run CASE OUT WORKDIR | wad CASE OUT | math CASE OUT");
            ExitCode::from(2)
        }
    }
}

/// `strtoll(t, NULL, 0)`: optional sign, `0x` hex, leading-0 octal, else decimal;
/// stops at the first bad character and clamps on overflow.
fn strtoll(t: &str) -> i64 {
    let b = t.trim_start_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']).as_bytes();
    let (neg, mut i) = match b.first() {
        Some(b'-') => (true, 1),
        Some(b'+') => (false, 1),
        _ => (false, 0),
    };
    let mut base = 10u32;
    if b.get(i) == Some(&b'0') {
        if matches!(b.get(i + 1), Some(b'x' | b'X')) && b.get(i + 2).is_some_and(|c| c.is_ascii_hexdigit()) {
            base = 16;
            i += 2;
        } else {
            base = 8;
        }
    }
    let mut v: i128 = 0;
    while let Some(d) = b.get(i).and_then(|&c| (c as char).to_digit(base)) {
        v = (v * base as i128 + d as i128).min(1 << 70);
        i += 1;
    }
    let v = if neg { -v } else { v };
    v.clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

/// `strtol(t, NULL, 0)` truncated to `u32`: the case file's key code is
/// written `0x%02x` by gen.py, so base 0 is required.
fn strtol_base0(t: &str) -> Option<u32> {
    let v = strtoll(t);
    if v < 0 || v > u32::MAX as i64 {
        None
    } else {
        Some(v as u32)
    }
}

fn math_mode(case: &str, out: &str) -> ExitCode {
    use doom::m_fixed::{fixed_div, fixed_mul};
    use doom::tables::{FINESINE, FINETANGENT, TANTOANGLE};
    use doom::tables_math::{SLOPERANGE, aprox_distance, point_to_angle2, slope_div};
    use std::fmt::Write;

    let text = match std::fs::read(case) {
        Ok(t) => String::from_utf8_lossy(&t).into_owned(),
        Err(e) => {
            eprintln!("doom-headless: cannot open case {case}: {e}");
            return ExitCode::from(1);
        }
    };
    let mut rng = doom::m_random::Random::new();
    let mut o = String::new();
    for line in text.split('\n') {
        let line = line.trim_end_matches('\r');
        let mut toks = line.split(' ').filter(|t| !t.is_empty());
        let Some(op) = toks.next() else { continue };
        if op.starts_with('#') || op == "mode" {
            continue;
        }
        let a: Vec<i64> = toks.take(4).map(strtoll).collect();
        let n = a.len();
        o.push_str(op);
        for v in &a {
            let _ = write!(o, " {v}");
        }
        o.push_str(" =");
        let r = match (op, n) {
            ("FixedMul", 2) => Some(fixed_mul(a[0] as i32, a[1] as i32).to_string()),
            ("FixedDiv", 2) => Some(fixed_div(a[0] as i32, a[1] as i32).to_string()),
            ("finesine", 1) if (0..FINESINE.len() as i64).contains(&a[0]) => Some(FINESINE[a[0] as usize].to_string()),
            ("finetangent", 1) if (0..FINETANGENT.len() as i64).contains(&a[0]) => {
                Some(FINETANGENT[a[0] as usize].to_string())
            }
            ("tantoangle", 1) if (0..=SLOPERANGE as i64).contains(&a[0]) => Some(TANTOANGLE[a[0] as usize].to_string()),
            ("SlopeDiv", 2) => Some((slope_div(a[0] as u32, a[1] as u32) as i32).to_string()),
            ("PointToAngle2", 4) => {
                Some(point_to_angle2(a[0] as i32, a[1] as i32, a[2] as i32, a[3] as i32).to_string())
            }
            ("AproxDistance", 2) => Some(aprox_distance(a[0] as i32, a[1] as i32).to_string()),
            ("M_Random" | "P_Random", 1) => {
                rng.clear();
                for _ in 0..a[0] {
                    let v = if op == "M_Random" { rng.m_random() } else { rng.p_random() };
                    let _ = write!(o, " {v}");
                }
                Some(String::new())
            }
            _ => None,
        };
        match r {
            Some(s) if !s.is_empty() => {
                o.push(' ');
                o.push_str(&s);
            }
            Some(_) => {}
            None => o.push_str(" ?"),
        }
        o.push('\n');
    }
    if let Err(e) = std::fs::write(out, o) {
        eprintln!("doom-headless: cannot write {out}: {e}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

/// `iwad_path` in the harness: names are file names in `$DOOM_IWAD_DIR`.
fn iwad_path(name: &str) -> Option<String> {
    if name.contains('/') || name == ".." || name == "." {
        return None;
    }
    let dir = std::env::var("DOOM_IWAD_DIR").ok().filter(|d| !d.is_empty());
    Some(format!("{}/{name}", dir.as_deref().unwrap_or("/opt/freedoom")))
}

/// `atoi`.
fn atoi(t: &[u8]) -> i32 {
    let mut i = 0;
    while i < t.len() && matches!(t[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let neg = i < t.len() && t[i] == b'-';
    if i < t.len() && (t[i] == b'-' || t[i] == b'+') {
        i += 1;
    }
    let mut v: i64 = 0;
    while i < t.len() && t[i].is_ascii_digit() {
        v = (v * 10 + (t[i] - b'0') as i64).min(1 << 40);
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}

fn wad_mode(case: &str, out: &str) -> ExitCode {
    use std::io::Write;

    let die = |what: &str| {
        eprintln!("doom-headless: {what}");
        ExitCode::from(1)
    };
    let text = match std::fs::read(case) {
        Ok(t) => t,
        Err(e) => return die(&format!("cannot open case {case}: {e}")),
    };
    let mut wads = doom::w_wad::Wads::new();
    let mut o: Vec<u8> = Vec::new();
    for line in text.split(|&c| c == b'\n') {
        let mut line = line;
        while let [rest @ .., b'\r'] = line {
            line = rest;
        }
        let mut toks = line.split(|&c| c == b' ').filter(|t| !t.is_empty());
        let Some(tok) = toks.next() else { continue };
        if tok[0] == b'#' || tok == b"mode" {
            continue;
        }
        match tok {
            b"iwad" => {
                let Some(name) = toks.next() else { return die("iwad needs a name") };
                let name = String::from_utf8_lossy(name);
                let Some(path) = iwad_path(&name) else { return die("bad iwad name") };
                if let Err(e) = wads.add_file(&path) {
                    return die(&format!("cannot load {name}: {e}"));
                }
                let _ = writeln!(o, "N {}", wads.num_lumps());
            }
            b"lump" | b"index" => {
                let Some(arg) = toks.next() else { return die("lump/index needs an argument") };
                let num;
                if tok == b"lump" {
                    num = wads.check_num_for_name(arg);
                    o.extend_from_slice(b"L ");
                    o.extend(arg.iter().take_while(|&&c| c != 0));
                    let _ = write!(o, " {num}");
                } else {
                    num = atoi(arg);
                    if num < 0 || num as usize >= wads.num_lumps() {
                        let _ = writeln!(o, "I {num} -1");
                        continue;
                    }
                    let _ = write!(o, "I {num} ");
                    o.extend_from_slice(wads.lumps[num as usize].name_bytes());
                }
                if num >= 0 {
                    let len = wads.lump_length(num as usize);
                    let data = match wads.read_lump(num as usize) {
                        Ok(d) => d,
                        Err(e) => return die(&e.to_string()),
                    };
                    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
                    for &b in data {
                        h ^= b as u64;
                        h = h.wrapping_mul(0x100_0000_01b3);
                    }
                    let _ = write!(o, " {len} {h:016x}");
                }
                o.push(b'\n');
            }
            _ => return die(&format!("unknown wad line {}", String::from_utf8_lossy(tok))),
        }
    }
    if let Err(e) = std::fs::write(out, o) {
        return die(&format!("cannot write {out}: {e}"));
    }
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------
// run mode: the harness-faithful headless runner (harness.c's run_mode).
// ---------------------------------------------------------------------------

use doom::engine::Engine;
use doom::game::*;
use doom::Platform;

const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

fn fnv_i32(mut h: u64, v: i32) -> u64 {
    for b in v.to_le_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

fn fnv_bytes(data: &[u8]) -> u64 {
    let mut h = FNV_OFFSET;
    for &b in data {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// One parsed run case (harness.c's `parse_run_case`).
struct RunCase {
    iwad: String,
    /// Extra argv from `arg <rest-of-line>` directives.
    args: Vec<String>,
    frames: i64,
    /// `(frame, pressed, key)` from `key <frame> down|up <code>` lines.
    keys: Vec<(i64, bool, u8)>,
    /// `(frame, kind, slot, desc)`; kind 1=save, 2=load, 3=exitlevel.
    actions: Vec<(i64, i32, i64, String)>,
}

fn parse_run_case(text: &str) -> RunCase {
    let mut case = RunCase {
        iwad: String::new(),
        args: Vec::new(),
        frames: 0,
        keys: Vec::new(),
        actions: Vec::new(),
    };
    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, ' ');
        let tok = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("");
        match tok {
            // The case's own mode line; run.py dispatches on it too.
            "mode" => {
                if rest.trim() != "run" {
                    panic!("unsupported case mode: {}", rest.trim());
                }
            }
            "iwad" => case.iwad = rest.trim().to_string(),
            "arg" => case.args.push(rest.trim().to_string()),
            "frames" => case.frames = rest.trim().parse().expect("frames"),
            "key" => {
                // key <frame> down|up <code>
                let mut it = rest.split_whitespace();
                let frame: i64 = it.next().expect("key frame").parse().expect("key frame");
                let dir = it.next().expect("key dir");
                let pressed = match dir {
                    "down" => true,
                    "up" => false,
                    _ => panic!("key direction"),
                };
                // strtol(code, NULL, 0): base 0, so "0x7f" is hex.
                let code: u32 = strtol_base0(it.next().expect("key code")).expect("key code");
                case.keys.push((frame, pressed, code as u8));
            }
            "save" => {
                // save <frame> <slot> <desc...>
                let mut it = rest.splitn(3, ' ');
                let frame: i64 = it.next().expect("save frame").parse().expect("save frame");
                let slot: i64 = it.next().expect("save slot").parse().expect("save slot");
                case.actions.push((frame, 1, slot, it.next().unwrap_or("").to_string()));
            }
            "load" => {
                // load <frame> <slot>
                let mut it = rest.splitn(2, ' ');
                let frame: i64 = it.next().expect("load frame").parse().expect("load frame");
                let slot: i64 = it.next().expect("load slot").parse().expect("load slot");
                case.actions.push((frame, 2, slot, String::new()));
            }
            "exitlevel" => {
                let frame: i64 = rest.trim().parse().expect("exitlevel frame");
                case.actions.push((frame, 3, 0, String::new()));
            }
            other => panic!("unknown case directive: {other}"),
        }
    }
    case
}

/// The harness's platform, traced: every DG_*/Snd_*/Mus_* call the engine
/// makes becomes one trace line, in C order, exactly as harness.c does.
struct TracePlatform {
    frame: i64,
    draw_index: i64,
    /// `clock_ms` — starts at 1 (harness.c: `frame=0; clock_ms=1`), only
    /// `sleep_ms` moves it.
    clock_ms: u32,
    out: std::fs::File,
    keys: Vec<(i64, bool, u8)>,
    keypos: usize,
    /// `channel_end[NUM_CHANNELS]` for Snd_SoundIsPlaying.
    channel_end: Vec<i64>,
    /// The registered/playing song (Mus_* bookkeeping).
    next_song: usize,
    playing_song: usize,
    song_paused: bool,
}

impl TracePlatform {
    fn new(out: std::fs::File, keys: Vec<(i64, bool, u8)>) -> Self {
        Self {
            frame: 0,
            draw_index: 0,
            clock_ms: 1,
            out,
            keys,
            keypos: 0,
            channel_end: vec![0; 16], // NUM_CHANNELS
            next_song: 0,
            playing_song: 0,
            song_paused: false,
        }
    }

    fn line(&mut self, s: String) {
        use std::io::Write;
        self.out.write_all(s.as_bytes()).expect("trace write");
    }
}

impl Platform for TracePlatform {
    fn draw_frame(&mut self, pixels: &[u32]) {
        // DG_DrawFrame: hash the framebuffer as i32 LE words and print the
        // V line; DOOMREF_DUMP_DIR's PNG dumps are not set by run.py.
        let mut h = FNV_OFFSET;
        for &p in pixels {
            h = fnv_i32(h, p as i32);
        }
        self.line(format!("V {} {} {:016x}\n", self.frame, self.draw_index, h));
        self.draw_index += 1;
    }

    fn sleep_ms(&mut self, ms: u32) {
        self.clock_ms = self.clock_ms.wrapping_add(ms);
    }

    fn ticks_ms(&mut self) -> u32 {
        self.clock_ms
    }

    fn get_key(&mut self) -> Option<(bool, u8)> {
        // DG_GetKey: deliver queued keys whose frame is due (<= current).
        while self.keypos < self.keys.len() && self.keys[self.keypos].0 <= self.frame {
            let ( _, pressed, key) = self.keys[self.keypos];
            self.keypos += 1;
            return Some((pressed, key));
        }
        None
    }

    fn set_window_title(&mut self, title: &str) {
        // DG_SetWindowTitle: the T line.
        self.line(format!("T {} {}\n", self.frame, title));
    }

    // ---- sound_module_t (harness Snd_*) ----

    fn snd_init(&mut self, _use_sfx_prefix: bool) -> bool {
        // Snd_Init: the device list contains SNDDEVICE_SB, so init succeeds.
        true
    }

    fn snd_shutdown(&mut self) {}

    fn snd_update(&mut self) {}

    fn snd_update_sound_params(&mut self, channel: i32, vol: i32, sep: i32) {
        self.line(format!("A {} param {} {} {}\n", self.frame, channel, vol, sep));
    }

    fn snd_start_sound(&mut self, sfx_name: &str, duration_ms: i64, channel: i32, vol: i32, sep: i32) -> i32 {
        // Snd_StartSound: the start line, then the channel expires on the
        // same clock the harness uses (clock_ms + the DMX duration).
        self.line(format!("A {} start {} {} {} {}\n", self.frame, sfx_name, channel, vol, sep));
        if channel >= 0 && channel < 16 {
            self.channel_end[channel as usize] = self.clock_ms as i64 + duration_ms;
        }
        channel
    }

    fn snd_stop_sound(&mut self, channel: i32) {
        self.line(format!("A {} stop {}\n", self.frame, channel));
        self.channel_end[channel as usize] = 0;
    }

    fn snd_sound_is_playing(&mut self, channel: i32) -> bool {
        if channel < 0 || channel >= 16 {
            return false;
        }
        (self.clock_ms as i64) < self.channel_end[channel as usize]
    }

    fn snd_cache_sounds(&mut self, _num_sounds: i32) {}

    // ---- music_module_t (harness Mus_*) ----

    fn music_init(&mut self) {}

    fn music_shutdown(&mut self) {}

    fn music_set_volume(&mut self, volume: i32) {
        self.line(format!("A {} mvol {}\n", self.frame, volume));
    }

    fn music_pause(&mut self) {
        self.line(format!("A {} mpause\n", self.frame));
        self.song_paused = true;
    }

    fn music_resume(&mut self) {
        self.line(format!("A {} mresume\n", self.frame));
        self.song_paused = false;
    }

    fn music_register_song(&mut self, data: &[u8]) -> usize {
        // Mus_RegisterSong: hash the song bytes; the handle is the id.
        let h = fnv_bytes(data);
        self.line(format!("A {} mreg {} {:016x}\n", self.frame, data.len(), h));
        self.next_song += 1;
        self.next_song
    }

    fn music_unregister_song(&mut self, handle: usize) {
        self.line(format!("A {} munreg\n", self.frame));
        if handle == self.playing_song {
            self.playing_song = 0;
        }
    }

    fn music_play_song(&mut self, handle: usize, looping: bool) {
        self.line(format!("A {} mplay {}\n", self.frame, looping as i32));
        self.playing_song = handle;
        self.song_paused = false;
    }

    fn music_stop_song(&mut self) {
        self.line(format!("A {} mstop\n", self.frame));
        self.playing_song = 0;
    }

    fn music_is_playing(&mut self) -> bool {
        self.playing_song != 0 && !self.song_paused
    }

    fn music_poll(&mut self) {}
}


/// The engine owns its platform as `Box<dyn Platform>`, which hides the
/// concrete type; `run_mode` still needs the trace file, the frame counter
/// and the draw index. This handle shares one [`TracePlatform`] between the
/// two by reference counting, and forwards every [`Platform`] call.
struct Shared(Rc<RefCell<TracePlatform>>);

impl Platform for Shared {
    fn draw_frame(&mut self, pixels: &[u32]) {
        self.0.borrow_mut().draw_frame(pixels)
    }
    fn sleep_ms(&mut self, ms: u32) {
        self.0.borrow_mut().sleep_ms(ms)
    }
    fn ticks_ms(&mut self) -> u32 {
        self.0.borrow_mut().ticks_ms()
    }
    fn get_key(&mut self) -> Option<(bool, u8)> {
        self.0.borrow_mut().get_key()
    }
    fn set_window_title(&mut self, title: &str) {
        self.0.borrow_mut().set_window_title(title)
    }
    fn snd_init(&mut self, use_sfx_prefix: bool) -> bool {
        self.0.borrow_mut().snd_init(use_sfx_prefix)
    }
    fn snd_shutdown(&mut self) {
        self.0.borrow_mut().snd_shutdown()
    }
    fn snd_update(&mut self) {
        self.0.borrow_mut().snd_update()
    }
    fn snd_update_sound_params(&mut self, channel: i32, vol: i32, sep: i32) {
        self.0.borrow_mut().snd_update_sound_params(channel, vol, sep)
    }
    fn snd_start_sound(&mut self, sfx_name: &str, duration_ms: i64, channel: i32, vol: i32, sep: i32) -> i32 {
        self.0.borrow_mut().snd_start_sound(sfx_name, duration_ms, channel, vol, sep)
    }
    fn snd_stop_sound(&mut self, channel: i32) {
        self.0.borrow_mut().snd_stop_sound(channel)
    }
    fn snd_sound_is_playing(&mut self, channel: i32) -> bool {
        self.0.borrow_mut().snd_sound_is_playing(channel)
    }
    fn snd_cache_sounds(&mut self, num_sounds: i32) {
        self.0.borrow_mut().snd_cache_sounds(num_sounds)
    }
    fn music_init(&mut self) {
        self.0.borrow_mut().music_init()
    }
    fn music_shutdown(&mut self) {
        self.0.borrow_mut().music_shutdown()
    }
    fn music_set_volume(&mut self, volume: i32) {
        self.0.borrow_mut().music_set_volume(volume)
    }
    fn music_pause(&mut self) {
        self.0.borrow_mut().music_pause()
    }
    fn music_resume(&mut self) {
        self.0.borrow_mut().music_resume()
    }
    fn music_register_song(&mut self, data: &[u8]) -> usize {
        self.0.borrow_mut().music_register_song(data)
    }
    fn music_unregister_song(&mut self, handle: usize) {
        self.0.borrow_mut().music_unregister_song(handle)
    }
    fn music_play_song(&mut self, handle: usize, looping: bool) {
        self.0.borrow_mut().music_play_song(handle, looping)
    }
    fn music_stop_song(&mut self) {
        self.0.borrow_mut().music_stop_song()
    }
    fn music_is_playing(&mut self) -> bool {
        self.0.borrow_mut().music_is_playing()
    }
    fn music_poll(&mut self) {
        self.0.borrow_mut().music_poll()
    }
}

/// The harness's `state_hash`, field for field (harness.c:380). The player
/// order and the ammo/maxammo interleaving are transcribed from the C; at
/// the title screen every player field is zero, so the order cannot change
/// the result there — it matters for the later categories.
fn state_hash(engine: &Engine) -> u64 {
    let mut h = FNV_OFFSET;
    h = fnv_i32(h, engine.gametic);
    h = fnv_i32(h, engine.leveltime);
    h = fnv_i32(h, engine.gamestate);
    h = fnv_i32(h, engine.gameaction);
    h = fnv_i32(h, engine.gameskill);
    h = fnv_i32(h, engine.gameepisode);
    h = fnv_i32(h, engine.gamemap);
    h = fnv_i32(h, engine.paused as i32);
    h = fnv_i32(h, engine.menuactive as i32);
    h = fnv_i32(h, engine.automapactive as i32);
    h = fnv_i32(h, engine.random.prndindex as i32);
    h = fnv_i32(h, engine.random.rndindex as i32);

    let p = &engine.players[engine.consoleplayer as usize];
    h = fnv_i32(h, p.playerstate);
    h = fnv_i32(h, p.viewz);
    h = fnv_i32(h, p.viewheight);
    h = fnv_i32(h, p.deltaviewheight);
    h = fnv_i32(h, p.bob);
    h = fnv_i32(h, p.health);
    h = fnv_i32(h, p.armorpoints);
    h = fnv_i32(h, p.armortype);
    for &v in p.powers.iter() {
        h = fnv_i32(h, v);
    }
    for &v in p.cards.iter() {
        h = fnv_i32(h, v);
    }
    h = fnv_i32(h, p.backpack);
    h = fnv_i32(h, p.readyweapon);
    h = fnv_i32(h, p.pendingweapon);
    for &v in p.weaponowned.iter() {
        h = fnv_i32(h, v);
    }
    for i in 0..NUMAMMO {
        h = fnv_i32(h, p.ammo[i]);
        h = fnv_i32(h, p.maxammo[i]);
    }
    h = fnv_i32(h, p.cheats);
    h = fnv_i32(h, p.refire);
    h = fnv_i32(h, p.killcount);
    h = fnv_i32(h, p.itemcount);
    h = fnv_i32(h, p.secretcount);
    h = fnv_i32(h, p.damagecount);
    h = fnv_i32(h, p.bonuscount);
    h = fnv_i32(h, p.extralight);
    h = fnv_i32(h, p.fixedcolormap);

    for t in engine.thinkers.iter() {
        if !t.is_mobj {
            continue;
        }
        h = fnv_i32(h, t.type_);
        h = fnv_i32(h, t.x);
        h = fnv_i32(h, t.y);
        h = fnv_i32(h, t.z);
        h = fnv_i32(h, t.angle);
        h = fnv_i32(h, t.momx);
        h = fnv_i32(h, t.momy);
        h = fnv_i32(h, t.momz);
        h = fnv_i32(h, t.health);
        h = fnv_i32(h, t.tics);
        h = fnv_i32(h, t.state);
        h = fnv_i32(h, t.flags);
        h = fnv_i32(h, t.movedir);
        h = fnv_i32(h, t.movecount);
        h = fnv_i32(h, t.reactiontime);
        h = fnv_i32(h, t.threshold);
    }

    for s in engine.sectors.iter().take(engine.numsectors as usize) {
        h = fnv_i32(h, s.floorheight);
        h = fnv_i32(h, s.ceilingheight);
        h = fnv_i32(h, s.lightlevel);
        h = fnv_i32(h, s.special);
        h = fnv_i32(h, s.floorpic);
        h = fnv_i32(h, s.ceilingpic);
    }
    h
}

/// `finish` (harness.c): the E line, then the workdir's files as G lines
/// (recursive, names sorted by strcmp within each directory), then close.
fn finish(plat: &mut TracePlatform, workdir: &str) {
    // demorecording would write the demo file; never set at the title.
    plat.line(format!("E {}\n", plat.frame));
    list_files(plat, workdir, "");
}

fn list_files(plat: &mut TracePlatform, dir: &str, prefix: &str) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    // strcmp order, as the C's qsort comparator.
    names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    for name in names {
        let path = format!("{dir}/{name}");
        let meta = match std::fs::metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            list_files(plat, &path, &format!("{prefix}{name}/"));
        } else if meta.is_file() {
            let data = std::fs::read(&path).unwrap_or_default();
            let h = fnv_bytes(&data);
            plat.line(format!("G {}{} {} {:016x}\n", prefix, name, meta.len(), h));
        }
    }
}

fn run_mode(case_path: &str, out_path: &str, workdir: &str) -> ExitCode {
    let die = |msg: String| -> ExitCode {
        eprintln!("doom-headless: {msg}");
        ExitCode::from(2)
    };

    let case_text = match std::fs::read_to_string(case_path) {
        Ok(t) => t,
        Err(e) => return die(format!("cannot read case {case_path}: {e}")),
    };
    let case = parse_run_case(&case_text);

    // The IWAD lives in DOOM_IWAD_DIR or /opt/freedoom (harness.c).
    let iwad_dir = std::env::var("DOOM_IWAD_DIR").unwrap_or_else(|_| "/opt/freedoom".to_string());
    let iwad_path = format!("{}/{}", iwad_dir.trim_end_matches('/'), case.iwad);

    let out = match std::fs::File::create(out_path) {
        Ok(f) => f,
        Err(e) => return die(format!("cannot create {out_path}: {e}")),
    };

    // chdir into the workdir before the engine starts (harness.c).
    let wd = match std::fs::canonicalize(workdir) {
        Ok(p) => p,
        Err(e) => return die(format!("cannot enter workdir {workdir}: {e}")),
    };
    if let Err(e) = std::env::set_current_dir(&wd) {
        return die(format!("chdir {}: {e}", wd.display()));
    }

    // argv: ["doom", "-iwad", <path>, ...case args] (harness.c).
    let mut argv = vec!["doom".to_string(), "-iwad".to_string(), iwad_path];
    argv.extend(case.args.iter().cloned());

    let mut engine = Engine::new(argv);
    // The engine owns the platform: every DG_*/Snd_*/Mus_* call it makes
    // goes through it, including the ones from level-play code that has no
    // platform parameter of its own. `Shared` keeps a handle on the same
    // object so the runner can still drive the frame counter and write the
    // S/E lines.
    let plat = Rc::new(RefCell::new(TracePlatform::new(out, case.keys.clone())));
    engine.attach_platform(Box::new(Shared(plat.clone())));

    // Frame 0: the case's actions run before the engine exists (the harness
    // runs them against a zeroed engine too); save/load/exitlevel are
    // level-play operations the title cases never carry.
    run_actions(&mut engine, &case.actions, 0);

    // doomgeneric_Create → D_DoomMain (through frame 0's Tick).
    engine.doom_main();
    plat.borrow_mut().line(format!("S 0 {:016x}\n", state_hash(&engine)));

    // Frames 1..N.
    for frame in 1..=case.frames {
        {
            let p = &mut *plat.borrow_mut();
            p.frame = frame;
            p.draw_index = 0;
        }
        run_actions(&mut engine, &case.actions, frame);
        engine.doomgeneric_tick();
        let h = state_hash(&engine);
        plat.borrow_mut().line(format!("S {frame} {h:016x}\n"));
    }

    finish(&mut plat.borrow_mut(), ".");
    ExitCode::from(0)
}

/// `run_actions` (harness.c): the case's save/load/exitlevel directives for
/// the current frame. None of them is a title-screen operation; exitlevel
/// only fires in GS_LEVEL, which the title screen never reaches.
fn run_actions(engine: &mut Engine, actions: &[(i64, i32, i64, String)], frame: i64) {
    for (aframe, kind, slot, desc) in actions {
        if *aframe != frame {
            continue;
        }
        match *kind {
            1 => engine.i_error(&format!("save action unimplemented (slot {slot})")),
            2 => engine.i_error(&format!("load action unimplemented (slot {slot})")),
            3 => {
                if engine.gamestate == GS_LEVEL {
                    engine.i_error("exitlevel action unimplemented (level play)");
                }
            }
            _ => {}
        }
    }
}
