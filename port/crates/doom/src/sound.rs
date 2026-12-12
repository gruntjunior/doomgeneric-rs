//! `s_sound.c` + `i_sound.c`: the sound/music subsystem and its module
//! wiring. The platform (the harness's `Snd_*`/`Mus_*`, mirrored by the
//! port's runner) is reached through the `Platform` trait; every trace line
//! the subsystem can emit (`A ... mvol/mreg/mplay/munreg/mstop/mpause/
//! mresume/param/start/stop`) comes from those platform calls, in C order.
//!
//! Module selection (i_sound.c): `snd_musicdevice`/`snd_sfxdevice` init to
//! `SNDDEVICE_SB`; `InitSfxModule` picks the module whose device list
//! contains the sfx device and whose `Init` returns true; `InitMusicModule`
//! picks the music module unconditionally. The runner's platform mirrors the
//! harness's device lists, so both modules are active exactly as under
//! `doomref`.

use crate::engine::Engine;
use crate::m_fixed::{fixed_mul, FRACBITS};
use crate::tables_math::{finesine, ANGLETOFINESHIFT};
use crate::Platform;

// i_sound.h snddevice_t
pub const SNDDEVICE_NONE: i32 = 0;
pub const SNDDEVICE_PCSPEAKER: i32 = 1;
pub const SNDDEVICE_ADLIB: i32 = 2;
pub const SNDDEVICE_SB: i32 = 3;
pub const SNDDEVICE_PAS: i32 = 4;
pub const SNDDEVICE_GUS: i32 = 5;
pub const SNDDEVICE_WAVEBLASTER: i32 = 6;
pub const SNDDEVICE_SOUNDCANVAS: i32 = 7;
pub const SNDDEVICE_GENMIDI: i32 = 8;
pub const SNDDEVICE_AWE32: i32 = 9;
pub const SNDDEVICE_CD: i32 = 10;

// sounds.h musicenum_t — values verified against the enum order
// (mus_None=0 ... mus_dm2int=67, NUMMUSIC=68).
pub const MUS_NONE: i32 = 0;
pub const MUS_INTRO: i32 = 29;
pub const MUS_INTROA: i32 = 32;
pub const MUS_DM2TTL: i32 = 66;
pub const NUMMUSIC: i32 = 68;

/// NUMSFX: the count of `sfx_` enum members in sounds.h. Only used for the
/// (unobservable) S_sfx init loop and `Snd_CacheSounds`'s argument.
pub const NUMSFX: i32 = 109;

/// s_sound.c:106 — the mixing channel count.
pub const SND_CHANNELS: usize = 8;

/// `S_music[]` names (sounds.c), indexed by the musicenum_t values.
/// Index 0 is the NULL entry (`MUSIC(NULL)`); it is never playable.
pub const S_MUSIC_NAMES: [&str; NUMMUSIC as usize] = [
    "", // mus_None (NULL in C)
    "e1m1", "e1m2", "e1m3", "e1m4", "e1m5", "e1m6", "e1m7", "e1m8", "e1m9",
    "e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9",
    "e3m1", "e3m2", "e3m3", "e3m4", "e3m5", "e3m6", "e3m7", "e3m8", "e3m9",
    "inter", "intro", "bunny", "victor", "introa", "runnin", "stalks", "countd",
    "betwee", "doom", "the_da", "shawn", "ddtblu", "in_cit", "dead", "stlks2",
    "theda2", "doom2", "ddtbl2", "runni2", "dead2", "stlks3", "romero", "shawn2",
    "messag", "count2", "ddtbl3", "ampie", "theda3", "adrian", "messg2", "romer2",
    "tense", "shawn3", "openin", "evil", "ultima", "read_m", "dm2ttl", "dm2int",
];

/// `musicinfo_t` (i_sound.h): name, cached lumpnum (0 = not yet looked up),
/// cached data, and the registered-song handle (0 = none).
#[derive(Clone, Debug)]
pub struct MusicInfo {
    pub lumpnum: usize,
    pub has_data: bool,
    pub handle: usize,
}

