//! The Doom engine, ported from doomgeneric (ref/doomgeneric).
//!
//! Safe Rust only, no dependencies outside this workspace, no C.
//! The engine talks to the outside world only through [`Platform`],
//! the Rust form of doomgeneric's `DG_*` functions plus its sound and
//! music modules (see ref/HARNESS.md).
#![forbid(unsafe_code)]

pub mod argv;
pub mod engine;
pub mod game;
pub mod hu;
pub mod info;
pub mod menu;
pub mod sound;
pub mod stubs;
pub mod timing;
pub mod video;

pub mod m_fixed;
pub mod m_random;
pub mod p_map;
pub mod p_maputl;
pub mod p_mobj;
pub mod p_setup;
pub mod p_user;
pub mod p_enemy;
pub mod p_inter;
pub mod p_pspr;
pub mod p_sight;
pub mod r_main;
pub mod tables;
pub mod tables_math;
pub mod w_wad;

/// Width and height of the frame buffer, as doomgeneric's defaults.
pub const RESX: usize = 640;
pub const RESY: usize = 400;

/// What the engine needs from the machine it runs on.
/// The headless test runner and the playable app each implement it.
///
/// This is doomgeneric's `DG_*` surface plus the two module structs the
/// engine reaches through `i_sound.c` (`sound_module`, `music_module`).
/// At the title screen only a handful of these are ever called; the rest
/// exist so the engine matches doomgeneric's call surface exactly.
pub trait Platform {
    /// `DG_DrawFrame`: `pixels` is RESX*RESY 0x00RRGGBB values.
    fn draw_frame(&mut self, pixels: &[u32]);
    /// `DG_SleepMs`.
    fn sleep_ms(&mut self, ms: u32);
    /// `DG_GetTicksMs`.
    fn ticks_ms(&mut self) -> u32;
    /// `DG_GetKey`: the next key event, `(pressed, doom key code)`.
    fn get_key(&mut self) -> Option<(bool, u8)>;
    /// `DG_SetWindowTitle`.
    fn set_window_title(&mut self, title: &str);

    // ---- sound_module_t (harness Snd_*) ----

    /// `Snd_Init(use_sfx_prefix)`.
    fn snd_init(&mut self, use_sfx_prefix: bool) -> bool;
    /// `Snd_Shutdown`.
    fn snd_shutdown(&mut self);
    /// `Snd_GetSfxLumpNum`: lump number for a sfx name (`ds`-prefixed or not).
    fn snd_get_sfx_lump_num(&mut self, sfx_name: &str, prefix: bool) -> i32;
    /// `Snd_Update`.
    fn snd_update(&mut self);
    /// `Snd_UpdateSoundParams`.
    fn snd_update_sound_params(&mut self, channel: i32, vol: i32, sep: i32);
    /// `Snd_StartSound`: returns the channel it settled on.
    /// `lumpnum` lets the runner compute the DMX duration like the harness.
    fn snd_start_sound(&mut self, sfx_name: &str, lumpnum: i32, channel: i32, vol: i32, sep: i32) -> i32;
    /// `Snd_StopSound`.
    fn snd_stop_sound(&mut self, channel: i32);
    /// `Snd_SoundIsPlaying`.
    fn snd_sound_is_playing(&mut self, channel: i32) -> bool;
    /// `Snd_CacheSounds`.
    fn snd_cache_sounds(&mut self, num_sounds: i32);

    // ---- music_module_t (harness Mus_*) ----

    /// `Mus_Init`.
    fn music_init(&mut self);
    /// `Mus_Shutdown`.
    fn music_shutdown(&mut self);
    /// `Mus_SetMusicVolume`.
    fn music_set_volume(&mut self, volume: i32);
    /// `Mus_Pause`.
    fn music_pause(&mut self);
    /// `Mus_Resume`.
    fn music_resume(&mut self);
    /// `Mus_RegisterSong`: the song's raw bytes; returns an opaque handle id.
    fn music_register_song(&mut self, data: &[u8]) -> usize;
    /// `Mus_UnRegisterSong`.
    fn music_unregister_song(&mut self, handle: usize);
    /// `Mus_PlaySong`.
    fn music_play_song(&mut self, handle: usize, looping: bool);
    /// `Mus_StopSong`.
    fn music_stop_song(&mut self);
    /// `Mus_MusicIsPlaying`.
    fn music_is_playing(&mut self) -> bool;
    /// `Mus_Poll`.
    fn music_poll(&mut self);
}