impl Default for MusicInfo {
    fn default() -> Self {
        Self { lumpnum: 0, has_data: false, handle: 0 }
    }
}

/// `channel_t` (s_sound.h): one mixing channel.
#[derive(Clone, Copy, Default)]
pub struct Channel {
    /// `sfxinfo` pointer placeholder (None = 0 in C), an index into
    /// [`S_SFX`] / [`Engine::s_sfx`].
    pub sfxinfo: Option<usize>,
    pub handle: i32,
    /// `origin` — the mobj id that started the sound, -1 for NULL.
    pub origin: i32,
}

/// The runtime half of `sfxinfo_t` (s_sound.c): `usefulness` and `lumpnum`,
/// both -1 until [`Engine::s_init`] runs.
#[derive(Clone, Copy, Default)]
pub struct SfxRuntime {
    pub usefulness: i32,
    pub lumpnum: i32,
}

/// `sfxinfo_t` (sounds.h): the static half of `S_sfx[]` — name, priority,
/// the `link` entry (None = NULL), pitch and volume.
pub const S_SFX: [(&str, i32, Option<usize>, i32, i32); NUMSFX as usize] = [
    ("none", 0, None, 0, 0),
    ("pistol", 64, None, 0, 0),
    ("shotgn", 64, None, 0, 0),
    ("sgcock", 64, None, 0, 0),
    ("dshtgn", 64, None, 0, 0),
    ("dbopn", 64, None, 0, 0),
    ("dbcls", 64, None, 0, 0),
    ("dbload", 64, None, 0, 0),
    ("plasma", 64, None, 0, 0),
    ("bfg", 64, None, 0, 0),
    ("sawup", 64, None, 0, 0),
    ("sawidl", 118, None, 0, 0),
    ("sawful", 64, None, 0, 0),
    ("sawhit", 64, None, 0, 0),
    ("rlaunc", 64, None, 0, 0),
    ("rxplod", 70, None, 0, 0),
    ("firsht", 70, None, 0, 0),
    ("firxpl", 70, None, 0, 0),
    ("pstart", 100, None, 0, 0),
    ("pstop", 100, None, 0, 0),
    ("doropn", 100, None, 0, 0),
    ("dorcls", 100, None, 0, 0),
    ("stnmov", 119, None, 0, 0),
    ("swtchn", 78, None, 0, 0),
    ("swtchx", 78, None, 0, 0),
    ("plpain", 96, None, 0, 0),
    ("dmpain", 96, None, 0, 0),
    ("popain", 96, None, 0, 0),
    ("vipain", 96, None, 0, 0),
    ("mnpain", 96, None, 0, 0),
    ("pepain", 96, None, 0, 0),
    ("slop", 78, None, 0, 0),
    ("itemup", 78, None, 0, 0),
    ("wpnup", 78, None, 0, 0),
    ("oof", 96, None, 0, 0),
    ("telept", 32, None, 0, 0),
    ("posit1", 98, None, 0, 0),
    ("posit2", 98, None, 0, 0),
    ("posit3", 98, None, 0, 0),
    ("bgsit1", 98, None, 0, 0),
    ("bgsit2", 98, None, 0, 0),
    ("sgtsit", 98, None, 0, 0),
    ("cacsit", 98, None, 0, 0),
    ("brssit", 94, None, 0, 0),
    ("cybsit", 92, None, 0, 0),
    ("spisit", 90, None, 0, 0),
    ("bspsit", 90, None, 0, 0),
    ("kntsit", 90, None, 0, 0),
    ("vilsit", 90, None, 0, 0),
    ("mansit", 90, None, 0, 0),
    ("pesit", 90, None, 0, 0),
    ("sklatk", 70, None, 0, 0),
    ("sgtatk", 70, None, 0, 0),
    ("skepch", 70, None, 0, 0),
    ("vilatk", 70, None, 0, 0),
    ("claw", 70, None, 0, 0),
    ("skeswg", 70, None, 0, 0),
    ("pldeth", 32, None, 0, 0),
    ("pdiehi", 32, None, 0, 0),
    ("podth1", 70, None, 0, 0),
    ("podth2", 70, None, 0, 0),
    ("podth3", 70, None, 0, 0),
    ("bgdth1", 70, None, 0, 0),
    ("bgdth2", 70, None, 0, 0),
    ("sgtdth", 70, None, 0, 0),
    ("cacdth", 70, None, 0, 0),
    ("skldth", 70, None, 0, 0),
    ("brsdth", 32, None, 0, 0),
    ("cybdth", 32, None, 0, 0),
    ("spidth", 32, None, 0, 0),
    ("bspdth", 32, None, 0, 0),
    ("vildth", 32, None, 0, 0),
    ("kntdth", 32, None, 0, 0),
    ("pedth", 32, None, 0, 0),
    ("skedth", 32, None, 0, 0),
    ("posact", 120, None, 0, 0),
    ("bgact", 120, None, 0, 0),
    ("dmact", 120, None, 0, 0),
    ("bspact", 100, None, 0, 0),
    ("bspwlk", 100, None, 0, 0),
    ("vilact", 100, None, 0, 0),
    ("noway", 78, None, 0, 0),
    ("barexp", 60, None, 0, 0),
    ("punch", 64, None, 0, 0),
    ("hoof", 70, None, 0, 0),
    ("metal", 70, None, 0, 0),
    ("chgun", 64, Some(1), 150, 0),
    ("tink", 60, None, 0, 0),
    ("bdopn", 100, None, 0, 0),
    ("bdcls", 100, None, 0, 0),
    ("itmbk", 100, None, 0, 0),
    ("flame", 32, None, 0, 0),
    ("flamst", 32, None, 0, 0),
    ("getpow", 60, None, 0, 0),
    ("bospit", 70, None, 0, 0),
    ("boscub", 70, None, 0, 0),
    ("bossit", 70, None, 0, 0),
    ("bospn", 70, None, 0, 0),
    ("bosdth", 70, None, 0, 0),
    ("manatk", 70, None, 0, 0),
    ("mandth", 70, None, 0, 0),
    ("sssit", 70, None, 0, 0),
    ("ssdth", 70, None, 0, 0),
    ("keenpn", 70, None, 0, 0),
    ("keendt", 70, None, 0, 0),
    ("skeact", 70, None, 0, 0),
    ("skesit", 70, None, 0, 0),
    ("skeatk", 70, None, 0, 0),
    ("radio", 60, None, 0, 0),
];

// s_sound.c's distance constants.
pub const S_CLIPPING_DIST: i32 = 1200 * crate::p_setup::FRACUNIT;
pub const S_CLOSE_DIST: i32 = 200 * crate::p_setup::FRACUNIT;
pub const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> crate::m_fixed::FRACBITS;
pub const S_STEREO_SWING: i32 = 96 * crate::p_setup::FRACUNIT;
/// `NORM_SEP` — the separation of a sound with no origin.
pub const NORM_SEP: i32 = 128;

impl Engine {
    /// `I_InitSound(use_sfx_prefix)` (i_sound.c): pick the sfx module via
    /// the device list, then the music module unconditionally.
    /// `-nosound`/`-nosfx`/`-nomusic`/screensaver are not in the title
    /// cases; the checks are kept for faithfulness.
    pub fn i_init_sound(&mut self) {
        let plat = crate::plat!(self);
        let nosound = crate::argv::parm_exists(&self.args, "-nosound");
        let nosfx = crate::argv::parm_exists(&self.args, "-nosfx");
        let nomusic = crate::argv::parm_exists(&self.args, "-nomusic");
        if !nosound && !self.screensaver_mode {
            if !nomusic
                && (self.snd_musicdevice == SNDDEVICE_GENMIDI
                    || self.snd_musicdevice == SNDDEVICE_GUS)
            {
                // I_InitTimidityConfig — commented out in the C as well.
            }
            if !nosfx {
                // InitSfxModule: the platform's device list contains
                // SNDDEVICE_SB (as the harness's does), so Init(true) runs
                // and its result selects the module.
                self.sfx_prefix = true;
                if plat.snd_init(true) {
                    self.sound_module = true;
                }
            }
            if !nomusic {
                // InitMusicModule: unconditional for the doomgeneric module.
                self.music_module = true;
            }
        }
    }

    /// `I_InitMusic` (i_sound.c): `music_module->Init()`.
    pub fn i_init_music(&mut self) {
        let plat = crate::plat!(self);
        if self.music_module {
            plat.music_init();
        }
    }

    /// `S_Init(sfxVolume, musicVolume)` (s_sound.c:109). D_DoomMain calls
    /// it with `sfxVolume*8, musicVolume*8` = (64, 64).
    pub fn s_init(&mut self, sfx_volume: i32, music_volume: i32) {
        let plat = crate::plat!(self);
        // I_PrecacheSounds(S_sfx, NUMSFX) — Snd_CacheSounds is silent.
        if self.sound_module {
            plat.snd_cache_sounds(NUMSFX);
        }
        self.s_set_sfx_volume(sfx_volume);
        self.s_set_music_volume(music_volume);
        // channels = Z_Malloc(snd_channels*sizeof(channel_t)); all free.
        self.channels = vec![Channel::default(); SND_CHANNELS];
        self.mus_paused = false;
        // S_sfx[i].lumpnum = usefulness = -1 for i in 1..NUMSFX.
        for i in 1..NUMSFX as usize {
            self.s_sfx[i].lumpnum = -1;
            self.s_sfx[i].usefulness = -1;
        }
        // I_AtExit(S_Shutdown, true): S_Shutdown only runs on I_Error, and
        // its platform calls emit nothing — the registry is not needed.
    }

    /// `S_SetSfxVolume` (s_sound.c:86): bounds-check, then store. Silent.
    pub fn s_set_sfx_volume(&mut self, volume: i32) {
        if volume < 0 || volume > 127 {
            self.i_error(&format!("Attempt to set sfx volume at {volume}"));
        }
        self.snd_sfx_volume = volume;
    }

    /// `S_SetMusicVolume` (s_sound.c:90): bounds-check, then
    /// `I_SetMusicVolume` → `Mus_SetMusicVolume` → **A mvol**.
    pub fn s_set_music_volume(&mut self, volume: i32) {
        if volume < 0 || volume > 127 {
            self.i_error(&format!("Attempt to set music volume at {volume}"));
        }
        self.i_set_music_volume(volume);
    }

    /// `I_SetMusicVolume` (i_sound.c).
    pub fn i_set_music_volume(&mut self, volume: i32) {
        let plat = crate::plat!(self);
        if self.music_module {
            plat.music_set_volume(volume);
        }
    }

    /// `S_StartMusic(m_id)` (s_sound.c): `S_ChangeMusic(m_id, false)`.
    pub fn s_start_music(&mut self, m_id: i32) {
        self.s_change_music(m_id, false);
    }

    /// `S_ChangeMusic(musicnum, looping)` (s_sound.c:590): the intro swap,
    /// the same-song early return, the stop-old, the lump cache, then
    /// `I_RegisterSong` (**A mreg**) and `I_PlaySong` (**A mplay**).
    pub fn s_change_music(&mut self, musicnum: i32, looping: bool) {
        let mut musicnum = musicnum;
        // d_intro has an OPL variant (d_introa) used for ADLIB/SB.
        if musicnum == MUS_INTRO
            && (self.snd_musicdevice == SNDDEVICE_ADLIB || self.snd_musicdevice == SNDDEVICE_SB)
        {
            musicnum = MUS_INTROA;
        }
        let idx;
        if musicnum <= MUS_NONE || musicnum >= NUMMUSIC {
            self.i_error(&format!("Bad music number {musicnum}"));
            return;
        } else {
            idx = musicnum as usize;
        }
        // Same song already playing: do nothing.
        if self.mus_playing == Some(idx) {
            return;
        }
        // shutdown old music
        self.s_stop_music();

        // get lumpnum if necessary (0 = not yet looked up, as in C)
        if self.s_music[idx].lumpnum == 0 {
            // M_snprintf(namebuf, sizeof, "d_%s", DEH_String(music->name));
            // DEH_String is the identity (FEATURE_DEHACKED undefined).
            let mut namebuf = [0u8; 9];
            let name = S_MUSIC_NAMES[idx].as_bytes();
            namebuf[0] = b'd';
            namebuf[1] = b'_';
            namebuf[2..2 + name.len().min(6)].copy_from_slice(&name[..name.len().min(6)]);
            let lumpnum = self.wads.get_num_for_name(&namebuf);
            self.s_music[idx].lumpnum = lumpnum;
        }
        let lumpnum = self.s_music[idx].lumpnum;
        // music->data = W_CacheLumpNum(lumpnum, PU_STATIC)
        self.wads.cache_lump_num(lumpnum, crate::w_wad::PU_STATIC);
        let len = self.wads.lump_length(lumpnum);
        let data = self.wads.lump_data(lumpnum).to_vec();
        // handle = I_RegisterSong(data, len) → **A mreg**
        let handle = self.i_register_song(&data);
        self.s_music[idx].handle = handle;
        self.s_music[idx].has_data = true;
        // I_PlaySong(handle, looping) → **A mplay**
        self.i_play_song(handle, looping);
        self.mus_playing = Some(idx);
    }

    /// `I_RegisterSong` (i_sound.c): the module's RegisterSong, or 0.
    pub fn i_register_song(&mut self, data: &[u8]) -> usize {
        let plat = crate::plat!(self);
        if self.music_module {
            plat.music_register_song(data)
        } else {
            0
        }
    }

    /// `I_PlaySong` (i_sound.c).
    pub fn i_play_song(&mut self, handle: usize, looping: bool) {
        let plat = crate::plat!(self);
        if self.music_module {
            plat.music_play_song(handle, looping);
        }
    }

    /// `S_StopMusic` (s_sound.c): resume-if-paused, stop, unregister,
    /// release the lump, clear the cache.
    pub fn s_stop_music(&mut self) {
        if let Some(idx) = self.mus_playing {
            if self.mus_paused {
                self.i_resume_song();
            }
            self.i_stop_song();
            self.i_unregister_song(self.s_music[idx].handle);
            self.wads.release_lump_num(self.s_music[idx].lumpnum);
            self.s_music[idx].has_data = false;
            self.mus_playing = None;
        }
    }

    /// `I_StopSong` (i_sound.c).
    pub fn i_stop_song(&mut self) {
        let plat = crate::plat!(self);
        if self.music_module {
            plat.music_stop_song();
        }
    }

    /// `I_UnRegisterSong` (i_sound.c).
    pub fn i_unregister_song(&mut self, handle: usize) {
        let plat = crate::plat!(self);
        if self.music_module {
            plat.music_unregister_song(handle);
        }
    }

    /// `S_PauseSound` (s_sound.c).
    pub fn s_pause_sound(&mut self) {
        if self.mus_playing.is_some() && !self.mus_paused {
            self.i_pause_song();
            self.mus_paused = true;
        }
    }

    /// `S_ResumeSound` (s_sound.c).
    pub fn s_resume_sound(&mut self) {
        if self.mus_playing.is_some() && self.mus_paused {
            self.i_resume_song();
            self.mus_paused = false;
        }
    }

    /// `I_PauseSong` / `I_ResumeSong` (i_sound.c).
    pub fn i_pause_song(&mut self) {
        let plat = crate::plat!(self);
        if self.music_module {
            plat.music_pause();
        }
    }

    pub fn i_resume_song(&mut self) {
        let plat = crate::plat!(self);
        if self.music_module {
            plat.music_resume();
        }
    }

    /// `S_UpdateSounds(listener)` (s_sound.c): `I_UpdateSound` then the
    /// channel loop — expire finished sounds, munge linked-sound volume, and
    /// re-place 3D sounds through `S_AdjustSoundParams`.
    pub fn s_update_sounds(&mut self) {
        self.i_update_sound();
        let listener = self.players[self.consoleplayer as usize].mo;
        for cnum in 0..SND_CHANNELS {
            let sfx = match self.channels[cnum].sfxinfo {
                Some(s) => s,
                None => continue,
            };
            let handle = self.channels[cnum].handle;
            // If the sound is finished, free the channel.
            if !self.i_sound_is_playing(handle) {
                self.s_stop_channel(cnum);
                continue;
            }
            let mut volume = self.snd_sfx_volume;
            let mut sep = NORM_SEP;
            // Munge the volume for a linked (looping) sound.
            if let Some(link) = S_SFX[sfx].2 {
                volume += S_SFX[link].4;
                if volume < 1 {
                    self.s_stop_channel(cnum);
                    continue;
                } else if volume > self.snd_sfx_volume {
                    volume = self.snd_sfx_volume;
                }
            }
            let origin = self.channels[cnum].origin;
            // If the source is not the viewer, calculate 3D effects.
            if origin != -1 && listener.map(|l| l as i32) != Some(origin) {
                let (vol, sp, audible) =
                    self.s_adjust_sound_params(listener.unwrap() as usize, origin as usize, volume);
                if !audible {
                    self.s_stop_channel(cnum);
                } else {
                    self.i_update_sound_params(handle, vol, sp);
                }
            }
        }
    }

    /// `S_StopChannel(cnum)` (s_sound.c): stop the sound if nothing else is
    /// playing it, then drop the reference and decrement `usefulness`.
    fn s_stop_channel(&mut self, cnum: usize) {
        let sfx = match self.channels[cnum].sfxinfo {
            Some(s) => s,
            None => return,
        };
        let handle = self.channels[cnum].handle;
        if self.i_sound_is_playing(handle) {
            self.i_stop_sound(handle);
        }
        // Check to see if other channels are playing the same sound.
        let mut shared = false;
        for i in 0..SND_CHANNELS {
            if cnum != i && self.channels[i].sfxinfo == Some(sfx) {
                shared = true;
                break;
            }
        }
        if !shared {
            self.s_sfx[sfx].usefulness -= 1;
            self.channels[cnum].sfxinfo = None;
        }
    }

    /// `S_StopSound(origin)` (s_sound.c): stop the first channel playing a
    /// sound from this origin.
    pub fn s_stop_sound(&mut self, origin: i32) {
        for i in 0..SND_CHANNELS {
            if self.channels[i].sfxinfo.is_some() && self.channels[i].origin == origin {
                self.s_stop_channel(i);
                break;
            }
        }
    }

    /// `S_GetChannel(origin, sfxinfo)` (s_sound.c): a free channel, else one
    /// playing this origin's sound, else one playing this sfx, else the
    /// least interesting sound; -1 when every channel outranks it.
    fn s_get_channel(&mut self, origin: i32, sfx: usize) -> i32 {
        let mut i = 0;
        while i < SND_CHANNELS && self.channels[i].sfxinfo.is_some() {
            i += 1;
        }
        if i == SND_CHANNELS {
            // No free channel: reuse one playing this origin's sound.
            let mut j = 0;
            while j < SND_CHANNELS {
                if origin != -1 && self.channels[j].origin == origin {
                    self.s_stop_channel(j);
                    i = j;
                    break;
                }
                j += 1;
            }
        }
        if i == SND_CHANNELS {
            // Still none: a channel already playing this sfx, else the
            // first whose priority does not outrank ours.
            let mut j = 0;
            while j < SND_CHANNELS && self.channels[j].sfxinfo != Some(sfx) {
                j += 1;
            }
            if j == SND_CHANNELS {
                let mut best = None;
                for k in 0..SND_CHANNELS {
                    if let Some(s) = self.channels[k].sfxinfo {
                        if S_SFX[s].1 >= S_SFX[sfx].1 {
                            best = Some(k);
                            break;
                        }
                    }
                }
                match best {
                    None => return -1,
                    Some(k) => {
                        i = k;
                        self.s_stop_channel(k);
                    }
                }
            } else {
                i = j;
            }
        }
        self.channels[i].sfxinfo = Some(sfx);
        self.channels[i].origin = origin;
        i as i32
    }

    /// `S_AdjustSoundParams(listener, source, &vol, &sep)` (s_sound.c):
    /// distance culling, then the stereo swing and the distance attenuation.
    fn s_adjust_sound_params(&mut self, listener: usize, source: usize, volume: i32) -> (i32, i32, bool) {
        let (lx, ly, langle) = {
            let l = &self.thinkers[listener];
            (l.x, l.y, l.angle)
        };
        let (sx, sy) = {
            let s = &self.thinkers[source];
            (s.x, s.y)
        };
        let adx = (lx - sx).abs();
        let ady = (ly - sy).abs();
        let approx_dist = adx + ady - (adx.min(ady) >> 1);
        // Out of hearing range: drop it.
        if self.gamemap != 8 && approx_dist > S_CLIPPING_DIST {
            return (volume, 0, false);
        }
        let mut angle = self.r_point_to_angle2(lx, ly, sx, sy);
        if (angle as i32) > langle {
            angle = angle.wrapping_sub(langle as u32);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(langle as u32));
        }
        angle >>= ANGLETOFINESHIFT;
        let mut sep = 128 - (fixed_mul(S_STEREO_SWING, finesine(angle as i32)) >> FRACBITS);
        let mut vol = volume;
        if approx_dist < S_CLOSE_DIST {
            vol = self.snd_sfx_volume;
        } else if self.gamemap == 8 {
            // Never go to 0 volume in ultimate doom.
            if vol > self.snd_sfx_volume - 15 {
                vol = self.snd_sfx_volume - 15;
            }
            vol = 15 + ((self.snd_sfx_volume - 15) * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS))
                / S_ATTENUATOR;
        } else {
            vol = (self.snd_sfx_volume * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS)) / S_ATTENUATOR;
        }
        (vol, sep, vol > 0)
    }

    /// `S_StartSound(origin, sfx_id)` (s_sound.c): the volume munge for a
    /// linked sound, the 3D placement, the channel search, the lump cache
    /// and finally `I_StartSound` (**A start**).
    pub fn s_start_sound(&mut self, origin: i32, sfx_id: i32) {
        let mut volume = self.snd_sfx_volume;
        if sfx_id < 1 || sfx_id >= NUMSFX {
            self.i_error(&format!("Bad sfx #: {sfx_id}"));
        }
        let sfx = sfx_id as usize;
        if let Some(link) = S_SFX[sfx].2 {
            volume += S_SFX[link].4;
            if volume < 1 {
                return;
            }
            if volume > self.snd_sfx_volume {
                volume = self.snd_sfx_volume;
            }
        }
        let mo = self.players[self.consoleplayer as usize].mo;
        let mut sep = NORM_SEP;
        if origin != -1 && mo.map(|m| m as i32) != Some(origin) {
            let (vol, sp, rc) = self.s_adjust_sound_params(mo.unwrap() as usize, origin as usize, volume);
            volume = vol;
            sep = sp;
            // A sound at the listener's own position is never off-centre.
            if self.thinkers[origin as usize].x == self.thinkers[mo.unwrap() as usize].x
                && self.thinkers[origin as usize].y == self.thinkers[mo.unwrap() as usize].y
            {
                sep = NORM_SEP;
            }
            if !rc {
                return;
            }
        } else {
            sep = NORM_SEP;
        }
        self.s_stop_sound(origin);
        let cnum = self.s_get_channel(origin, sfx);
        if cnum < 0 {
            return;
        }
        // Count it as a usefulness use, and cache it if not already cached.
        if self.s_sfx[sfx].usefulness < 0 {
            self.s_sfx[sfx].lumpnum = self.i_get_sfx_lump_num(sfx);
        }
        self.s_sfx[sfx].usefulness += 1;
        let handle = self.i_start_sound(sfx, cnum, volume, sep);
        self.channels[cnum as usize].handle = handle;
    }

    /// `I_GetSfxLumpNum(sfxinfo)` (i_sound.c): the module's lookup, which
    /// follows `link` and applies the `ds` prefix the harness was built with.
    pub fn i_get_sfx_lump_num(&mut self, sfx: usize) -> i32 {
        if !self.sound_module {
            return 0;
        }
        let mut name = S_SFX[sfx].0;
        if let Some(link) = S_SFX[sfx].2 {
            name = S_SFX[link].0;
        }
        let mut namebuf = [0u8; 9];
        if self.sfx_prefix {
            namebuf[0] = b'd';
            namebuf[1] = b's';
            let n = name.as_bytes();
            namebuf[2..2 + n.len().min(7)].copy_from_slice(&n[..n.len().min(7)]);
        } else {
            let n = name.as_bytes();
            namebuf[..n.len().min(8)].copy_from_slice(&n[..n.len().min(8)]);
        }
        self.wads.get_num_for_name(&namebuf) as i32
    }

    /// `I_StartSound(sfx, channel, vol, sep)` (i_sound.c): clamp, then the
    /// module's StartSound (**A start**).
    pub fn i_start_sound(&mut self, sfx: usize, channel: i32, mut vol: i32, mut sep: i32) -> i32 {
        if !self.sound_module {
            return 0;
        }
        Self::check_volume_separation(&mut vol, &mut sep);
        let dur = self.sfx_duration_ms(self.s_sfx[sfx].lumpnum);
        let plat = crate::plat!(self);
        plat.snd_start_sound(S_SFX[sfx].0, dur, channel, vol, sep)
    }

    /// `I_StopSound(channel)` / `I_SoundIsPlaying(channel)` (i_sound.c).
    pub fn i_stop_sound(&mut self, channel: i32) {
        let plat = crate::plat!(self);
        if self.sound_module {
            plat.snd_stop_sound(channel);
        }
    }

    pub fn i_sound_is_playing(&mut self, channel: i32) -> bool {
        let plat = crate::plat!(self);
        if self.sound_module {
            plat.snd_sound_is_playing(channel)
        } else {
            false
        }
    }

    /// `I_UpdateSoundParams(channel, vol, sep)` (i_sound.c).
    pub fn i_update_sound_params(&mut self, channel: i32, mut vol: i32, mut sep: i32) {
        if !self.sound_module {
            return;
        }
        Self::check_volume_separation(&mut vol, &mut sep);
        let plat = crate::plat!(self);
        plat.snd_update_sound_params(channel, vol, sep);
    }

    /// `CheckVolumeSeparation` (i_sound.c).
    fn check_volume_separation(vol: &mut i32, sep: &mut i32) {
        if *sep < 0 {
            *sep = 0;
        }
        if *sep > 254 {
            *sep = 254;
        }
        if *vol < 0 {
            *vol = 0;
        }
        if *vol > 127 {
            *vol = 127;
        }
    }

    /// `sfx_duration_ms` (harness.c): the DMX header's sample count times
    /// 1000 over its sample rate; 0 when the lump is not a DMX sound.
    fn sfx_duration_ms(&mut self, lumpnum: i32) -> i64 {
        if lumpnum < 0 {
            return 0;
        }
        let lump = lumpnum as usize;
        let len = self.wads.lump_length(lump);
        if len < 8 {
            return 0;
        }
        self.wads.cache_lump_num(lump, crate::w_wad::PU_CACHE);
        let data = self.wads.lump_data(lump);
        if data[0] == 3 && data[1] == 0 {
            let rate = (data[2] as u32) | ((data[3] as u32) << 8);
            let count = (data[4] as u32)
                | ((data[5] as u32) << 8)
                | ((data[6] as u32) << 16)
                | ((data[7] as u32) << 24);
            if rate != 0 {
                return ((count as u64) * 1000 / (rate as u64)) as i64;
            }
        }
        0
    }

    /// `I_UpdateSound` (i_sound.c).
    pub fn i_update_sound(&mut self) {
        let plat = crate::plat!(self);
        if self.sound_module {
            plat.snd_update();
        }
        if self.music_module {
            plat.music_poll();
        }
    }

    /// `S_Shutdown` (s_sound.c): only reached from I_Error; both platform
    /// calls are silent under the harness.
    pub fn s_shutdown(&mut self) {
        let plat = crate::plat!(self);
        if self.sound_module {
            plat.snd_shutdown();
        }
        if self.music_module {
            plat.music_shutdown();
        }
        // I_ShutdownMusic is empty in the C.
    }
}