//! Thing/state lookup tables (info.c), generated from the C reference by
//! `scripts/gen_info.py`. Pure data: `STATES` and `MOBJINFO`. Action
//! function pointers become [`Action`] ids dispatched by the caller.

#![allow(dead_code)]

/// `spritenum_t` (info.h).
pub type SpriteNum = u16;
pub const NUMSPRITES: usize = 138;

/// `statenum_t` (info.h): index into [`STATES`].
pub type StateNum = u16;
pub const NUMSTATES: usize = 967;

/// `mobjtype_t` (info.h): index into [`MOBJINFO`].
pub type MobjType = u16;
pub const NUMMOBJTYPES: usize = 137;

/// `sfxenum_t` (sounds.h): index into the sfx table.
pub type SfxId = u16;
pub const NUMSFXINFO: usize = 109;

/// The distinct `state_t.action` function pointers in info.c.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    A_BFGSpray,
    A_BFGsound,
    A_BabyMetal,
    A_BossDeath,
    A_BrainAwake,
    A_BrainDie,
    A_BrainExplode,
    A_BrainPain,
    A_BrainScream,
    A_BrainSpit,
    A_BruisAttack,
    A_BspiAttack,
    A_CPosAttack,
    A_CPosRefire,
    A_Chase,
    A_CheckReload,
    A_CloseShotgun2,
    A_CyberAttack,
    A_Explode,
    A_FaceTarget,
    A_Fall,
    A_FatAttack1,
    A_FatAttack2,
    A_FatAttack3,
    A_FatRaise,
    A_Fire,
    A_FireBFG,
    A_FireCGun,
    A_FireCrackle,
    A_FireMissile,
    A_FirePistol,
    A_FirePlasma,
    A_FireShotgun,
    A_FireShotgun2,
    A_GunFlash,
    A_HeadAttack,
    A_Hoof,
    A_KeenDie,
    A_Light0,
    A_Light1,
    A_Light2,
    A_LoadShotgun2,
    A_Look,
    A_Lower,
    A_Metal,
    A_OpenShotgun2,
    A_Pain,
    A_PainAttack,
    A_PainDie,
    A_PlayerScream,
    A_PosAttack,
    A_Punch,
    A_Raise,
    A_ReFire,
    A_SPosAttack,
    A_SargAttack,
    A_Saw,
    A_Scream,
    A_SkelFist,
    A_SkelMissile,
    A_SkelWhoosh,
    A_SkullAttack,
    A_SpawnFly,
    A_SpawnSound,
    A_SpidRefire,
    A_StartFire,
    A_Tracer,
    A_TroopAttack,
    A_VileAttack,
    A_VileChase,
    A_VileStart,
    A_VileTarget,
    A_WeaponReady,
    A_XScream,
    NULL,
}

impl Action {
    pub fn from_name(n: &str) -> Action {
        match n {
            "A_BFGSpray" => Action::A_BFGSpray,
            "A_BFGsound" => Action::A_BFGsound,
            "A_BabyMetal" => Action::A_BabyMetal,
            "A_BossDeath" => Action::A_BossDeath,
            "A_BrainAwake" => Action::A_BrainAwake,
            "A_BrainDie" => Action::A_BrainDie,
            "A_BrainExplode" => Action::A_BrainExplode,
            "A_BrainPain" => Action::A_BrainPain,
            "A_BrainScream" => Action::A_BrainScream,
            "A_BrainSpit" => Action::A_BrainSpit,
            "A_BruisAttack" => Action::A_BruisAttack,
            "A_BspiAttack" => Action::A_BspiAttack,
            "A_CPosAttack" => Action::A_CPosAttack,
            "A_CPosRefire" => Action::A_CPosRefire,
            "A_Chase" => Action::A_Chase,
            "A_CheckReload" => Action::A_CheckReload,
            "A_CloseShotgun2" => Action::A_CloseShotgun2,
            "A_CyberAttack" => Action::A_CyberAttack,
            "A_Explode" => Action::A_Explode,
            "A_FaceTarget" => Action::A_FaceTarget,
            "A_Fall" => Action::A_Fall,
            "A_FatAttack1" => Action::A_FatAttack1,
            "A_FatAttack2" => Action::A_FatAttack2,
            "A_FatAttack3" => Action::A_FatAttack3,
            "A_FatRaise" => Action::A_FatRaise,
            "A_Fire" => Action::A_Fire,
            "A_FireBFG" => Action::A_FireBFG,
            "A_FireCGun" => Action::A_FireCGun,
            "A_FireCrackle" => Action::A_FireCrackle,
            "A_FireMissile" => Action::A_FireMissile,
            "A_FirePistol" => Action::A_FirePistol,
            "A_FirePlasma" => Action::A_FirePlasma,
            "A_FireShotgun" => Action::A_FireShotgun,
            "A_FireShotgun2" => Action::A_FireShotgun2,
            "A_GunFlash" => Action::A_GunFlash,
            "A_HeadAttack" => Action::A_HeadAttack,
            "A_Hoof" => Action::A_Hoof,
            "A_KeenDie" => Action::A_KeenDie,
            "A_Light0" => Action::A_Light0,
            "A_Light1" => Action::A_Light1,
            "A_Light2" => Action::A_Light2,
            "A_LoadShotgun2" => Action::A_LoadShotgun2,
            "A_Look" => Action::A_Look,
            "A_Lower" => Action::A_Lower,
            "A_Metal" => Action::A_Metal,
            "A_OpenShotgun2" => Action::A_OpenShotgun2,
            "A_Pain" => Action::A_Pain,
            "A_PainAttack" => Action::A_PainAttack,
            "A_PainDie" => Action::A_PainDie,
            "A_PlayerScream" => Action::A_PlayerScream,
            "A_PosAttack" => Action::A_PosAttack,
            "A_Punch" => Action::A_Punch,
            "A_Raise" => Action::A_Raise,
            "A_ReFire" => Action::A_ReFire,
            "A_SPosAttack" => Action::A_SPosAttack,
            "A_SargAttack" => Action::A_SargAttack,
            "A_Saw" => Action::A_Saw,
            "A_Scream" => Action::A_Scream,
            "A_SkelFist" => Action::A_SkelFist,
            "A_SkelMissile" => Action::A_SkelMissile,
            "A_SkelWhoosh" => Action::A_SkelWhoosh,
            "A_SkullAttack" => Action::A_SkullAttack,
            "A_SpawnFly" => Action::A_SpawnFly,
            "A_SpawnSound" => Action::A_SpawnSound,
            "A_SpidRefire" => Action::A_SpidRefire,
            "A_StartFire" => Action::A_StartFire,
            "A_Tracer" => Action::A_Tracer,
            "A_TroopAttack" => Action::A_TroopAttack,
            "A_VileAttack" => Action::A_VileAttack,
            "A_VileChase" => Action::A_VileChase,
            "A_VileStart" => Action::A_VileStart,
            "A_VileTarget" => Action::A_VileTarget,
            "A_WeaponReady" => Action::A_WeaponReady,
            "A_XScream" => Action::A_XScream,
            "NULL" => Action::NULL,
            _ => panic!("unknown action {n}"),
        }
    }
}

/// `state_t` (info.h).
#[derive(Clone, Copy)]
pub struct State {
    pub sprite: SpriteNum,
    pub frame: i32,
    pub tics: i32,
    pub action: Action,
    pub nextstate: StateNum,
    pub misc1: i32,
    pub misc2: i32,
}

/// `states[NUMSTATES]` (info.c).
pub const STATES: [State; NUMSTATES] = [
    State { sprite: 0, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 4, tics: 0, action: Action::A_Light0, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 2, frame: 0, tics: 1, action: Action::A_WeaponReady, nextstate: 2, misc1: 0, misc2: 0 },
    State { sprite: 2, frame: 0, tics: 1, action: Action::A_Lower, nextstate: 3, misc1: 0, misc2: 0 },
    State { sprite: 2, frame: 0, tics: 1, action: Action::A_Raise, nextstate: 4, misc1: 0, misc2: 0 },
    State { sprite: 2, frame: 1, tics: 4, action: Action::NULL, nextstate: 6, misc1: 0, misc2: 0 },
    State { sprite: 2, frame: 2, tics: 4, action: Action::A_Punch, nextstate: 7, misc1: 0, misc2: 0 },
    State { sprite: 2, frame: 3, tics: 5, action: Action::NULL, nextstate: 8, misc1: 0, misc2: 0 },
    State { sprite: 2, frame: 2, tics: 4, action: Action::NULL, nextstate: 9, misc1: 0, misc2: 0 },
    State { sprite: 2, frame: 1, tics: 5, action: Action::A_ReFire, nextstate: 2, misc1: 0, misc2: 0 },
    State { sprite: 3, frame: 0, tics: 1, action: Action::A_WeaponReady, nextstate: 10, misc1: 0, misc2: 0 },
    State { sprite: 3, frame: 0, tics: 1, action: Action::A_Lower, nextstate: 11, misc1: 0, misc2: 0 },
    State { sprite: 3, frame: 0, tics: 1, action: Action::A_Raise, nextstate: 12, misc1: 0, misc2: 0 },
    State { sprite: 3, frame: 0, tics: 4, action: Action::NULL, nextstate: 14, misc1: 0, misc2: 0 },
    State { sprite: 3, frame: 1, tics: 6, action: Action::A_FirePistol, nextstate: 15, misc1: 0, misc2: 0 },
    State { sprite: 3, frame: 2, tics: 4, action: Action::NULL, nextstate: 16, misc1: 0, misc2: 0 },
    State { sprite: 3, frame: 1, tics: 5, action: Action::A_ReFire, nextstate: 10, misc1: 0, misc2: 0 },
    State { sprite: 4, frame: 32768, tics: 7, action: Action::A_Light1, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 0, tics: 1, action: Action::A_WeaponReady, nextstate: 18, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 0, tics: 1, action: Action::A_Lower, nextstate: 19, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 0, tics: 1, action: Action::A_Raise, nextstate: 20, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 0, tics: 3, action: Action::NULL, nextstate: 22, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 0, tics: 7, action: Action::A_FireShotgun, nextstate: 23, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 1, tics: 5, action: Action::NULL, nextstate: 24, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 2, tics: 5, action: Action::NULL, nextstate: 25, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 3, tics: 4, action: Action::NULL, nextstate: 26, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 2, tics: 5, action: Action::NULL, nextstate: 27, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 1, tics: 5, action: Action::NULL, nextstate: 28, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 0, tics: 3, action: Action::NULL, nextstate: 29, misc1: 0, misc2: 0 },
    State { sprite: 1, frame: 0, tics: 7, action: Action::A_ReFire, nextstate: 18, misc1: 0, misc2: 0 },
    State { sprite: 5, frame: 32768, tics: 4, action: Action::A_Light1, nextstate: 31, misc1: 0, misc2: 0 },
    State { sprite: 5, frame: 32769, tics: 3, action: Action::A_Light2, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 0, tics: 1, action: Action::A_WeaponReady, nextstate: 32, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 0, tics: 1, action: Action::A_Lower, nextstate: 33, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 0, tics: 1, action: Action::A_Raise, nextstate: 34, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 0, tics: 3, action: Action::NULL, nextstate: 36, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 0, tics: 7, action: Action::A_FireShotgun2, nextstate: 37, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 1, tics: 7, action: Action::NULL, nextstate: 38, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 2, tics: 7, action: Action::A_CheckReload, nextstate: 39, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 3, tics: 7, action: Action::A_OpenShotgun2, nextstate: 40, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 4, tics: 7, action: Action::NULL, nextstate: 41, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 5, tics: 7, action: Action::A_LoadShotgun2, nextstate: 42, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 6, tics: 6, action: Action::NULL, nextstate: 43, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 7, tics: 6, action: Action::A_CloseShotgun2, nextstate: 44, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 0, tics: 5, action: Action::A_ReFire, nextstate: 32, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 1, tics: 7, action: Action::NULL, nextstate: 46, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 0, tics: 3, action: Action::NULL, nextstate: 33, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 32776, tics: 5, action: Action::A_Light1, nextstate: 48, misc1: 0, misc2: 0 },
    State { sprite: 6, frame: 32777, tics: 4, action: Action::A_Light2, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 7, frame: 0, tics: 1, action: Action::A_WeaponReady, nextstate: 49, misc1: 0, misc2: 0 },
    State { sprite: 7, frame: 0, tics: 1, action: Action::A_Lower, nextstate: 50, misc1: 0, misc2: 0 },
    State { sprite: 7, frame: 0, tics: 1, action: Action::A_Raise, nextstate: 51, misc1: 0, misc2: 0 },
    State { sprite: 7, frame: 0, tics: 4, action: Action::A_FireCGun, nextstate: 53, misc1: 0, misc2: 0 },
    State { sprite: 7, frame: 1, tics: 4, action: Action::A_FireCGun, nextstate: 54, misc1: 0, misc2: 0 },
    State { sprite: 7, frame: 1, tics: 0, action: Action::A_ReFire, nextstate: 49, misc1: 0, misc2: 0 },
    State { sprite: 8, frame: 32768, tics: 5, action: Action::A_Light1, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 8, frame: 32769, tics: 5, action: Action::A_Light2, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 9, frame: 0, tics: 1, action: Action::A_WeaponReady, nextstate: 57, misc1: 0, misc2: 0 },
    State { sprite: 9, frame: 0, tics: 1, action: Action::A_Lower, nextstate: 58, misc1: 0, misc2: 0 },
    State { sprite: 9, frame: 0, tics: 1, action: Action::A_Raise, nextstate: 59, misc1: 0, misc2: 0 },
    State { sprite: 9, frame: 1, tics: 8, action: Action::A_GunFlash, nextstate: 61, misc1: 0, misc2: 0 },
    State { sprite: 9, frame: 1, tics: 12, action: Action::A_FireMissile, nextstate: 62, misc1: 0, misc2: 0 },
    State { sprite: 9, frame: 1, tics: 0, action: Action::A_ReFire, nextstate: 57, misc1: 0, misc2: 0 },
    State { sprite: 10, frame: 32768, tics: 3, action: Action::A_Light1, nextstate: 64, misc1: 0, misc2: 0 },
    State { sprite: 10, frame: 32769, tics: 4, action: Action::NULL, nextstate: 65, misc1: 0, misc2: 0 },
    State { sprite: 10, frame: 32770, tics: 4, action: Action::A_Light2, nextstate: 66, misc1: 0, misc2: 0 },
    State { sprite: 10, frame: 32771, tics: 4, action: Action::A_Light2, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 11, frame: 2, tics: 4, action: Action::A_WeaponReady, nextstate: 68, misc1: 0, misc2: 0 },
    State { sprite: 11, frame: 3, tics: 4, action: Action::A_WeaponReady, nextstate: 67, misc1: 0, misc2: 0 },
    State { sprite: 11, frame: 2, tics: 1, action: Action::A_Lower, nextstate: 69, misc1: 0, misc2: 0 },
    State { sprite: 11, frame: 2, tics: 1, action: Action::A_Raise, nextstate: 70, misc1: 0, misc2: 0 },
    State { sprite: 11, frame: 0, tics: 4, action: Action::A_Saw, nextstate: 72, misc1: 0, misc2: 0 },
    State { sprite: 11, frame: 1, tics: 4, action: Action::A_Saw, nextstate: 73, misc1: 0, misc2: 0 },
    State { sprite: 11, frame: 1, tics: 0, action: Action::A_ReFire, nextstate: 67, misc1: 0, misc2: 0 },
    State { sprite: 12, frame: 0, tics: 1, action: Action::A_WeaponReady, nextstate: 74, misc1: 0, misc2: 0 },
    State { sprite: 12, frame: 0, tics: 1, action: Action::A_Lower, nextstate: 75, misc1: 0, misc2: 0 },
    State { sprite: 12, frame: 0, tics: 1, action: Action::A_Raise, nextstate: 76, misc1: 0, misc2: 0 },
    State { sprite: 12, frame: 0, tics: 3, action: Action::A_FirePlasma, nextstate: 78, misc1: 0, misc2: 0 },
    State { sprite: 12, frame: 1, tics: 20, action: Action::A_ReFire, nextstate: 74, misc1: 0, misc2: 0 },
    State { sprite: 13, frame: 32768, tics: 4, action: Action::A_Light1, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 13, frame: 32769, tics: 4, action: Action::A_Light1, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 14, frame: 0, tics: 1, action: Action::A_WeaponReady, nextstate: 81, misc1: 0, misc2: 0 },
    State { sprite: 14, frame: 0, tics: 1, action: Action::A_Lower, nextstate: 82, misc1: 0, misc2: 0 },
    State { sprite: 14, frame: 0, tics: 1, action: Action::A_Raise, nextstate: 83, misc1: 0, misc2: 0 },
    State { sprite: 14, frame: 0, tics: 20, action: Action::A_BFGsound, nextstate: 85, misc1: 0, misc2: 0 },
    State { sprite: 14, frame: 1, tics: 10, action: Action::A_GunFlash, nextstate: 86, misc1: 0, misc2: 0 },
    State { sprite: 14, frame: 1, tics: 10, action: Action::A_FireBFG, nextstate: 87, misc1: 0, misc2: 0 },
    State { sprite: 14, frame: 1, tics: 20, action: Action::A_ReFire, nextstate: 81, misc1: 0, misc2: 0 },
    State { sprite: 15, frame: 32768, tics: 11, action: Action::A_Light1, nextstate: 89, misc1: 0, misc2: 0 },
    State { sprite: 15, frame: 32769, tics: 6, action: Action::A_Light2, nextstate: 1, misc1: 0, misc2: 0 },
    State { sprite: 16, frame: 2, tics: 8, action: Action::NULL, nextstate: 91, misc1: 0, misc2: 0 },
    State { sprite: 16, frame: 1, tics: 8, action: Action::NULL, nextstate: 92, misc1: 0, misc2: 0 },
    State { sprite: 16, frame: 0, tics: 8, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 32768, tics: 4, action: Action::NULL, nextstate: 94, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 1, tics: 4, action: Action::NULL, nextstate: 95, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 2, tics: 4, action: Action::NULL, nextstate: 96, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 3, tics: 4, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 18, frame: 32768, tics: 4, action: Action::NULL, nextstate: 98, misc1: 0, misc2: 0 },
    State { sprite: 18, frame: 32769, tics: 4, action: Action::NULL, nextstate: 97, misc1: 0, misc2: 0 },
    State { sprite: 18, frame: 32770, tics: 6, action: Action::NULL, nextstate: 100, misc1: 0, misc2: 0 },
    State { sprite: 18, frame: 32771, tics: 6, action: Action::NULL, nextstate: 101, misc1: 0, misc2: 0 },
    State { sprite: 18, frame: 32772, tics: 6, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 19, frame: 32768, tics: 4, action: Action::NULL, nextstate: 103, misc1: 0, misc2: 0 },
    State { sprite: 19, frame: 32769, tics: 4, action: Action::NULL, nextstate: 102, misc1: 0, misc2: 0 },
    State { sprite: 19, frame: 32770, tics: 6, action: Action::NULL, nextstate: 105, misc1: 0, misc2: 0 },
    State { sprite: 19, frame: 32771, tics: 6, action: Action::NULL, nextstate: 106, misc1: 0, misc2: 0 },
    State { sprite: 19, frame: 32772, tics: 6, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 20, frame: 32768, tics: 6, action: Action::NULL, nextstate: 108, misc1: 0, misc2: 0 },
    State { sprite: 20, frame: 32769, tics: 6, action: Action::NULL, nextstate: 107, misc1: 0, misc2: 0 },
    State { sprite: 21, frame: 32768, tics: 4, action: Action::NULL, nextstate: 110, misc1: 0, misc2: 0 },
    State { sprite: 21, frame: 32769, tics: 4, action: Action::NULL, nextstate: 111, misc1: 0, misc2: 0 },
    State { sprite: 21, frame: 32770, tics: 4, action: Action::NULL, nextstate: 112, misc1: 0, misc2: 0 },
    State { sprite: 21, frame: 32771, tics: 4, action: Action::NULL, nextstate: 113, misc1: 0, misc2: 0 },
    State { sprite: 21, frame: 32772, tics: 4, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32768, tics: 1, action: Action::NULL, nextstate: 114, misc1: 0, misc2: 0 },
    State { sprite: 23, frame: 32768, tics: 4, action: Action::NULL, nextstate: 116, misc1: 0, misc2: 0 },
    State { sprite: 23, frame: 32769, tics: 4, action: Action::NULL, nextstate: 115, misc1: 0, misc2: 0 },
    State { sprite: 24, frame: 32768, tics: 8, action: Action::NULL, nextstate: 118, misc1: 0, misc2: 0 },
    State { sprite: 24, frame: 32769, tics: 8, action: Action::NULL, nextstate: 119, misc1: 0, misc2: 0 },
    State { sprite: 24, frame: 32770, tics: 8, action: Action::A_BFGSpray, nextstate: 120, misc1: 0, misc2: 0 },
    State { sprite: 24, frame: 32771, tics: 8, action: Action::NULL, nextstate: 121, misc1: 0, misc2: 0 },
    State { sprite: 24, frame: 32772, tics: 8, action: Action::NULL, nextstate: 122, misc1: 0, misc2: 0 },
    State { sprite: 24, frame: 32773, tics: 8, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 25, frame: 32768, tics: 8, action: Action::NULL, nextstate: 124, misc1: 0, misc2: 0 },
    State { sprite: 25, frame: 32769, tics: 8, action: Action::NULL, nextstate: 125, misc1: 0, misc2: 0 },
    State { sprite: 25, frame: 32770, tics: 8, action: Action::NULL, nextstate: 126, misc1: 0, misc2: 0 },
    State { sprite: 25, frame: 32771, tics: 8, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32769, tics: 8, action: Action::A_Explode, nextstate: 128, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32770, tics: 6, action: Action::NULL, nextstate: 129, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32771, tics: 4, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32768, tics: 6, action: Action::NULL, nextstate: 131, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32769, tics: 6, action: Action::NULL, nextstate: 132, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32768, tics: 6, action: Action::NULL, nextstate: 133, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32769, tics: 6, action: Action::NULL, nextstate: 134, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32770, tics: 6, action: Action::NULL, nextstate: 135, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32771, tics: 6, action: Action::NULL, nextstate: 136, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32772, tics: 6, action: Action::NULL, nextstate: 137, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32773, tics: 6, action: Action::NULL, nextstate: 138, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32774, tics: 6, action: Action::NULL, nextstate: 139, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32775, tics: 6, action: Action::NULL, nextstate: 140, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32776, tics: 6, action: Action::NULL, nextstate: 141, misc1: 0, misc2: 0 },
    State { sprite: 26, frame: 32777, tics: 6, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 27, frame: 32768, tics: 6, action: Action::NULL, nextstate: 143, misc1: 0, misc2: 0 },
    State { sprite: 27, frame: 32769, tics: 6, action: Action::NULL, nextstate: 144, misc1: 0, misc2: 0 },
    State { sprite: 27, frame: 32768, tics: 6, action: Action::NULL, nextstate: 145, misc1: 0, misc2: 0 },
    State { sprite: 27, frame: 32769, tics: 6, action: Action::NULL, nextstate: 146, misc1: 0, misc2: 0 },
    State { sprite: 27, frame: 32770, tics: 6, action: Action::NULL, nextstate: 147, misc1: 0, misc2: 0 },
    State { sprite: 27, frame: 32771, tics: 6, action: Action::NULL, nextstate: 148, misc1: 0, misc2: 0 },
    State { sprite: 27, frame: 32772, tics: 6, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 0, tics: 4, action: Action::NULL, nextstate: 151, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 1, tics: 4, action: Action::NULL, nextstate: 152, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 2, tics: 4, action: Action::NULL, nextstate: 153, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 3, tics: 4, action: Action::NULL, nextstate: 150, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 4, tics: 12, action: Action::NULL, nextstate: 149, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 32773, tics: 6, action: Action::NULL, nextstate: 154, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 6, tics: 4, action: Action::NULL, nextstate: 157, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 6, tics: 4, action: Action::A_Pain, nextstate: 149, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 7, tics: 10, action: Action::NULL, nextstate: 159, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 8, tics: 10, action: Action::A_PlayerScream, nextstate: 160, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 9, tics: 10, action: Action::A_Fall, nextstate: 161, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 10, tics: 10, action: Action::NULL, nextstate: 162, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 11, tics: 10, action: Action::NULL, nextstate: 163, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 12, tics: 10, action: Action::NULL, nextstate: 164, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 13, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 14, tics: 5, action: Action::NULL, nextstate: 166, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 15, tics: 5, action: Action::A_XScream, nextstate: 167, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 16, tics: 5, action: Action::A_Fall, nextstate: 168, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 17, tics: 5, action: Action::NULL, nextstate: 169, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 18, tics: 5, action: Action::NULL, nextstate: 170, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 19, tics: 5, action: Action::NULL, nextstate: 171, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 20, tics: 5, action: Action::NULL, nextstate: 172, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 21, tics: 5, action: Action::NULL, nextstate: 173, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 22, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 0, tics: 10, action: Action::A_Look, nextstate: 175, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 1, tics: 10, action: Action::A_Look, nextstate: 174, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 0, tics: 4, action: Action::A_Chase, nextstate: 177, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 0, tics: 4, action: Action::A_Chase, nextstate: 178, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 1, tics: 4, action: Action::A_Chase, nextstate: 179, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 1, tics: 4, action: Action::A_Chase, nextstate: 180, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 2, tics: 4, action: Action::A_Chase, nextstate: 181, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 2, tics: 4, action: Action::A_Chase, nextstate: 182, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 3, tics: 4, action: Action::A_Chase, nextstate: 183, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 3, tics: 4, action: Action::A_Chase, nextstate: 176, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 4, tics: 10, action: Action::A_FaceTarget, nextstate: 185, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 5, tics: 8, action: Action::A_PosAttack, nextstate: 186, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 4, tics: 8, action: Action::NULL, nextstate: 176, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 6, tics: 3, action: Action::NULL, nextstate: 188, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 6, tics: 3, action: Action::A_Pain, nextstate: 176, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 7, tics: 5, action: Action::NULL, nextstate: 190, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 8, tics: 5, action: Action::A_Scream, nextstate: 191, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 9, tics: 5, action: Action::A_Fall, nextstate: 192, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 10, tics: 5, action: Action::NULL, nextstate: 193, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 11, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 12, tics: 5, action: Action::NULL, nextstate: 195, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 13, tics: 5, action: Action::A_XScream, nextstate: 196, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 14, tics: 5, action: Action::A_Fall, nextstate: 197, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 15, tics: 5, action: Action::NULL, nextstate: 198, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 16, tics: 5, action: Action::NULL, nextstate: 199, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 17, tics: 5, action: Action::NULL, nextstate: 200, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 18, tics: 5, action: Action::NULL, nextstate: 201, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 19, tics: 5, action: Action::NULL, nextstate: 202, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 20, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 10, tics: 5, action: Action::NULL, nextstate: 204, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 9, tics: 5, action: Action::NULL, nextstate: 205, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 8, tics: 5, action: Action::NULL, nextstate: 206, misc1: 0, misc2: 0 },
    State { sprite: 29, frame: 7, tics: 5, action: Action::NULL, nextstate: 176, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 0, tics: 10, action: Action::A_Look, nextstate: 208, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 1, tics: 10, action: Action::A_Look, nextstate: 207, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 210, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 211, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 212, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 213, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 214, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 215, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 216, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 209, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 4, tics: 10, action: Action::A_FaceTarget, nextstate: 218, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 32773, tics: 10, action: Action::A_SPosAttack, nextstate: 219, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 4, tics: 10, action: Action::NULL, nextstate: 209, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 6, tics: 3, action: Action::NULL, nextstate: 221, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 6, tics: 3, action: Action::A_Pain, nextstate: 209, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 7, tics: 5, action: Action::NULL, nextstate: 223, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 8, tics: 5, action: Action::A_Scream, nextstate: 224, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 9, tics: 5, action: Action::A_Fall, nextstate: 225, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 10, tics: 5, action: Action::NULL, nextstate: 226, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 11, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 12, tics: 5, action: Action::NULL, nextstate: 228, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 13, tics: 5, action: Action::A_XScream, nextstate: 229, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 14, tics: 5, action: Action::A_Fall, nextstate: 230, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 15, tics: 5, action: Action::NULL, nextstate: 231, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 16, tics: 5, action: Action::NULL, nextstate: 232, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 17, tics: 5, action: Action::NULL, nextstate: 233, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 18, tics: 5, action: Action::NULL, nextstate: 234, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 19, tics: 5, action: Action::NULL, nextstate: 235, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 20, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 11, tics: 5, action: Action::NULL, nextstate: 237, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 10, tics: 5, action: Action::NULL, nextstate: 238, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 9, tics: 5, action: Action::NULL, nextstate: 239, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 8, tics: 5, action: Action::NULL, nextstate: 240, misc1: 0, misc2: 0 },
    State { sprite: 30, frame: 7, tics: 5, action: Action::NULL, nextstate: 209, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 0, tics: 10, action: Action::A_Look, nextstate: 242, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 1, tics: 10, action: Action::A_Look, nextstate: 241, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 0, tics: 2, action: Action::A_VileChase, nextstate: 244, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 0, tics: 2, action: Action::A_VileChase, nextstate: 245, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 1, tics: 2, action: Action::A_VileChase, nextstate: 246, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 1, tics: 2, action: Action::A_VileChase, nextstate: 247, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 2, tics: 2, action: Action::A_VileChase, nextstate: 248, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 2, tics: 2, action: Action::A_VileChase, nextstate: 249, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 3, tics: 2, action: Action::A_VileChase, nextstate: 250, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 3, tics: 2, action: Action::A_VileChase, nextstate: 251, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 4, tics: 2, action: Action::A_VileChase, nextstate: 252, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 4, tics: 2, action: Action::A_VileChase, nextstate: 253, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 5, tics: 2, action: Action::A_VileChase, nextstate: 254, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 5, tics: 2, action: Action::A_VileChase, nextstate: 243, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32774, tics: 0, action: Action::A_VileStart, nextstate: 256, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32774, tics: 10, action: Action::A_FaceTarget, nextstate: 257, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32775, tics: 8, action: Action::A_VileTarget, nextstate: 258, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32776, tics: 8, action: Action::A_FaceTarget, nextstate: 259, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32777, tics: 8, action: Action::A_FaceTarget, nextstate: 260, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32778, tics: 8, action: Action::A_FaceTarget, nextstate: 261, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32779, tics: 8, action: Action::A_FaceTarget, nextstate: 262, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32780, tics: 8, action: Action::A_FaceTarget, nextstate: 263, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32781, tics: 8, action: Action::A_FaceTarget, nextstate: 264, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32782, tics: 8, action: Action::A_VileAttack, nextstate: 265, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32783, tics: 20, action: Action::NULL, nextstate: 243, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32794, tics: 10, action: Action::NULL, nextstate: 267, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32795, tics: 10, action: Action::NULL, nextstate: 268, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 32796, tics: 10, action: Action::NULL, nextstate: 243, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 16, tics: 5, action: Action::NULL, nextstate: 270, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 16, tics: 5, action: Action::A_Pain, nextstate: 243, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 16, tics: 7, action: Action::NULL, nextstate: 272, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 17, tics: 7, action: Action::A_Scream, nextstate: 273, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 18, tics: 7, action: Action::A_Fall, nextstate: 274, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 19, tics: 7, action: Action::NULL, nextstate: 275, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 20, tics: 7, action: Action::NULL, nextstate: 276, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 21, tics: 7, action: Action::NULL, nextstate: 277, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 22, tics: 7, action: Action::NULL, nextstate: 278, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 23, tics: 5, action: Action::NULL, nextstate: 279, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 24, tics: 5, action: Action::NULL, nextstate: 280, misc1: 0, misc2: 0 },
    State { sprite: 31, frame: 25, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32768, tics: 2, action: Action::A_StartFire, nextstate: 282, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32769, tics: 2, action: Action::A_Fire, nextstate: 283, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32768, tics: 2, action: Action::A_Fire, nextstate: 284, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32769, tics: 2, action: Action::A_Fire, nextstate: 285, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32770, tics: 2, action: Action::A_FireCrackle, nextstate: 286, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32769, tics: 2, action: Action::A_Fire, nextstate: 287, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32770, tics: 2, action: Action::A_Fire, nextstate: 288, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32769, tics: 2, action: Action::A_Fire, nextstate: 289, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32770, tics: 2, action: Action::A_Fire, nextstate: 290, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32771, tics: 2, action: Action::A_Fire, nextstate: 291, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32770, tics: 2, action: Action::A_Fire, nextstate: 292, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32771, tics: 2, action: Action::A_Fire, nextstate: 293, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32770, tics: 2, action: Action::A_Fire, nextstate: 294, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32771, tics: 2, action: Action::A_Fire, nextstate: 295, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32772, tics: 2, action: Action::A_Fire, nextstate: 296, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32771, tics: 2, action: Action::A_Fire, nextstate: 297, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32772, tics: 2, action: Action::A_Fire, nextstate: 298, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32771, tics: 2, action: Action::A_Fire, nextstate: 299, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32772, tics: 2, action: Action::A_FireCrackle, nextstate: 300, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32773, tics: 2, action: Action::A_Fire, nextstate: 301, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32772, tics: 2, action: Action::A_Fire, nextstate: 302, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32773, tics: 2, action: Action::A_Fire, nextstate: 303, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32772, tics: 2, action: Action::A_Fire, nextstate: 304, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32773, tics: 2, action: Action::A_Fire, nextstate: 305, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32774, tics: 2, action: Action::A_Fire, nextstate: 306, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32775, tics: 2, action: Action::A_Fire, nextstate: 307, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32774, tics: 2, action: Action::A_Fire, nextstate: 308, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32775, tics: 2, action: Action::A_Fire, nextstate: 309, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32774, tics: 2, action: Action::A_Fire, nextstate: 310, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32775, tics: 2, action: Action::A_Fire, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 1, tics: 4, action: Action::NULL, nextstate: 312, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 2, tics: 4, action: Action::NULL, nextstate: 313, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 1, tics: 4, action: Action::NULL, nextstate: 314, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 2, tics: 4, action: Action::NULL, nextstate: 315, misc1: 0, misc2: 0 },
    State { sprite: 17, frame: 3, tics: 4, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 33, frame: 32768, tics: 2, action: Action::A_Tracer, nextstate: 317, misc1: 0, misc2: 0 },
    State { sprite: 33, frame: 32769, tics: 2, action: Action::A_Tracer, nextstate: 316, misc1: 0, misc2: 0 },
    State { sprite: 34, frame: 32768, tics: 8, action: Action::NULL, nextstate: 319, misc1: 0, misc2: 0 },
    State { sprite: 34, frame: 32769, tics: 6, action: Action::NULL, nextstate: 320, misc1: 0, misc2: 0 },
    State { sprite: 34, frame: 32770, tics: 4, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 0, tics: 10, action: Action::A_Look, nextstate: 322, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 1, tics: 10, action: Action::A_Look, nextstate: 321, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 0, tics: 2, action: Action::A_Chase, nextstate: 324, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 0, tics: 2, action: Action::A_Chase, nextstate: 325, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 1, tics: 2, action: Action::A_Chase, nextstate: 326, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 1, tics: 2, action: Action::A_Chase, nextstate: 327, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 2, tics: 2, action: Action::A_Chase, nextstate: 328, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 2, tics: 2, action: Action::A_Chase, nextstate: 329, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 3, tics: 2, action: Action::A_Chase, nextstate: 330, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 3, tics: 2, action: Action::A_Chase, nextstate: 331, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 4, tics: 2, action: Action::A_Chase, nextstate: 332, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 4, tics: 2, action: Action::A_Chase, nextstate: 333, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 5, tics: 2, action: Action::A_Chase, nextstate: 334, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 5, tics: 2, action: Action::A_Chase, nextstate: 323, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 6, tics: 0, action: Action::A_FaceTarget, nextstate: 336, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 6, tics: 6, action: Action::A_SkelWhoosh, nextstate: 337, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 7, tics: 6, action: Action::A_FaceTarget, nextstate: 338, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 8, tics: 6, action: Action::A_SkelFist, nextstate: 323, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 32777, tics: 0, action: Action::A_FaceTarget, nextstate: 340, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 32777, tics: 10, action: Action::A_FaceTarget, nextstate: 341, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 10, tics: 10, action: Action::A_SkelMissile, nextstate: 342, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 10, tics: 10, action: Action::A_FaceTarget, nextstate: 323, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 11, tics: 5, action: Action::NULL, nextstate: 344, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 11, tics: 5, action: Action::A_Pain, nextstate: 323, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 11, tics: 7, action: Action::NULL, nextstate: 346, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 12, tics: 7, action: Action::NULL, nextstate: 347, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 13, tics: 7, action: Action::A_Scream, nextstate: 348, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 14, tics: 7, action: Action::A_Fall, nextstate: 349, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 15, tics: 7, action: Action::NULL, nextstate: 350, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 16, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 16, tics: 5, action: Action::NULL, nextstate: 352, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 15, tics: 5, action: Action::NULL, nextstate: 353, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 14, tics: 5, action: Action::NULL, nextstate: 354, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 13, tics: 5, action: Action::NULL, nextstate: 355, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 12, tics: 5, action: Action::NULL, nextstate: 356, misc1: 0, misc2: 0 },
    State { sprite: 35, frame: 11, tics: 5, action: Action::NULL, nextstate: 323, misc1: 0, misc2: 0 },
    State { sprite: 36, frame: 32768, tics: 4, action: Action::NULL, nextstate: 358, misc1: 0, misc2: 0 },
    State { sprite: 36, frame: 32769, tics: 4, action: Action::NULL, nextstate: 357, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32769, tics: 8, action: Action::NULL, nextstate: 360, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32770, tics: 6, action: Action::NULL, nextstate: 361, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32771, tics: 4, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 0, tics: 15, action: Action::A_Look, nextstate: 363, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 1, tics: 15, action: Action::A_Look, nextstate: 362, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 0, tics: 4, action: Action::A_Chase, nextstate: 365, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 0, tics: 4, action: Action::A_Chase, nextstate: 366, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 1, tics: 4, action: Action::A_Chase, nextstate: 367, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 1, tics: 4, action: Action::A_Chase, nextstate: 368, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 2, tics: 4, action: Action::A_Chase, nextstate: 369, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 2, tics: 4, action: Action::A_Chase, nextstate: 370, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 3, tics: 4, action: Action::A_Chase, nextstate: 371, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 3, tics: 4, action: Action::A_Chase, nextstate: 372, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 4, tics: 4, action: Action::A_Chase, nextstate: 373, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 4, tics: 4, action: Action::A_Chase, nextstate: 374, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 5, tics: 4, action: Action::A_Chase, nextstate: 375, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 5, tics: 4, action: Action::A_Chase, nextstate: 364, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 6, tics: 20, action: Action::A_FatRaise, nextstate: 377, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 32775, tics: 10, action: Action::A_FatAttack1, nextstate: 378, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 8, tics: 5, action: Action::A_FaceTarget, nextstate: 379, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 6, tics: 5, action: Action::A_FaceTarget, nextstate: 380, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 32775, tics: 10, action: Action::A_FatAttack2, nextstate: 381, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 8, tics: 5, action: Action::A_FaceTarget, nextstate: 382, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 6, tics: 5, action: Action::A_FaceTarget, nextstate: 383, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 32775, tics: 10, action: Action::A_FatAttack3, nextstate: 384, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 8, tics: 5, action: Action::A_FaceTarget, nextstate: 385, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 6, tics: 5, action: Action::A_FaceTarget, nextstate: 364, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 9, tics: 3, action: Action::NULL, nextstate: 387, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 9, tics: 3, action: Action::A_Pain, nextstate: 364, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 10, tics: 6, action: Action::NULL, nextstate: 389, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 11, tics: 6, action: Action::A_Scream, nextstate: 390, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 12, tics: 6, action: Action::A_Fall, nextstate: 391, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 13, tics: 6, action: Action::NULL, nextstate: 392, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 14, tics: 6, action: Action::NULL, nextstate: 393, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 15, tics: 6, action: Action::NULL, nextstate: 394, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 16, tics: 6, action: Action::NULL, nextstate: 395, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 17, tics: 6, action: Action::NULL, nextstate: 396, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 18, tics: 6, action: Action::NULL, nextstate: 397, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 19, tics: -1, action: Action::A_BossDeath, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 17, tics: 5, action: Action::NULL, nextstate: 399, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 16, tics: 5, action: Action::NULL, nextstate: 400, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 15, tics: 5, action: Action::NULL, nextstate: 401, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 14, tics: 5, action: Action::NULL, nextstate: 402, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 13, tics: 5, action: Action::NULL, nextstate: 403, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 12, tics: 5, action: Action::NULL, nextstate: 404, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 11, tics: 5, action: Action::NULL, nextstate: 405, misc1: 0, misc2: 0 },
    State { sprite: 37, frame: 10, tics: 5, action: Action::NULL, nextstate: 364, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 0, tics: 10, action: Action::A_Look, nextstate: 407, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 1, tics: 10, action: Action::A_Look, nextstate: 406, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 409, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 410, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 411, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 412, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 413, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 414, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 415, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 408, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 4, tics: 10, action: Action::A_FaceTarget, nextstate: 417, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 32773, tics: 4, action: Action::A_CPosAttack, nextstate: 418, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 32772, tics: 4, action: Action::A_CPosAttack, nextstate: 419, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 5, tics: 1, action: Action::A_CPosRefire, nextstate: 417, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 6, tics: 3, action: Action::NULL, nextstate: 421, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 6, tics: 3, action: Action::A_Pain, nextstate: 408, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 7, tics: 5, action: Action::NULL, nextstate: 423, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 8, tics: 5, action: Action::A_Scream, nextstate: 424, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 9, tics: 5, action: Action::A_Fall, nextstate: 425, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 10, tics: 5, action: Action::NULL, nextstate: 426, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 11, tics: 5, action: Action::NULL, nextstate: 427, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 12, tics: 5, action: Action::NULL, nextstate: 428, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 13, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 14, tics: 5, action: Action::NULL, nextstate: 430, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 15, tics: 5, action: Action::A_XScream, nextstate: 431, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 16, tics: 5, action: Action::A_Fall, nextstate: 432, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 17, tics: 5, action: Action::NULL, nextstate: 433, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 18, tics: 5, action: Action::NULL, nextstate: 434, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 19, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 13, tics: 5, action: Action::NULL, nextstate: 436, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 12, tics: 5, action: Action::NULL, nextstate: 437, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 11, tics: 5, action: Action::NULL, nextstate: 438, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 10, tics: 5, action: Action::NULL, nextstate: 439, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 9, tics: 5, action: Action::NULL, nextstate: 440, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 8, tics: 5, action: Action::NULL, nextstate: 441, misc1: 0, misc2: 0 },
    State { sprite: 38, frame: 7, tics: 5, action: Action::NULL, nextstate: 408, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 0, tics: 10, action: Action::A_Look, nextstate: 443, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 1, tics: 10, action: Action::A_Look, nextstate: 442, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 445, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 446, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 447, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 448, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 449, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 450, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 451, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 444, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 4, tics: 8, action: Action::A_FaceTarget, nextstate: 453, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 5, tics: 8, action: Action::A_FaceTarget, nextstate: 454, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 6, tics: 6, action: Action::A_TroopAttack, nextstate: 444, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 7, tics: 2, action: Action::NULL, nextstate: 456, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 7, tics: 2, action: Action::A_Pain, nextstate: 444, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 8, tics: 8, action: Action::NULL, nextstate: 458, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 9, tics: 8, action: Action::A_Scream, nextstate: 459, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 10, tics: 6, action: Action::NULL, nextstate: 460, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 11, tics: 6, action: Action::A_Fall, nextstate: 461, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 12, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 13, tics: 5, action: Action::NULL, nextstate: 463, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 14, tics: 5, action: Action::A_XScream, nextstate: 464, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 15, tics: 5, action: Action::NULL, nextstate: 465, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 16, tics: 5, action: Action::A_Fall, nextstate: 466, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 17, tics: 5, action: Action::NULL, nextstate: 467, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 18, tics: 5, action: Action::NULL, nextstate: 468, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 19, tics: 5, action: Action::NULL, nextstate: 469, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 20, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 12, tics: 8, action: Action::NULL, nextstate: 471, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 11, tics: 8, action: Action::NULL, nextstate: 472, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 10, tics: 6, action: Action::NULL, nextstate: 473, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 9, tics: 6, action: Action::NULL, nextstate: 474, misc1: 0, misc2: 0 },
    State { sprite: 0, frame: 8, tics: 6, action: Action::NULL, nextstate: 444, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 0, tics: 10, action: Action::A_Look, nextstate: 476, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 1, tics: 10, action: Action::A_Look, nextstate: 475, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 0, tics: 2, action: Action::A_Chase, nextstate: 478, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 0, tics: 2, action: Action::A_Chase, nextstate: 479, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 1, tics: 2, action: Action::A_Chase, nextstate: 480, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 1, tics: 2, action: Action::A_Chase, nextstate: 481, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 2, tics: 2, action: Action::A_Chase, nextstate: 482, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 2, tics: 2, action: Action::A_Chase, nextstate: 483, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 3, tics: 2, action: Action::A_Chase, nextstate: 484, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 3, tics: 2, action: Action::A_Chase, nextstate: 477, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 4, tics: 8, action: Action::A_FaceTarget, nextstate: 486, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 5, tics: 8, action: Action::A_FaceTarget, nextstate: 487, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 6, tics: 8, action: Action::A_SargAttack, nextstate: 477, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 7, tics: 2, action: Action::NULL, nextstate: 489, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 7, tics: 2, action: Action::A_Pain, nextstate: 477, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 8, tics: 8, action: Action::NULL, nextstate: 491, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 9, tics: 8, action: Action::A_Scream, nextstate: 492, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 10, tics: 4, action: Action::NULL, nextstate: 493, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 11, tics: 4, action: Action::A_Fall, nextstate: 494, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 12, tics: 4, action: Action::NULL, nextstate: 495, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 13, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 13, tics: 5, action: Action::NULL, nextstate: 497, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 12, tics: 5, action: Action::NULL, nextstate: 498, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 11, tics: 5, action: Action::NULL, nextstate: 499, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 10, tics: 5, action: Action::NULL, nextstate: 500, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 9, tics: 5, action: Action::NULL, nextstate: 501, misc1: 0, misc2: 0 },
    State { sprite: 39, frame: 8, tics: 5, action: Action::NULL, nextstate: 477, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 0, tics: 10, action: Action::A_Look, nextstate: 502, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 503, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 1, tics: 5, action: Action::A_FaceTarget, nextstate: 505, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 2, tics: 5, action: Action::A_FaceTarget, nextstate: 506, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 32771, tics: 5, action: Action::A_HeadAttack, nextstate: 503, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 4, tics: 3, action: Action::NULL, nextstate: 508, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 4, tics: 3, action: Action::A_Pain, nextstate: 509, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 5, tics: 6, action: Action::NULL, nextstate: 503, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 6, tics: 8, action: Action::NULL, nextstate: 511, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 7, tics: 8, action: Action::A_Scream, nextstate: 512, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 8, tics: 8, action: Action::NULL, nextstate: 513, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 9, tics: 8, action: Action::NULL, nextstate: 514, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 10, tics: 8, action: Action::A_Fall, nextstate: 515, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 11, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 11, tics: 8, action: Action::NULL, nextstate: 517, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 10, tics: 8, action: Action::NULL, nextstate: 518, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 9, tics: 8, action: Action::NULL, nextstate: 519, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 8, tics: 8, action: Action::NULL, nextstate: 520, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 7, tics: 8, action: Action::NULL, nextstate: 521, misc1: 0, misc2: 0 },
    State { sprite: 40, frame: 6, tics: 8, action: Action::NULL, nextstate: 503, misc1: 0, misc2: 0 },
    State { sprite: 41, frame: 32768, tics: 4, action: Action::NULL, nextstate: 523, misc1: 0, misc2: 0 },
    State { sprite: 41, frame: 32769, tics: 4, action: Action::NULL, nextstate: 522, misc1: 0, misc2: 0 },
    State { sprite: 41, frame: 32770, tics: 6, action: Action::NULL, nextstate: 525, misc1: 0, misc2: 0 },
    State { sprite: 41, frame: 32771, tics: 6, action: Action::NULL, nextstate: 526, misc1: 0, misc2: 0 },
    State { sprite: 41, frame: 32772, tics: 6, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 0, tics: 10, action: Action::A_Look, nextstate: 528, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 1, tics: 10, action: Action::A_Look, nextstate: 527, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 530, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 531, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 532, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 533, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 534, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 535, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 536, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 529, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 4, tics: 8, action: Action::A_FaceTarget, nextstate: 538, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 5, tics: 8, action: Action::A_FaceTarget, nextstate: 539, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 6, tics: 8, action: Action::A_BruisAttack, nextstate: 529, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 7, tics: 2, action: Action::NULL, nextstate: 541, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 7, tics: 2, action: Action::A_Pain, nextstate: 529, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 8, tics: 8, action: Action::NULL, nextstate: 543, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 9, tics: 8, action: Action::A_Scream, nextstate: 544, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 10, tics: 8, action: Action::NULL, nextstate: 545, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 11, tics: 8, action: Action::A_Fall, nextstate: 546, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 12, tics: 8, action: Action::NULL, nextstate: 547, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 13, tics: 8, action: Action::NULL, nextstate: 548, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 14, tics: -1, action: Action::A_BossDeath, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 14, tics: 8, action: Action::NULL, nextstate: 550, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 13, tics: 8, action: Action::NULL, nextstate: 551, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 12, tics: 8, action: Action::NULL, nextstate: 552, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 11, tics: 8, action: Action::NULL, nextstate: 553, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 10, tics: 8, action: Action::NULL, nextstate: 554, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 9, tics: 8, action: Action::NULL, nextstate: 555, misc1: 0, misc2: 0 },
    State { sprite: 42, frame: 8, tics: 8, action: Action::NULL, nextstate: 529, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 0, tics: 10, action: Action::A_Look, nextstate: 557, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 1, tics: 10, action: Action::A_Look, nextstate: 556, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 559, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 560, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 561, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 562, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 563, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 564, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 565, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 558, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 4, tics: 8, action: Action::A_FaceTarget, nextstate: 567, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 5, tics: 8, action: Action::A_FaceTarget, nextstate: 568, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 6, tics: 8, action: Action::A_BruisAttack, nextstate: 558, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 7, tics: 2, action: Action::NULL, nextstate: 570, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 7, tics: 2, action: Action::A_Pain, nextstate: 558, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 8, tics: 8, action: Action::NULL, nextstate: 572, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 9, tics: 8, action: Action::A_Scream, nextstate: 573, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 10, tics: 8, action: Action::NULL, nextstate: 574, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 11, tics: 8, action: Action::A_Fall, nextstate: 575, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 12, tics: 8, action: Action::NULL, nextstate: 576, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 13, tics: 8, action: Action::NULL, nextstate: 577, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 14, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 14, tics: 8, action: Action::NULL, nextstate: 579, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 13, tics: 8, action: Action::NULL, nextstate: 580, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 12, tics: 8, action: Action::NULL, nextstate: 581, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 11, tics: 8, action: Action::NULL, nextstate: 582, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 10, tics: 8, action: Action::NULL, nextstate: 583, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 9, tics: 8, action: Action::NULL, nextstate: 584, misc1: 0, misc2: 0 },
    State { sprite: 43, frame: 8, tics: 8, action: Action::NULL, nextstate: 558, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32768, tics: 10, action: Action::A_Look, nextstate: 586, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32769, tics: 10, action: Action::A_Look, nextstate: 585, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32768, tics: 6, action: Action::A_Chase, nextstate: 588, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32769, tics: 6, action: Action::A_Chase, nextstate: 587, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32770, tics: 10, action: Action::A_FaceTarget, nextstate: 590, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32771, tics: 4, action: Action::A_SkullAttack, nextstate: 591, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32770, tics: 4, action: Action::NULL, nextstate: 592, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32771, tics: 4, action: Action::NULL, nextstate: 591, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32772, tics: 3, action: Action::NULL, nextstate: 594, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32772, tics: 3, action: Action::A_Pain, nextstate: 587, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32773, tics: 6, action: Action::NULL, nextstate: 596, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32774, tics: 6, action: Action::A_Scream, nextstate: 597, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32775, tics: 6, action: Action::NULL, nextstate: 598, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 32776, tics: 6, action: Action::A_Fall, nextstate: 599, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 9, tics: 6, action: Action::NULL, nextstate: 600, misc1: 0, misc2: 0 },
    State { sprite: 44, frame: 10, tics: 6, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 0, tics: 10, action: Action::A_Look, nextstate: 602, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 1, tics: 10, action: Action::A_Look, nextstate: 601, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 0, tics: 3, action: Action::A_Metal, nextstate: 604, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 605, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 606, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 607, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 2, tics: 3, action: Action::A_Metal, nextstate: 608, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 609, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 610, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 611, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 4, tics: 3, action: Action::A_Metal, nextstate: 612, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 4, tics: 3, action: Action::A_Chase, nextstate: 613, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 5, tics: 3, action: Action::A_Chase, nextstate: 614, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 5, tics: 3, action: Action::A_Chase, nextstate: 603, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 32768, tics: 20, action: Action::A_FaceTarget, nextstate: 616, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 32774, tics: 4, action: Action::A_SPosAttack, nextstate: 617, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 32775, tics: 4, action: Action::A_SPosAttack, nextstate: 618, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 32775, tics: 1, action: Action::A_SpidRefire, nextstate: 616, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 8, tics: 3, action: Action::NULL, nextstate: 620, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 8, tics: 3, action: Action::A_Pain, nextstate: 603, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 9, tics: 20, action: Action::A_Scream, nextstate: 622, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 10, tics: 10, action: Action::A_Fall, nextstate: 623, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 11, tics: 10, action: Action::NULL, nextstate: 624, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 12, tics: 10, action: Action::NULL, nextstate: 625, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 13, tics: 10, action: Action::NULL, nextstate: 626, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 14, tics: 10, action: Action::NULL, nextstate: 627, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 15, tics: 10, action: Action::NULL, nextstate: 628, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 16, tics: 10, action: Action::NULL, nextstate: 629, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 17, tics: 10, action: Action::NULL, nextstate: 630, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 18, tics: 30, action: Action::NULL, nextstate: 631, misc1: 0, misc2: 0 },
    State { sprite: 45, frame: 18, tics: -1, action: Action::A_BossDeath, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 0, tics: 10, action: Action::A_Look, nextstate: 633, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 1, tics: 10, action: Action::A_Look, nextstate: 632, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 0, tics: 20, action: Action::NULL, nextstate: 635, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 0, tics: 3, action: Action::A_BabyMetal, nextstate: 636, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 637, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 638, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 639, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 640, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 641, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 3, tics: 3, action: Action::A_BabyMetal, nextstate: 642, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 643, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 4, tics: 3, action: Action::A_Chase, nextstate: 644, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 4, tics: 3, action: Action::A_Chase, nextstate: 645, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 5, tics: 3, action: Action::A_Chase, nextstate: 646, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 5, tics: 3, action: Action::A_Chase, nextstate: 635, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 32768, tics: 20, action: Action::A_FaceTarget, nextstate: 648, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 32774, tics: 4, action: Action::A_BspiAttack, nextstate: 649, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 32775, tics: 4, action: Action::NULL, nextstate: 650, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 32775, tics: 1, action: Action::A_SpidRefire, nextstate: 648, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 8, tics: 3, action: Action::NULL, nextstate: 652, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 8, tics: 3, action: Action::A_Pain, nextstate: 635, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 9, tics: 20, action: Action::A_Scream, nextstate: 654, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 10, tics: 7, action: Action::A_Fall, nextstate: 655, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 11, tics: 7, action: Action::NULL, nextstate: 656, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 12, tics: 7, action: Action::NULL, nextstate: 657, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 13, tics: 7, action: Action::NULL, nextstate: 658, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 14, tics: 7, action: Action::NULL, nextstate: 659, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 15, tics: -1, action: Action::A_BossDeath, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 15, tics: 5, action: Action::NULL, nextstate: 661, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 14, tics: 5, action: Action::NULL, nextstate: 662, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 13, tics: 5, action: Action::NULL, nextstate: 663, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 12, tics: 5, action: Action::NULL, nextstate: 664, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 11, tics: 5, action: Action::NULL, nextstate: 665, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 10, tics: 5, action: Action::NULL, nextstate: 666, misc1: 0, misc2: 0 },
    State { sprite: 46, frame: 9, tics: 5, action: Action::NULL, nextstate: 635, misc1: 0, misc2: 0 },
    State { sprite: 47, frame: 32768, tics: 5, action: Action::NULL, nextstate: 668, misc1: 0, misc2: 0 },
    State { sprite: 47, frame: 32769, tics: 5, action: Action::NULL, nextstate: 667, misc1: 0, misc2: 0 },
    State { sprite: 48, frame: 32768, tics: 5, action: Action::NULL, nextstate: 670, misc1: 0, misc2: 0 },
    State { sprite: 48, frame: 32769, tics: 5, action: Action::NULL, nextstate: 671, misc1: 0, misc2: 0 },
    State { sprite: 48, frame: 32770, tics: 5, action: Action::NULL, nextstate: 672, misc1: 0, misc2: 0 },
    State { sprite: 48, frame: 32771, tics: 5, action: Action::NULL, nextstate: 673, misc1: 0, misc2: 0 },
    State { sprite: 48, frame: 32772, tics: 5, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 0, tics: 10, action: Action::A_Look, nextstate: 675, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 1, tics: 10, action: Action::A_Look, nextstate: 674, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 0, tics: 3, action: Action::A_Hoof, nextstate: 677, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 678, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 679, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 680, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 681, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 682, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 3, tics: 3, action: Action::A_Metal, nextstate: 683, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 676, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 4, tics: 6, action: Action::A_FaceTarget, nextstate: 685, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 5, tics: 12, action: Action::A_CyberAttack, nextstate: 686, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 4, tics: 12, action: Action::A_FaceTarget, nextstate: 687, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 5, tics: 12, action: Action::A_CyberAttack, nextstate: 688, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 4, tics: 12, action: Action::A_FaceTarget, nextstate: 689, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 5, tics: 12, action: Action::A_CyberAttack, nextstate: 676, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 6, tics: 10, action: Action::A_Pain, nextstate: 676, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 7, tics: 10, action: Action::NULL, nextstate: 692, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 8, tics: 10, action: Action::A_Scream, nextstate: 693, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 9, tics: 10, action: Action::NULL, nextstate: 694, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 10, tics: 10, action: Action::NULL, nextstate: 695, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 11, tics: 10, action: Action::NULL, nextstate: 696, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 12, tics: 10, action: Action::A_Fall, nextstate: 697, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 13, tics: 10, action: Action::NULL, nextstate: 698, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 14, tics: 10, action: Action::NULL, nextstate: 699, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 15, tics: 30, action: Action::NULL, nextstate: 700, misc1: 0, misc2: 0 },
    State { sprite: 49, frame: 15, tics: -1, action: Action::A_BossDeath, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 0, tics: 10, action: Action::A_Look, nextstate: 701, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 703, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 704, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 705, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 706, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 707, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 702, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 3, tics: 5, action: Action::A_FaceTarget, nextstate: 709, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 4, tics: 5, action: Action::A_FaceTarget, nextstate: 710, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 32773, tics: 5, action: Action::A_FaceTarget, nextstate: 711, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 32773, tics: 0, action: Action::A_PainAttack, nextstate: 702, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 6, tics: 6, action: Action::NULL, nextstate: 713, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 6, tics: 6, action: Action::A_Pain, nextstate: 702, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 32775, tics: 8, action: Action::NULL, nextstate: 715, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 32776, tics: 8, action: Action::A_Scream, nextstate: 716, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 32777, tics: 8, action: Action::NULL, nextstate: 717, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 32778, tics: 8, action: Action::NULL, nextstate: 718, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 32779, tics: 8, action: Action::A_PainDie, nextstate: 719, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 32780, tics: 8, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 12, tics: 8, action: Action::NULL, nextstate: 721, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 11, tics: 8, action: Action::NULL, nextstate: 722, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 10, tics: 8, action: Action::NULL, nextstate: 723, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 9, tics: 8, action: Action::NULL, nextstate: 724, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 8, tics: 8, action: Action::NULL, nextstate: 725, misc1: 0, misc2: 0 },
    State { sprite: 50, frame: 7, tics: 8, action: Action::NULL, nextstate: 702, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 0, tics: 10, action: Action::A_Look, nextstate: 727, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 1, tics: 10, action: Action::A_Look, nextstate: 726, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 729, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 0, tics: 3, action: Action::A_Chase, nextstate: 730, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 731, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 1, tics: 3, action: Action::A_Chase, nextstate: 732, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 733, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 2, tics: 3, action: Action::A_Chase, nextstate: 734, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 735, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 3, tics: 3, action: Action::A_Chase, nextstate: 728, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 4, tics: 10, action: Action::A_FaceTarget, nextstate: 737, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 5, tics: 10, action: Action::A_FaceTarget, nextstate: 738, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 32774, tics: 4, action: Action::A_CPosAttack, nextstate: 739, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 5, tics: 6, action: Action::A_FaceTarget, nextstate: 740, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 32774, tics: 4, action: Action::A_CPosAttack, nextstate: 741, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 5, tics: 1, action: Action::A_CPosRefire, nextstate: 737, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 7, tics: 3, action: Action::NULL, nextstate: 743, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 7, tics: 3, action: Action::A_Pain, nextstate: 728, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 8, tics: 5, action: Action::NULL, nextstate: 745, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 9, tics: 5, action: Action::A_Scream, nextstate: 746, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 10, tics: 5, action: Action::A_Fall, nextstate: 747, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 11, tics: 5, action: Action::NULL, nextstate: 748, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 12, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 13, tics: 5, action: Action::NULL, nextstate: 750, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 14, tics: 5, action: Action::A_XScream, nextstate: 751, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 15, tics: 5, action: Action::A_Fall, nextstate: 752, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 16, tics: 5, action: Action::NULL, nextstate: 753, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 17, tics: 5, action: Action::NULL, nextstate: 754, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 18, tics: 5, action: Action::NULL, nextstate: 755, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 19, tics: 5, action: Action::NULL, nextstate: 756, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 20, tics: 5, action: Action::NULL, nextstate: 757, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 21, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 12, tics: 5, action: Action::NULL, nextstate: 759, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 11, tics: 5, action: Action::NULL, nextstate: 760, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 10, tics: 5, action: Action::NULL, nextstate: 761, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 9, tics: 5, action: Action::NULL, nextstate: 762, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 8, tics: 5, action: Action::NULL, nextstate: 728, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 0, tics: -1, action: Action::NULL, nextstate: 763, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 0, tics: 6, action: Action::NULL, nextstate: 765, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 1, tics: 6, action: Action::NULL, nextstate: 766, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 2, tics: 6, action: Action::A_Scream, nextstate: 767, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 3, tics: 6, action: Action::NULL, nextstate: 768, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 4, tics: 6, action: Action::NULL, nextstate: 769, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 5, tics: 6, action: Action::NULL, nextstate: 770, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 6, tics: 6, action: Action::NULL, nextstate: 771, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 7, tics: 6, action: Action::NULL, nextstate: 772, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 8, tics: 6, action: Action::NULL, nextstate: 773, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 9, tics: 6, action: Action::NULL, nextstate: 774, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 10, tics: 6, action: Action::A_KeenDie, nextstate: 775, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 11, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 12, tics: 4, action: Action::NULL, nextstate: 777, misc1: 0, misc2: 0 },
    State { sprite: 52, frame: 12, tics: 8, action: Action::A_Pain, nextstate: 763, misc1: 0, misc2: 0 },
    State { sprite: 53, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 53, frame: 1, tics: 36, action: Action::A_BrainPain, nextstate: 778, misc1: 0, misc2: 0 },
    State { sprite: 53, frame: 0, tics: 100, action: Action::A_BrainScream, nextstate: 781, misc1: 0, misc2: 0 },
    State { sprite: 53, frame: 0, tics: 10, action: Action::NULL, nextstate: 782, misc1: 0, misc2: 0 },
    State { sprite: 53, frame: 0, tics: 10, action: Action::NULL, nextstate: 783, misc1: 0, misc2: 0 },
    State { sprite: 53, frame: 0, tics: -1, action: Action::A_BrainDie, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 0, tics: 10, action: Action::A_Look, nextstate: 784, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 0, tics: 181, action: Action::A_BrainAwake, nextstate: 786, misc1: 0, misc2: 0 },
    State { sprite: 51, frame: 0, tics: 150, action: Action::A_BrainSpit, nextstate: 786, misc1: 0, misc2: 0 },
    State { sprite: 54, frame: 32768, tics: 3, action: Action::A_SpawnSound, nextstate: 788, misc1: 0, misc2: 0 },
    State { sprite: 54, frame: 32769, tics: 3, action: Action::A_SpawnFly, nextstate: 789, misc1: 0, misc2: 0 },
    State { sprite: 54, frame: 32770, tics: 3, action: Action::A_SpawnFly, nextstate: 790, misc1: 0, misc2: 0 },
    State { sprite: 54, frame: 32771, tics: 3, action: Action::A_SpawnFly, nextstate: 787, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32768, tics: 4, action: Action::A_Fire, nextstate: 792, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32769, tics: 4, action: Action::A_Fire, nextstate: 793, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32770, tics: 4, action: Action::A_Fire, nextstate: 794, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32771, tics: 4, action: Action::A_Fire, nextstate: 795, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32772, tics: 4, action: Action::A_Fire, nextstate: 796, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32773, tics: 4, action: Action::A_Fire, nextstate: 797, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32774, tics: 4, action: Action::A_Fire, nextstate: 798, misc1: 0, misc2: 0 },
    State { sprite: 32, frame: 32775, tics: 4, action: Action::A_Fire, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32769, tics: 10, action: Action::NULL, nextstate: 800, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32770, tics: 10, action: Action::NULL, nextstate: 801, misc1: 0, misc2: 0 },
    State { sprite: 22, frame: 32771, tics: 10, action: Action::A_BrainExplode, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 55, frame: 0, tics: 6, action: Action::NULL, nextstate: 803, misc1: 0, misc2: 0 },
    State { sprite: 55, frame: 32769, tics: 7, action: Action::NULL, nextstate: 802, misc1: 0, misc2: 0 },
    State { sprite: 56, frame: 0, tics: 6, action: Action::NULL, nextstate: 805, misc1: 0, misc2: 0 },
    State { sprite: 56, frame: 32769, tics: 6, action: Action::NULL, nextstate: 804, misc1: 0, misc2: 0 },
    State { sprite: 57, frame: 0, tics: 6, action: Action::NULL, nextstate: 807, misc1: 0, misc2: 0 },
    State { sprite: 57, frame: 1, tics: 6, action: Action::NULL, nextstate: 806, misc1: 0, misc2: 0 },
    State { sprite: 58, frame: 32768, tics: 5, action: Action::NULL, nextstate: 809, misc1: 0, misc2: 0 },
    State { sprite: 58, frame: 32769, tics: 5, action: Action::A_Scream, nextstate: 810, misc1: 0, misc2: 0 },
    State { sprite: 58, frame: 32770, tics: 5, action: Action::NULL, nextstate: 811, misc1: 0, misc2: 0 },
    State { sprite: 58, frame: 32771, tics: 10, action: Action::A_Explode, nextstate: 812, misc1: 0, misc2: 0 },
    State { sprite: 58, frame: 32772, tics: 10, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 59, frame: 32768, tics: 4, action: Action::NULL, nextstate: 814, misc1: 0, misc2: 0 },
    State { sprite: 59, frame: 32769, tics: 4, action: Action::NULL, nextstate: 815, misc1: 0, misc2: 0 },
    State { sprite: 59, frame: 32770, tics: 4, action: Action::NULL, nextstate: 813, misc1: 0, misc2: 0 },
    State { sprite: 60, frame: 0, tics: 6, action: Action::NULL, nextstate: 817, misc1: 0, misc2: 0 },
    State { sprite: 60, frame: 1, tics: 6, action: Action::NULL, nextstate: 818, misc1: 0, misc2: 0 },
    State { sprite: 60, frame: 2, tics: 6, action: Action::NULL, nextstate: 819, misc1: 0, misc2: 0 },
    State { sprite: 60, frame: 3, tics: 6, action: Action::NULL, nextstate: 820, misc1: 0, misc2: 0 },
    State { sprite: 60, frame: 2, tics: 6, action: Action::NULL, nextstate: 821, misc1: 0, misc2: 0 },
    State { sprite: 60, frame: 1, tics: 6, action: Action::NULL, nextstate: 816, misc1: 0, misc2: 0 },
    State { sprite: 61, frame: 0, tics: 6, action: Action::NULL, nextstate: 823, misc1: 0, misc2: 0 },
    State { sprite: 61, frame: 1, tics: 6, action: Action::NULL, nextstate: 824, misc1: 0, misc2: 0 },
    State { sprite: 61, frame: 2, tics: 6, action: Action::NULL, nextstate: 825, misc1: 0, misc2: 0 },
    State { sprite: 61, frame: 3, tics: 6, action: Action::NULL, nextstate: 826, misc1: 0, misc2: 0 },
    State { sprite: 61, frame: 2, tics: 6, action: Action::NULL, nextstate: 827, misc1: 0, misc2: 0 },
    State { sprite: 61, frame: 1, tics: 6, action: Action::NULL, nextstate: 822, misc1: 0, misc2: 0 },
    State { sprite: 62, frame: 0, tics: 10, action: Action::NULL, nextstate: 829, misc1: 0, misc2: 0 },
    State { sprite: 62, frame: 32769, tics: 10, action: Action::NULL, nextstate: 828, misc1: 0, misc2: 0 },
    State { sprite: 63, frame: 0, tics: 10, action: Action::NULL, nextstate: 831, misc1: 0, misc2: 0 },
    State { sprite: 63, frame: 32769, tics: 10, action: Action::NULL, nextstate: 830, misc1: 0, misc2: 0 },
    State { sprite: 64, frame: 0, tics: 10, action: Action::NULL, nextstate: 833, misc1: 0, misc2: 0 },
    State { sprite: 64, frame: 32769, tics: 10, action: Action::NULL, nextstate: 832, misc1: 0, misc2: 0 },
    State { sprite: 65, frame: 0, tics: 10, action: Action::NULL, nextstate: 835, misc1: 0, misc2: 0 },
    State { sprite: 65, frame: 32769, tics: 10, action: Action::NULL, nextstate: 834, misc1: 0, misc2: 0 },
    State { sprite: 66, frame: 0, tics: 10, action: Action::NULL, nextstate: 837, misc1: 0, misc2: 0 },
    State { sprite: 66, frame: 32769, tics: 10, action: Action::NULL, nextstate: 836, misc1: 0, misc2: 0 },
    State { sprite: 67, frame: 0, tics: 10, action: Action::NULL, nextstate: 839, misc1: 0, misc2: 0 },
    State { sprite: 67, frame: 32769, tics: 10, action: Action::NULL, nextstate: 838, misc1: 0, misc2: 0 },
    State { sprite: 68, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 69, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 70, frame: 32768, tics: 6, action: Action::NULL, nextstate: 843, misc1: 0, misc2: 0 },
    State { sprite: 70, frame: 32769, tics: 6, action: Action::NULL, nextstate: 844, misc1: 0, misc2: 0 },
    State { sprite: 70, frame: 32770, tics: 6, action: Action::NULL, nextstate: 845, misc1: 0, misc2: 0 },
    State { sprite: 70, frame: 32771, tics: 6, action: Action::NULL, nextstate: 846, misc1: 0, misc2: 0 },
    State { sprite: 70, frame: 32770, tics: 6, action: Action::NULL, nextstate: 847, misc1: 0, misc2: 0 },
    State { sprite: 70, frame: 32769, tics: 6, action: Action::NULL, nextstate: 842, misc1: 0, misc2: 0 },
    State { sprite: 71, frame: 32768, tics: 6, action: Action::NULL, nextstate: 849, misc1: 0, misc2: 0 },
    State { sprite: 71, frame: 32769, tics: 6, action: Action::NULL, nextstate: 850, misc1: 0, misc2: 0 },
    State { sprite: 71, frame: 32770, tics: 6, action: Action::NULL, nextstate: 851, misc1: 0, misc2: 0 },
    State { sprite: 71, frame: 32771, tics: 6, action: Action::NULL, nextstate: 848, misc1: 0, misc2: 0 },
    State { sprite: 72, frame: 32768, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 73, frame: 32768, tics: 6, action: Action::NULL, nextstate: 854, misc1: 0, misc2: 0 },
    State { sprite: 73, frame: 32769, tics: 6, action: Action::NULL, nextstate: 855, misc1: 0, misc2: 0 },
    State { sprite: 73, frame: 32770, tics: 6, action: Action::NULL, nextstate: 856, misc1: 0, misc2: 0 },
    State { sprite: 73, frame: 32771, tics: 6, action: Action::NULL, nextstate: 853, misc1: 0, misc2: 0 },
    State { sprite: 74, frame: 32768, tics: 6, action: Action::NULL, nextstate: 858, misc1: 0, misc2: 0 },
    State { sprite: 74, frame: 32769, tics: 6, action: Action::NULL, nextstate: 859, misc1: 0, misc2: 0 },
    State { sprite: 74, frame: 32770, tics: 6, action: Action::NULL, nextstate: 860, misc1: 0, misc2: 0 },
    State { sprite: 74, frame: 32771, tics: 6, action: Action::NULL, nextstate: 857, misc1: 0, misc2: 0 },
    State { sprite: 75, frame: 32768, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 76, frame: 32768, tics: 6, action: Action::NULL, nextstate: 863, misc1: 0, misc2: 0 },
    State { sprite: 76, frame: 32769, tics: 6, action: Action::NULL, nextstate: 864, misc1: 0, misc2: 0 },
    State { sprite: 76, frame: 32770, tics: 6, action: Action::NULL, nextstate: 865, misc1: 0, misc2: 0 },
    State { sprite: 76, frame: 32771, tics: 6, action: Action::NULL, nextstate: 866, misc1: 0, misc2: 0 },
    State { sprite: 76, frame: 32770, tics: 6, action: Action::NULL, nextstate: 867, misc1: 0, misc2: 0 },
    State { sprite: 76, frame: 32769, tics: 6, action: Action::NULL, nextstate: 862, misc1: 0, misc2: 0 },
    State { sprite: 77, frame: 32768, tics: 6, action: Action::NULL, nextstate: 869, misc1: 0, misc2: 0 },
    State { sprite: 77, frame: 1, tics: 6, action: Action::NULL, nextstate: 868, misc1: 0, misc2: 0 },
    State { sprite: 78, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 79, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 80, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 81, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 82, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 83, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 84, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 85, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 86, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 87, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 88, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 89, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 90, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 91, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 92, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 93, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 94, frame: 32768, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 95, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 96, frame: 0, tics: 10, action: Action::NULL, nextstate: 889, misc1: 0, misc2: 0 },
    State { sprite: 96, frame: 1, tics: 15, action: Action::NULL, nextstate: 890, misc1: 0, misc2: 0 },
    State { sprite: 96, frame: 2, tics: 8, action: Action::NULL, nextstate: 891, misc1: 0, misc2: 0 },
    State { sprite: 96, frame: 1, tics: 6, action: Action::NULL, nextstate: 888, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 13, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 28, frame: 18, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 97, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 98, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 99, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 100, frame: 32768, tics: 6, action: Action::NULL, nextstate: 898, misc1: 0, misc2: 0 },
    State { sprite: 100, frame: 32769, tics: 6, action: Action::NULL, nextstate: 897, misc1: 0, misc2: 0 },
    State { sprite: 101, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 102, frame: 0, tics: 6, action: Action::NULL, nextstate: 901, misc1: 0, misc2: 0 },
    State { sprite: 102, frame: 1, tics: 8, action: Action::NULL, nextstate: 900, misc1: 0, misc2: 0 },
    State { sprite: 103, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 104, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 105, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 106, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 107, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 108, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 109, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 110, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 111, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 112, frame: 32768, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 113, frame: 32768, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 114, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 115, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 116, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 117, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 118, frame: 32768, tics: 6, action: Action::NULL, nextstate: 918, misc1: 0, misc2: 0 },
    State { sprite: 118, frame: 32769, tics: 6, action: Action::NULL, nextstate: 919, misc1: 0, misc2: 0 },
    State { sprite: 118, frame: 32770, tics: 6, action: Action::NULL, nextstate: 920, misc1: 0, misc2: 0 },
    State { sprite: 118, frame: 32769, tics: 6, action: Action::NULL, nextstate: 917, misc1: 0, misc2: 0 },
    State { sprite: 119, frame: 32768, tics: 6, action: Action::NULL, nextstate: 922, misc1: 0, misc2: 0 },
    State { sprite: 119, frame: 32769, tics: 6, action: Action::NULL, nextstate: 923, misc1: 0, misc2: 0 },
    State { sprite: 119, frame: 32770, tics: 6, action: Action::NULL, nextstate: 921, misc1: 0, misc2: 0 },
    State { sprite: 120, frame: 0, tics: 14, action: Action::NULL, nextstate: 925, misc1: 0, misc2: 0 },
    State { sprite: 120, frame: 1, tics: 14, action: Action::NULL, nextstate: 924, misc1: 0, misc2: 0 },
    State { sprite: 121, frame: 32768, tics: 4, action: Action::NULL, nextstate: 927, misc1: 0, misc2: 0 },
    State { sprite: 121, frame: 32769, tics: 4, action: Action::NULL, nextstate: 928, misc1: 0, misc2: 0 },
    State { sprite: 121, frame: 32770, tics: 4, action: Action::NULL, nextstate: 929, misc1: 0, misc2: 0 },
    State { sprite: 121, frame: 32771, tics: 4, action: Action::NULL, nextstate: 926, misc1: 0, misc2: 0 },
    State { sprite: 122, frame: 32768, tics: 4, action: Action::NULL, nextstate: 931, misc1: 0, misc2: 0 },
    State { sprite: 122, frame: 32769, tics: 4, action: Action::NULL, nextstate: 932, misc1: 0, misc2: 0 },
    State { sprite: 122, frame: 32770, tics: 4, action: Action::NULL, nextstate: 933, misc1: 0, misc2: 0 },
    State { sprite: 122, frame: 32771, tics: 4, action: Action::NULL, nextstate: 930, misc1: 0, misc2: 0 },
    State { sprite: 123, frame: 32768, tics: 4, action: Action::NULL, nextstate: 935, misc1: 0, misc2: 0 },
    State { sprite: 123, frame: 32769, tics: 4, action: Action::NULL, nextstate: 936, misc1: 0, misc2: 0 },
    State { sprite: 123, frame: 32770, tics: 4, action: Action::NULL, nextstate: 937, misc1: 0, misc2: 0 },
    State { sprite: 123, frame: 32771, tics: 4, action: Action::NULL, nextstate: 934, misc1: 0, misc2: 0 },
    State { sprite: 124, frame: 32768, tics: 4, action: Action::NULL, nextstate: 939, misc1: 0, misc2: 0 },
    State { sprite: 124, frame: 32769, tics: 4, action: Action::NULL, nextstate: 940, misc1: 0, misc2: 0 },
    State { sprite: 124, frame: 32770, tics: 4, action: Action::NULL, nextstate: 941, misc1: 0, misc2: 0 },
    State { sprite: 124, frame: 32771, tics: 4, action: Action::NULL, nextstate: 938, misc1: 0, misc2: 0 },
    State { sprite: 125, frame: 32768, tics: 4, action: Action::NULL, nextstate: 943, misc1: 0, misc2: 0 },
    State { sprite: 125, frame: 32769, tics: 4, action: Action::NULL, nextstate: 944, misc1: 0, misc2: 0 },
    State { sprite: 125, frame: 32770, tics: 4, action: Action::NULL, nextstate: 945, misc1: 0, misc2: 0 },
    State { sprite: 125, frame: 32771, tics: 4, action: Action::NULL, nextstate: 942, misc1: 0, misc2: 0 },
    State { sprite: 126, frame: 32768, tics: 4, action: Action::NULL, nextstate: 947, misc1: 0, misc2: 0 },
    State { sprite: 126, frame: 32769, tics: 4, action: Action::NULL, nextstate: 948, misc1: 0, misc2: 0 },
    State { sprite: 126, frame: 32770, tics: 4, action: Action::NULL, nextstate: 949, misc1: 0, misc2: 0 },
    State { sprite: 126, frame: 32771, tics: 4, action: Action::NULL, nextstate: 946, misc1: 0, misc2: 0 },
    State { sprite: 127, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 128, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 129, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 130, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 131, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 132, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 133, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 134, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 135, frame: 0, tics: -1, action: Action::NULL, nextstate: 0, misc1: 0, misc2: 0 },
    State { sprite: 136, frame: 32768, tics: 4, action: Action::NULL, nextstate: 960, misc1: 0, misc2: 0 },
    State { sprite: 136, frame: 32769, tics: 4, action: Action::NULL, nextstate: 961, misc1: 0, misc2: 0 },
    State { sprite: 136, frame: 32770, tics: 4, action: Action::NULL, nextstate: 962, misc1: 0, misc2: 0 },
    State { sprite: 136, frame: 32771, tics: 4, action: Action::NULL, nextstate: 959, misc1: 0, misc2: 0 },
    State { sprite: 137, frame: 32768, tics: 4, action: Action::NULL, nextstate: 964, misc1: 0, misc2: 0 },
    State { sprite: 137, frame: 32769, tics: 4, action: Action::NULL, nextstate: 965, misc1: 0, misc2: 0 },
    State { sprite: 137, frame: 32770, tics: 4, action: Action::NULL, nextstate: 966, misc1: 0, misc2: 0 },
    State { sprite: 137, frame: 32771, tics: 4, action: Action::NULL, nextstate: 963, misc1: 0, misc2: 0 },
];

/// `mobjinfo_t` (info.h).
#[derive(Clone, Copy)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}

/// `mobjinfo[NUMMOBJTYPES]` (info.c).
pub const MOBJINFO: [MobjInfo; NUMMOBJTYPES] = [
    MobjInfo { doomednum: -1, spawnstate: 149, spawnhealth: 100, seestate: 150, seesound: 0, reactiontime: 0, attacksound: 0, painstate: 156, painchance: 255, painsound: 25, meleestate: 0, missilestate: 154, deathstate: 158, xdeathstate: 165, deathsound: 57, speed: 0, radius: 1048576, height: 3670016, mass: 100, damage: 0, activesound: 0, flags: 33557510, raisestate: 0 },
    MobjInfo { doomednum: 3004, spawnstate: 174, spawnhealth: 20, seestate: 176, seesound: 36, reactiontime: 8, attacksound: 1, painstate: 187, painchance: 200, painsound: 27, meleestate: 0, missilestate: 184, deathstate: 189, xdeathstate: 194, deathsound: 59, speed: 8, radius: 1310720, height: 3670016, mass: 100, damage: 0, activesound: 75, flags: 4194310, raisestate: 203 },
    MobjInfo { doomednum: 9, spawnstate: 207, spawnhealth: 30, seestate: 209, seesound: 37, reactiontime: 8, attacksound: 0, painstate: 220, painchance: 170, painsound: 27, meleestate: 0, missilestate: 217, deathstate: 222, xdeathstate: 227, deathsound: 60, speed: 8, radius: 1310720, height: 3670016, mass: 100, damage: 0, activesound: 75, flags: 4194310, raisestate: 236 },
    MobjInfo { doomednum: 64, spawnstate: 241, spawnhealth: 700, seestate: 243, seesound: 48, reactiontime: 8, attacksound: 0, painstate: 269, painchance: 10, painsound: 28, meleestate: 0, missilestate: 255, deathstate: 271, xdeathstate: 0, deathsound: 71, speed: 15, radius: 1310720, height: 3670016, mass: 500, damage: 0, activesound: 80, flags: 4194310, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 281, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 528, raisestate: 0 },
    MobjInfo { doomednum: 66, spawnstate: 321, spawnhealth: 300, seestate: 323, seesound: 106, reactiontime: 8, attacksound: 0, painstate: 343, painchance: 100, painsound: 27, meleestate: 335, missilestate: 339, deathstate: 345, xdeathstate: 0, deathsound: 74, speed: 10, radius: 1310720, height: 3670016, mass: 500, damage: 0, activesound: 105, flags: 4194310, raisestate: 351 },
    MobjInfo { doomednum: -1, spawnstate: 316, spawnhealth: 1000, seestate: 0, seesound: 107, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 318, xdeathstate: 0, deathsound: 82, speed: 655360, radius: 720896, height: 524288, mass: 100, damage: 10, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 311, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 528, raisestate: 0 },
    MobjInfo { doomednum: 67, spawnstate: 362, spawnhealth: 600, seestate: 364, seesound: 49, reactiontime: 8, attacksound: 0, painstate: 386, painchance: 80, painsound: 29, meleestate: 0, missilestate: 376, deathstate: 388, xdeathstate: 0, deathsound: 100, speed: 8, radius: 3145728, height: 4194304, mass: 1000, damage: 0, activesound: 75, flags: 4194310, raisestate: 398 },
    MobjInfo { doomednum: -1, spawnstate: 357, spawnhealth: 1000, seestate: 0, seesound: 16, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 359, xdeathstate: 0, deathsound: 17, speed: 1310720, radius: 393216, height: 524288, mass: 100, damage: 8, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: 65, spawnstate: 406, spawnhealth: 70, seestate: 408, seesound: 37, reactiontime: 8, attacksound: 0, painstate: 420, painchance: 170, painsound: 27, meleestate: 0, missilestate: 416, deathstate: 422, xdeathstate: 429, deathsound: 60, speed: 8, radius: 1310720, height: 3670016, mass: 100, damage: 0, activesound: 75, flags: 4194310, raisestate: 435 },
    MobjInfo { doomednum: 3001, spawnstate: 442, spawnhealth: 60, seestate: 444, seesound: 39, reactiontime: 8, attacksound: 0, painstate: 455, painchance: 200, painsound: 27, meleestate: 452, missilestate: 452, deathstate: 457, xdeathstate: 462, deathsound: 62, speed: 8, radius: 1310720, height: 3670016, mass: 100, damage: 0, activesound: 76, flags: 4194310, raisestate: 470 },
    MobjInfo { doomednum: 3002, spawnstate: 475, spawnhealth: 150, seestate: 477, seesound: 41, reactiontime: 8, attacksound: 52, painstate: 488, painchance: 180, painsound: 26, meleestate: 485, missilestate: 0, deathstate: 490, xdeathstate: 0, deathsound: 64, speed: 10, radius: 1966080, height: 3670016, mass: 400, damage: 0, activesound: 77, flags: 4194310, raisestate: 496 },
    MobjInfo { doomednum: 58, spawnstate: 475, spawnhealth: 150, seestate: 477, seesound: 41, reactiontime: 8, attacksound: 52, painstate: 488, painchance: 180, painsound: 26, meleestate: 485, missilestate: 0, deathstate: 490, xdeathstate: 0, deathsound: 64, speed: 10, radius: 1966080, height: 3670016, mass: 400, damage: 0, activesound: 77, flags: 4456454, raisestate: 496 },
    MobjInfo { doomednum: 3005, spawnstate: 502, spawnhealth: 400, seestate: 503, seesound: 42, reactiontime: 8, attacksound: 0, painstate: 507, painchance: 128, painsound: 26, meleestate: 0, missilestate: 504, deathstate: 510, xdeathstate: 0, deathsound: 65, speed: 8, radius: 2031616, height: 3670016, mass: 400, damage: 0, activesound: 77, flags: 4211206, raisestate: 516 },
    MobjInfo { doomednum: 3003, spawnstate: 527, spawnhealth: 1000, seestate: 529, seesound: 43, reactiontime: 8, attacksound: 0, painstate: 540, painchance: 50, painsound: 26, meleestate: 537, missilestate: 537, deathstate: 542, xdeathstate: 0, deathsound: 67, speed: 8, radius: 1572864, height: 4194304, mass: 1000, damage: 0, activesound: 77, flags: 4194310, raisestate: 549 },
    MobjInfo { doomednum: -1, spawnstate: 522, spawnhealth: 1000, seestate: 0, seesound: 16, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 524, xdeathstate: 0, deathsound: 17, speed: 983040, radius: 393216, height: 524288, mass: 100, damage: 8, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: 69, spawnstate: 556, spawnhealth: 500, seestate: 558, seesound: 47, reactiontime: 8, attacksound: 0, painstate: 569, painchance: 50, painsound: 26, meleestate: 566, missilestate: 566, deathstate: 571, xdeathstate: 0, deathsound: 72, speed: 8, radius: 1572864, height: 4194304, mass: 1000, damage: 0, activesound: 77, flags: 4194310, raisestate: 578 },
    MobjInfo { doomednum: 3006, spawnstate: 585, spawnhealth: 100, seestate: 587, seesound: 0, reactiontime: 8, attacksound: 51, painstate: 593, painchance: 256, painsound: 26, meleestate: 0, missilestate: 589, deathstate: 595, xdeathstate: 0, deathsound: 17, speed: 8, radius: 1048576, height: 3670016, mass: 50, damage: 3, activesound: 77, flags: 16902, raisestate: 0 },
    MobjInfo { doomednum: 7, spawnstate: 601, spawnhealth: 3000, seestate: 603, seesound: 45, reactiontime: 8, attacksound: 2, painstate: 619, painchance: 40, painsound: 26, meleestate: 0, missilestate: 615, deathstate: 621, xdeathstate: 0, deathsound: 69, speed: 12, radius: 8388608, height: 6553600, mass: 1000, damage: 0, activesound: 77, flags: 4194310, raisestate: 0 },
    MobjInfo { doomednum: 68, spawnstate: 632, spawnhealth: 500, seestate: 634, seesound: 46, reactiontime: 8, attacksound: 0, painstate: 651, painchance: 128, painsound: 26, meleestate: 0, missilestate: 647, deathstate: 653, xdeathstate: 0, deathsound: 70, speed: 12, radius: 4194304, height: 4194304, mass: 600, damage: 0, activesound: 78, flags: 4194310, raisestate: 660 },
    MobjInfo { doomednum: 16, spawnstate: 674, spawnhealth: 4000, seestate: 676, seesound: 44, reactiontime: 8, attacksound: 0, painstate: 690, painchance: 20, painsound: 26, meleestate: 0, missilestate: 684, deathstate: 691, xdeathstate: 0, deathsound: 68, speed: 16, radius: 2621440, height: 7208960, mass: 1000, damage: 0, activesound: 77, flags: 4194310, raisestate: 0 },
    MobjInfo { doomednum: 71, spawnstate: 701, spawnhealth: 400, seestate: 702, seesound: 50, reactiontime: 8, attacksound: 0, painstate: 712, painchance: 128, painsound: 30, meleestate: 0, missilestate: 708, deathstate: 714, xdeathstate: 0, deathsound: 73, speed: 8, radius: 2031616, height: 3670016, mass: 400, damage: 0, activesound: 77, flags: 4211206, raisestate: 720 },
    MobjInfo { doomednum: 84, spawnstate: 726, spawnhealth: 50, seestate: 728, seesound: 101, reactiontime: 8, attacksound: 0, painstate: 742, painchance: 170, painsound: 27, meleestate: 0, missilestate: 736, deathstate: 744, xdeathstate: 749, deathsound: 102, speed: 8, radius: 1310720, height: 3670016, mass: 100, damage: 0, activesound: 75, flags: 4194310, raisestate: 758 },
    MobjInfo { doomednum: 72, spawnstate: 763, spawnhealth: 100, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 776, painchance: 256, painsound: 103, meleestate: 0, missilestate: 0, deathstate: 764, xdeathstate: 0, deathsound: 104, speed: 0, radius: 1048576, height: 4718592, mass: 10000000, damage: 0, activesound: 0, flags: 4195078, raisestate: 0 },
    MobjInfo { doomednum: 88, spawnstate: 778, spawnhealth: 250, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 779, painchance: 255, painsound: 97, meleestate: 0, missilestate: 0, deathstate: 780, xdeathstate: 0, deathsound: 98, speed: 0, radius: 1048576, height: 1048576, mass: 10000000, damage: 0, activesound: 0, flags: 6, raisestate: 0 },
    MobjInfo { doomednum: 89, spawnstate: 784, spawnhealth: 1000, seestate: 785, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 2097152, mass: 100, damage: 0, activesound: 0, flags: 24, raisestate: 0 },
    MobjInfo { doomednum: 87, spawnstate: 0, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 2097152, mass: 100, damage: 0, activesound: 0, flags: 24, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 787, spawnhealth: 1000, seestate: 0, seesound: 94, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 17, speed: 655360, radius: 393216, height: 2097152, mass: 100, damage: 3, activesound: 0, flags: 71184, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 791, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 528, raisestate: 0 },
    MobjInfo { doomednum: 2035, spawnstate: 806, spawnhealth: 20, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 808, xdeathstate: 0, deathsound: 82, speed: 0, radius: 655360, height: 2752512, mass: 100, damage: 0, activesound: 0, flags: 524294, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 97, spawnhealth: 1000, seestate: 0, seesound: 16, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 99, xdeathstate: 0, deathsound: 17, speed: 655360, radius: 393216, height: 524288, mass: 100, damage: 3, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 102, spawnhealth: 1000, seestate: 0, seesound: 16, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 104, xdeathstate: 0, deathsound: 17, speed: 655360, radius: 393216, height: 524288, mass: 100, damage: 5, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 114, spawnhealth: 1000, seestate: 0, seesound: 14, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 127, xdeathstate: 0, deathsound: 82, speed: 1310720, radius: 720896, height: 524288, mass: 100, damage: 20, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 107, spawnhealth: 1000, seestate: 0, seesound: 8, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 109, xdeathstate: 0, deathsound: 17, speed: 1638400, radius: 851968, height: 524288, mass: 100, damage: 5, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 115, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 117, xdeathstate: 0, deathsound: 15, speed: 1638400, radius: 851968, height: 524288, mass: 100, damage: 100, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 667, spawnhealth: 1000, seestate: 0, seesound: 8, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 669, xdeathstate: 0, deathsound: 17, speed: 1638400, radius: 851968, height: 524288, mass: 100, damage: 5, activesound: 0, flags: 67088, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 93, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 528, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 90, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 16, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 130, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 528, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 142, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 528, raisestate: 0 },
    MobjInfo { doomednum: 14, spawnstate: 0, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 24, raisestate: 0 },
    MobjInfo { doomednum: -1, spawnstate: 123, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 528, raisestate: 0 },
    MobjInfo { doomednum: 2018, spawnstate: 802, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2019, spawnstate: 804, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2014, spawnstate: 816, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 2015, spawnstate: 822, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 5, spawnstate: 828, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 33554433, raisestate: 0 },
    MobjInfo { doomednum: 13, spawnstate: 830, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 33554433, raisestate: 0 },
    MobjInfo { doomednum: 6, spawnstate: 832, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 33554433, raisestate: 0 },
    MobjInfo { doomednum: 39, spawnstate: 838, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 33554433, raisestate: 0 },
    MobjInfo { doomednum: 38, spawnstate: 836, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 33554433, raisestate: 0 },
    MobjInfo { doomednum: 40, spawnstate: 834, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 33554433, raisestate: 0 },
    MobjInfo { doomednum: 2011, spawnstate: 840, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2012, spawnstate: 841, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2013, spawnstate: 842, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 2022, spawnstate: 848, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 2023, spawnstate: 852, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 2024, spawnstate: 853, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 2025, spawnstate: 861, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2026, spawnstate: 862, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 2045, spawnstate: 868, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 83, spawnstate: 857, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 8388609, raisestate: 0 },
    MobjInfo { doomednum: 2007, spawnstate: 870, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2048, spawnstate: 871, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2010, spawnstate: 872, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2046, spawnstate: 873, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2047, spawnstate: 874, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 17, spawnstate: 875, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2008, spawnstate: 876, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2049, spawnstate: 877, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 8, spawnstate: 878, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2006, spawnstate: 879, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2002, spawnstate: 880, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2005, spawnstate: 881, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2003, spawnstate: 882, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2004, spawnstate: 883, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 2001, spawnstate: 884, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 82, spawnstate: 885, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 1, raisestate: 0 },
    MobjInfo { doomednum: 85, spawnstate: 959, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 86, spawnstate: 963, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 2028, spawnstate: 886, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 30, spawnstate: 907, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 31, spawnstate: 908, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 32, spawnstate: 909, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 33, spawnstate: 910, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 37, spawnstate: 913, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 36, spawnstate: 924, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 41, spawnstate: 917, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 42, spawnstate: 921, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 43, spawnstate: 914, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 44, spawnstate: 926, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 45, spawnstate: 930, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 46, spawnstate: 934, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 55, spawnstate: 938, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 56, spawnstate: 942, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 57, spawnstate: 946, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 47, spawnstate: 906, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 48, spawnstate: 916, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 34, spawnstate: 911, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 35, spawnstate: 912, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 49, spawnstate: 888, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 4456448, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 50, spawnstate: 902, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 5505024, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 51, spawnstate: 903, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 5505024, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 52, spawnstate: 904, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 4456448, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 53, spawnstate: 905, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 3407872, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 59, spawnstate: 902, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 5505024, mass: 100, damage: 0, activesound: 0, flags: 768, raisestate: 0 },
    MobjInfo { doomednum: 60, spawnstate: 904, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 4456448, mass: 100, damage: 0, activesound: 0, flags: 768, raisestate: 0 },
    MobjInfo { doomednum: 61, spawnstate: 903, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 3407872, mass: 100, damage: 0, activesound: 0, flags: 768, raisestate: 0 },
    MobjInfo { doomednum: 62, spawnstate: 905, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 3407872, mass: 100, damage: 0, activesound: 0, flags: 768, raisestate: 0 },
    MobjInfo { doomednum: 63, spawnstate: 888, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 4456448, mass: 100, damage: 0, activesound: 0, flags: 768, raisestate: 0 },
    MobjInfo { doomednum: 22, spawnstate: 515, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 15, spawnstate: 164, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 18, spawnstate: 193, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 21, spawnstate: 495, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 23, spawnstate: 600, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 20, spawnstate: 461, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 19, spawnstate: 226, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 10, spawnstate: 173, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 12, spawnstate: 173, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 28, spawnstate: 894, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 24, spawnstate: 895, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 0, raisestate: 0 },
    MobjInfo { doomednum: 27, spawnstate: 896, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 29, spawnstate: 897, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 25, spawnstate: 899, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 26, spawnstate: 900, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 54, spawnstate: 915, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 2097152, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 70, spawnstate: 813, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 2, raisestate: 0 },
    MobjInfo { doomednum: 73, spawnstate: 950, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 5767168, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 74, spawnstate: 951, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 5767168, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 75, spawnstate: 952, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 4194304, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 76, spawnstate: 953, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 4194304, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 77, spawnstate: 954, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 4194304, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 78, spawnstate: 955, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1048576, height: 4194304, mass: 100, damage: 0, activesound: 0, flags: 770, raisestate: 0 },
    MobjInfo { doomednum: 79, spawnstate: 956, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 16, raisestate: 0 },
    MobjInfo { doomednum: 80, spawnstate: 957, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 16, raisestate: 0 },
    MobjInfo { doomednum: 81, spawnstate: 958, spawnhealth: 1000, seestate: 0, seesound: 0, reactiontime: 8, attacksound: 0, painstate: 0, painchance: 0, painsound: 0, meleestate: 0, missilestate: 0, deathstate: 0, xdeathstate: 0, deathsound: 0, speed: 0, radius: 1310720, height: 1048576, mass: 100, damage: 0, activesound: 0, flags: 16, raisestate: 0 },
];

/// `mobjflag_t` (p_mobj.h): the MF_* flags (explicit values).
pub const MF_SPECIAL: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_TRANSSHIFT: i32 = 26;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_DROPOFF: i32 = 1024;
pub const MF_PICKUP: i32 = 2048;
pub const MF_NOCLIP: i32 = 4096;
pub const MF_SLIDE: i32 = 8192;
pub const MF_FLOAT: i32 = 16384;
pub const MF_TELEPORT: i32 = 32768;
pub const MF_MISSILE: i32 = 65536;
pub const MF_DROPPED: i32 = 131072;
pub const MF_SHADOW: i32 = 262144;
pub const MF_NOBLOOD: i32 = 524288;
pub const MF_CORPSE: i32 = 1048576;
pub const MF_INFLOAT: i32 = 2097152;
pub const MF_COUNTKILL: i32 = 4194304;
pub const MF_COUNTITEM: i32 = 8388608;
pub const MF_SKULLFLY: i32 = 16777216;
pub const MF_NOTDMATCH: i32 = 33554432;
pub const MF_TRANSLATION: i32 = 201326592;

/// `statenum_t` (info.h): state indices.
pub const S_NULL: u16 = 0;
pub const S_LIGHTDONE: u16 = 1;
pub const S_PUNCH: u16 = 2;
pub const S_PUNCHDOWN: u16 = 3;
pub const S_PUNCHUP: u16 = 4;
pub const S_PUNCH1: u16 = 5;
pub const S_PUNCH2: u16 = 6;
pub const S_PUNCH3: u16 = 7;
pub const S_PUNCH4: u16 = 8;
pub const S_PUNCH5: u16 = 9;
pub const S_PISTOL: u16 = 10;
pub const S_PISTOLDOWN: u16 = 11;
pub const S_PISTOLUP: u16 = 12;
pub const S_PISTOL1: u16 = 13;
pub const S_PISTOL2: u16 = 14;
pub const S_PISTOL3: u16 = 15;
pub const S_PISTOL4: u16 = 16;
pub const S_PISTOLFLASH: u16 = 17;
pub const S_SGUN: u16 = 18;
pub const S_SGUNDOWN: u16 = 19;
pub const S_SGUNUP: u16 = 20;
pub const S_SGUN1: u16 = 21;
pub const S_SGUN2: u16 = 22;
pub const S_SGUN3: u16 = 23;
pub const S_SGUN4: u16 = 24;
pub const S_SGUN5: u16 = 25;
pub const S_SGUN6: u16 = 26;
pub const S_SGUN7: u16 = 27;
pub const S_SGUN8: u16 = 28;
pub const S_SGUN9: u16 = 29;
pub const S_SGUNFLASH1: u16 = 30;
pub const S_SGUNFLASH2: u16 = 31;
pub const S_DSGUN: u16 = 32;
pub const S_DSGUNDOWN: u16 = 33;
pub const S_DSGUNUP: u16 = 34;
pub const S_DSGUN1: u16 = 35;
pub const S_DSGUN2: u16 = 36;
pub const S_DSGUN3: u16 = 37;
pub const S_DSGUN4: u16 = 38;
pub const S_DSGUN5: u16 = 39;
pub const S_DSGUN6: u16 = 40;
pub const S_DSGUN7: u16 = 41;
pub const S_DSGUN8: u16 = 42;
pub const S_DSGUN9: u16 = 43;
pub const S_DSGUN10: u16 = 44;
pub const S_DSNR1: u16 = 45;
pub const S_DSNR2: u16 = 46;
pub const S_DSGUNFLASH1: u16 = 47;
pub const S_DSGUNFLASH2: u16 = 48;
pub const S_CHAIN: u16 = 49;
pub const S_CHAINDOWN: u16 = 50;
pub const S_CHAINUP: u16 = 51;
pub const S_CHAIN1: u16 = 52;
pub const S_CHAIN2: u16 = 53;
pub const S_CHAIN3: u16 = 54;
pub const S_CHAINFLASH1: u16 = 55;
pub const S_CHAINFLASH2: u16 = 56;
pub const S_MISSILE: u16 = 57;
pub const S_MISSILEDOWN: u16 = 58;
pub const S_MISSILEUP: u16 = 59;
pub const S_MISSILE1: u16 = 60;
pub const S_MISSILE2: u16 = 61;
pub const S_MISSILE3: u16 = 62;
pub const S_MISSILEFLASH1: u16 = 63;
pub const S_MISSILEFLASH2: u16 = 64;
pub const S_MISSILEFLASH3: u16 = 65;
pub const S_MISSILEFLASH4: u16 = 66;
pub const S_SAW: u16 = 67;
pub const S_SAWB: u16 = 68;
pub const S_SAWDOWN: u16 = 69;
pub const S_SAWUP: u16 = 70;
pub const S_SAW1: u16 = 71;
pub const S_SAW2: u16 = 72;
pub const S_SAW3: u16 = 73;
pub const S_PLASMA: u16 = 74;
pub const S_PLASMADOWN: u16 = 75;
pub const S_PLASMAUP: u16 = 76;
pub const S_PLASMA1: u16 = 77;
pub const S_PLASMA2: u16 = 78;
pub const S_PLASMAFLASH1: u16 = 79;
pub const S_PLASMAFLASH2: u16 = 80;
pub const S_BFG: u16 = 81;
pub const S_BFGDOWN: u16 = 82;
pub const S_BFGUP: u16 = 83;
pub const S_BFG1: u16 = 84;
pub const S_BFG2: u16 = 85;
pub const S_BFG3: u16 = 86;
pub const S_BFG4: u16 = 87;
pub const S_BFGFLASH1: u16 = 88;
pub const S_BFGFLASH2: u16 = 89;
pub const S_BLOOD1: u16 = 90;
pub const S_BLOOD2: u16 = 91;
pub const S_BLOOD3: u16 = 92;
pub const S_PUFF1: u16 = 93;
pub const S_PUFF2: u16 = 94;
pub const S_PUFF3: u16 = 95;
pub const S_PUFF4: u16 = 96;
pub const S_TBALL1: u16 = 97;
pub const S_TBALL2: u16 = 98;
pub const S_TBALLX1: u16 = 99;
pub const S_TBALLX2: u16 = 100;
pub const S_TBALLX3: u16 = 101;
pub const S_RBALL1: u16 = 102;
pub const S_RBALL2: u16 = 103;
pub const S_RBALLX1: u16 = 104;
pub const S_RBALLX2: u16 = 105;
pub const S_RBALLX3: u16 = 106;
pub const S_PLASBALL: u16 = 107;
pub const S_PLASBALL2: u16 = 108;
pub const S_PLASEXP: u16 = 109;
pub const S_PLASEXP2: u16 = 110;
pub const S_PLASEXP3: u16 = 111;
pub const S_PLASEXP4: u16 = 112;
pub const S_PLASEXP5: u16 = 113;
pub const S_ROCKET: u16 = 114;
pub const S_BFGSHOT: u16 = 115;
pub const S_BFGSHOT2: u16 = 116;
pub const S_BFGLAND: u16 = 117;
pub const S_BFGLAND2: u16 = 118;
pub const S_BFGLAND3: u16 = 119;
pub const S_BFGLAND4: u16 = 120;
pub const S_BFGLAND5: u16 = 121;
pub const S_BFGLAND6: u16 = 122;
pub const S_BFGEXP: u16 = 123;
pub const S_BFGEXP2: u16 = 124;
pub const S_BFGEXP3: u16 = 125;
pub const S_BFGEXP4: u16 = 126;
pub const S_EXPLODE1: u16 = 127;
pub const S_EXPLODE2: u16 = 128;
pub const S_EXPLODE3: u16 = 129;
pub const S_TFOG: u16 = 130;
pub const S_TFOG01: u16 = 131;
pub const S_TFOG02: u16 = 132;
pub const S_TFOG2: u16 = 133;
pub const S_TFOG3: u16 = 134;
pub const S_TFOG4: u16 = 135;
pub const S_TFOG5: u16 = 136;
pub const S_TFOG6: u16 = 137;
pub const S_TFOG7: u16 = 138;
pub const S_TFOG8: u16 = 139;
pub const S_TFOG9: u16 = 140;
pub const S_TFOG10: u16 = 141;
pub const S_IFOG: u16 = 142;
pub const S_IFOG01: u16 = 143;
pub const S_IFOG02: u16 = 144;
pub const S_IFOG2: u16 = 145;
pub const S_IFOG3: u16 = 146;
pub const S_IFOG4: u16 = 147;
pub const S_IFOG5: u16 = 148;
pub const S_PLAY: u16 = 149;
pub const S_PLAY_RUN1: u16 = 150;
pub const S_PLAY_RUN2: u16 = 151;
pub const S_PLAY_RUN3: u16 = 152;
pub const S_PLAY_RUN4: u16 = 153;
pub const S_PLAY_ATK1: u16 = 154;
pub const S_PLAY_ATK2: u16 = 155;
pub const S_PLAY_PAIN: u16 = 156;
pub const S_PLAY_PAIN2: u16 = 157;
pub const S_PLAY_DIE1: u16 = 158;
pub const S_PLAY_DIE2: u16 = 159;
pub const S_PLAY_DIE3: u16 = 160;
pub const S_PLAY_DIE4: u16 = 161;
pub const S_PLAY_DIE5: u16 = 162;
pub const S_PLAY_DIE6: u16 = 163;
pub const S_PLAY_DIE7: u16 = 164;
pub const S_PLAY_XDIE1: u16 = 165;
pub const S_PLAY_XDIE2: u16 = 166;
pub const S_PLAY_XDIE3: u16 = 167;
pub const S_PLAY_XDIE4: u16 = 168;
pub const S_PLAY_XDIE5: u16 = 169;
pub const S_PLAY_XDIE6: u16 = 170;
pub const S_PLAY_XDIE7: u16 = 171;
pub const S_PLAY_XDIE8: u16 = 172;
pub const S_PLAY_XDIE9: u16 = 173;
pub const S_POSS_STND: u16 = 174;
pub const S_POSS_STND2: u16 = 175;
pub const S_POSS_RUN1: u16 = 176;
pub const S_POSS_RUN2: u16 = 177;
pub const S_POSS_RUN3: u16 = 178;
pub const S_POSS_RUN4: u16 = 179;
pub const S_POSS_RUN5: u16 = 180;
pub const S_POSS_RUN6: u16 = 181;
pub const S_POSS_RUN7: u16 = 182;
pub const S_POSS_RUN8: u16 = 183;
pub const S_POSS_ATK1: u16 = 184;
pub const S_POSS_ATK2: u16 = 185;
pub const S_POSS_ATK3: u16 = 186;
pub const S_POSS_PAIN: u16 = 187;
pub const S_POSS_PAIN2: u16 = 188;
pub const S_POSS_DIE1: u16 = 189;
pub const S_POSS_DIE2: u16 = 190;
pub const S_POSS_DIE3: u16 = 191;
pub const S_POSS_DIE4: u16 = 192;
pub const S_POSS_DIE5: u16 = 193;
pub const S_POSS_XDIE1: u16 = 194;
pub const S_POSS_XDIE2: u16 = 195;
pub const S_POSS_XDIE3: u16 = 196;
pub const S_POSS_XDIE4: u16 = 197;
pub const S_POSS_XDIE5: u16 = 198;
pub const S_POSS_XDIE6: u16 = 199;
pub const S_POSS_XDIE7: u16 = 200;
pub const S_POSS_XDIE8: u16 = 201;
pub const S_POSS_XDIE9: u16 = 202;
pub const S_POSS_RAISE1: u16 = 203;
pub const S_POSS_RAISE2: u16 = 204;
pub const S_POSS_RAISE3: u16 = 205;
pub const S_POSS_RAISE4: u16 = 206;
pub const S_SPOS_STND: u16 = 207;
pub const S_SPOS_STND2: u16 = 208;
pub const S_SPOS_RUN1: u16 = 209;
pub const S_SPOS_RUN2: u16 = 210;
pub const S_SPOS_RUN3: u16 = 211;
pub const S_SPOS_RUN4: u16 = 212;
pub const S_SPOS_RUN5: u16 = 213;
pub const S_SPOS_RUN6: u16 = 214;
pub const S_SPOS_RUN7: u16 = 215;
pub const S_SPOS_RUN8: u16 = 216;
pub const S_SPOS_ATK1: u16 = 217;
pub const S_SPOS_ATK2: u16 = 218;
pub const S_SPOS_ATK3: u16 = 219;
pub const S_SPOS_PAIN: u16 = 220;
pub const S_SPOS_PAIN2: u16 = 221;
pub const S_SPOS_DIE1: u16 = 222;
pub const S_SPOS_DIE2: u16 = 223;
pub const S_SPOS_DIE3: u16 = 224;
pub const S_SPOS_DIE4: u16 = 225;
pub const S_SPOS_DIE5: u16 = 226;
pub const S_SPOS_XDIE1: u16 = 227;
pub const S_SPOS_XDIE2: u16 = 228;
pub const S_SPOS_XDIE3: u16 = 229;
pub const S_SPOS_XDIE4: u16 = 230;
pub const S_SPOS_XDIE5: u16 = 231;
pub const S_SPOS_XDIE6: u16 = 232;
pub const S_SPOS_XDIE7: u16 = 233;
pub const S_SPOS_XDIE8: u16 = 234;
pub const S_SPOS_XDIE9: u16 = 235;
pub const S_SPOS_RAISE1: u16 = 236;
pub const S_SPOS_RAISE2: u16 = 237;
pub const S_SPOS_RAISE3: u16 = 238;
pub const S_SPOS_RAISE4: u16 = 239;
pub const S_SPOS_RAISE5: u16 = 240;
pub const S_VILE_STND: u16 = 241;
pub const S_VILE_STND2: u16 = 242;
pub const S_VILE_RUN1: u16 = 243;
pub const S_VILE_RUN2: u16 = 244;
pub const S_VILE_RUN3: u16 = 245;
pub const S_VILE_RUN4: u16 = 246;
pub const S_VILE_RUN5: u16 = 247;
pub const S_VILE_RUN6: u16 = 248;
pub const S_VILE_RUN7: u16 = 249;
pub const S_VILE_RUN8: u16 = 250;
pub const S_VILE_RUN9: u16 = 251;
pub const S_VILE_RUN10: u16 = 252;
pub const S_VILE_RUN11: u16 = 253;
pub const S_VILE_RUN12: u16 = 254;
pub const S_VILE_ATK1: u16 = 255;
pub const S_VILE_ATK2: u16 = 256;
pub const S_VILE_ATK3: u16 = 257;
pub const S_VILE_ATK4: u16 = 258;
pub const S_VILE_ATK5: u16 = 259;
pub const S_VILE_ATK6: u16 = 260;
pub const S_VILE_ATK7: u16 = 261;
pub const S_VILE_ATK8: u16 = 262;
pub const S_VILE_ATK9: u16 = 263;
pub const S_VILE_ATK10: u16 = 264;
pub const S_VILE_ATK11: u16 = 265;
pub const S_VILE_HEAL1: u16 = 266;
pub const S_VILE_HEAL2: u16 = 267;
pub const S_VILE_HEAL3: u16 = 268;
pub const S_VILE_PAIN: u16 = 269;
pub const S_VILE_PAIN2: u16 = 270;
pub const S_VILE_DIE1: u16 = 271;
pub const S_VILE_DIE2: u16 = 272;
pub const S_VILE_DIE3: u16 = 273;
pub const S_VILE_DIE4: u16 = 274;
pub const S_VILE_DIE5: u16 = 275;
pub const S_VILE_DIE6: u16 = 276;
pub const S_VILE_DIE7: u16 = 277;
pub const S_VILE_DIE8: u16 = 278;
pub const S_VILE_DIE9: u16 = 279;
pub const S_VILE_DIE10: u16 = 280;
pub const S_FIRE1: u16 = 281;
pub const S_FIRE2: u16 = 282;
pub const S_FIRE3: u16 = 283;
pub const S_FIRE4: u16 = 284;
pub const S_FIRE5: u16 = 285;
pub const S_FIRE6: u16 = 286;
pub const S_FIRE7: u16 = 287;
pub const S_FIRE8: u16 = 288;
pub const S_FIRE9: u16 = 289;
pub const S_FIRE10: u16 = 290;
pub const S_FIRE11: u16 = 291;
pub const S_FIRE12: u16 = 292;
pub const S_FIRE13: u16 = 293;
pub const S_FIRE14: u16 = 294;
pub const S_FIRE15: u16 = 295;
pub const S_FIRE16: u16 = 296;
pub const S_FIRE17: u16 = 297;
pub const S_FIRE18: u16 = 298;
pub const S_FIRE19: u16 = 299;
pub const S_FIRE20: u16 = 300;
pub const S_FIRE21: u16 = 301;
pub const S_FIRE22: u16 = 302;
pub const S_FIRE23: u16 = 303;
pub const S_FIRE24: u16 = 304;
pub const S_FIRE25: u16 = 305;
pub const S_FIRE26: u16 = 306;
pub const S_FIRE27: u16 = 307;
pub const S_FIRE28: u16 = 308;
pub const S_FIRE29: u16 = 309;
pub const S_FIRE30: u16 = 310;
pub const S_SMOKE1: u16 = 311;
pub const S_SMOKE2: u16 = 312;
pub const S_SMOKE3: u16 = 313;
pub const S_SMOKE4: u16 = 314;
pub const S_SMOKE5: u16 = 315;
pub const S_TRACER: u16 = 316;
pub const S_TRACER2: u16 = 317;
pub const S_TRACEEXP1: u16 = 318;
pub const S_TRACEEXP2: u16 = 319;
pub const S_TRACEEXP3: u16 = 320;
pub const S_SKEL_STND: u16 = 321;
pub const S_SKEL_STND2: u16 = 322;
pub const S_SKEL_RUN1: u16 = 323;
pub const S_SKEL_RUN2: u16 = 324;
pub const S_SKEL_RUN3: u16 = 325;
pub const S_SKEL_RUN4: u16 = 326;
pub const S_SKEL_RUN5: u16 = 327;
pub const S_SKEL_RUN6: u16 = 328;
pub const S_SKEL_RUN7: u16 = 329;
pub const S_SKEL_RUN8: u16 = 330;
pub const S_SKEL_RUN9: u16 = 331;
pub const S_SKEL_RUN10: u16 = 332;
pub const S_SKEL_RUN11: u16 = 333;
pub const S_SKEL_RUN12: u16 = 334;
pub const S_SKEL_FIST1: u16 = 335;
pub const S_SKEL_FIST2: u16 = 336;
pub const S_SKEL_FIST3: u16 = 337;
pub const S_SKEL_FIST4: u16 = 338;
pub const S_SKEL_MISS1: u16 = 339;
pub const S_SKEL_MISS2: u16 = 340;
pub const S_SKEL_MISS3: u16 = 341;
pub const S_SKEL_MISS4: u16 = 342;
pub const S_SKEL_PAIN: u16 = 343;
pub const S_SKEL_PAIN2: u16 = 344;
pub const S_SKEL_DIE1: u16 = 345;
pub const S_SKEL_DIE2: u16 = 346;
pub const S_SKEL_DIE3: u16 = 347;
pub const S_SKEL_DIE4: u16 = 348;
pub const S_SKEL_DIE5: u16 = 349;
pub const S_SKEL_DIE6: u16 = 350;
pub const S_SKEL_RAISE1: u16 = 351;
pub const S_SKEL_RAISE2: u16 = 352;
pub const S_SKEL_RAISE3: u16 = 353;
pub const S_SKEL_RAISE4: u16 = 354;
pub const S_SKEL_RAISE5: u16 = 355;
pub const S_SKEL_RAISE6: u16 = 356;
pub const S_FATSHOT1: u16 = 357;
pub const S_FATSHOT2: u16 = 358;
pub const S_FATSHOTX1: u16 = 359;
pub const S_FATSHOTX2: u16 = 360;
pub const S_FATSHOTX3: u16 = 361;
pub const S_FATT_STND: u16 = 362;
pub const S_FATT_STND2: u16 = 363;
pub const S_FATT_RUN1: u16 = 364;
pub const S_FATT_RUN2: u16 = 365;
pub const S_FATT_RUN3: u16 = 366;
pub const S_FATT_RUN4: u16 = 367;
pub const S_FATT_RUN5: u16 = 368;
pub const S_FATT_RUN6: u16 = 369;
pub const S_FATT_RUN7: u16 = 370;
pub const S_FATT_RUN8: u16 = 371;
pub const S_FATT_RUN9: u16 = 372;
pub const S_FATT_RUN10: u16 = 373;
pub const S_FATT_RUN11: u16 = 374;
pub const S_FATT_RUN12: u16 = 375;
pub const S_FATT_ATK1: u16 = 376;
pub const S_FATT_ATK2: u16 = 377;
pub const S_FATT_ATK3: u16 = 378;
pub const S_FATT_ATK4: u16 = 379;
pub const S_FATT_ATK5: u16 = 380;
pub const S_FATT_ATK6: u16 = 381;
pub const S_FATT_ATK7: u16 = 382;
pub const S_FATT_ATK8: u16 = 383;
pub const S_FATT_ATK9: u16 = 384;
pub const S_FATT_ATK10: u16 = 385;
pub const S_FATT_PAIN: u16 = 386;
pub const S_FATT_PAIN2: u16 = 387;
pub const S_FATT_DIE1: u16 = 388;
pub const S_FATT_DIE2: u16 = 389;
pub const S_FATT_DIE3: u16 = 390;
pub const S_FATT_DIE4: u16 = 391;
pub const S_FATT_DIE5: u16 = 392;
pub const S_FATT_DIE6: u16 = 393;
pub const S_FATT_DIE7: u16 = 394;
pub const S_FATT_DIE8: u16 = 395;
pub const S_FATT_DIE9: u16 = 396;
pub const S_FATT_DIE10: u16 = 397;
pub const S_FATT_RAISE1: u16 = 398;
pub const S_FATT_RAISE2: u16 = 399;
pub const S_FATT_RAISE3: u16 = 400;
pub const S_FATT_RAISE4: u16 = 401;
pub const S_FATT_RAISE5: u16 = 402;
pub const S_FATT_RAISE6: u16 = 403;
pub const S_FATT_RAISE7: u16 = 404;
pub const S_FATT_RAISE8: u16 = 405;
pub const S_CPOS_STND: u16 = 406;
pub const S_CPOS_STND2: u16 = 407;
pub const S_CPOS_RUN1: u16 = 408;
pub const S_CPOS_RUN2: u16 = 409;
pub const S_CPOS_RUN3: u16 = 410;
pub const S_CPOS_RUN4: u16 = 411;
pub const S_CPOS_RUN5: u16 = 412;
pub const S_CPOS_RUN6: u16 = 413;
pub const S_CPOS_RUN7: u16 = 414;
pub const S_CPOS_RUN8: u16 = 415;
pub const S_CPOS_ATK1: u16 = 416;
pub const S_CPOS_ATK2: u16 = 417;
pub const S_CPOS_ATK3: u16 = 418;
pub const S_CPOS_ATK4: u16 = 419;
pub const S_CPOS_PAIN: u16 = 420;
pub const S_CPOS_PAIN2: u16 = 421;
pub const S_CPOS_DIE1: u16 = 422;
pub const S_CPOS_DIE2: u16 = 423;
pub const S_CPOS_DIE3: u16 = 424;
pub const S_CPOS_DIE4: u16 = 425;
pub const S_CPOS_DIE5: u16 = 426;
pub const S_CPOS_DIE6: u16 = 427;
pub const S_CPOS_DIE7: u16 = 428;
pub const S_CPOS_XDIE1: u16 = 429;
pub const S_CPOS_XDIE2: u16 = 430;
pub const S_CPOS_XDIE3: u16 = 431;
pub const S_CPOS_XDIE4: u16 = 432;
pub const S_CPOS_XDIE5: u16 = 433;
pub const S_CPOS_XDIE6: u16 = 434;
pub const S_CPOS_RAISE1: u16 = 435;
pub const S_CPOS_RAISE2: u16 = 436;
pub const S_CPOS_RAISE3: u16 = 437;
pub const S_CPOS_RAISE4: u16 = 438;
pub const S_CPOS_RAISE5: u16 = 439;
pub const S_CPOS_RAISE6: u16 = 440;
pub const S_CPOS_RAISE7: u16 = 441;
pub const S_TROO_STND: u16 = 442;
pub const S_TROO_STND2: u16 = 443;
pub const S_TROO_RUN1: u16 = 444;
pub const S_TROO_RUN2: u16 = 445;
pub const S_TROO_RUN3: u16 = 446;
pub const S_TROO_RUN4: u16 = 447;
pub const S_TROO_RUN5: u16 = 448;
pub const S_TROO_RUN6: u16 = 449;
pub const S_TROO_RUN7: u16 = 450;
pub const S_TROO_RUN8: u16 = 451;
pub const S_TROO_ATK1: u16 = 452;
pub const S_TROO_ATK2: u16 = 453;
pub const S_TROO_ATK3: u16 = 454;
pub const S_TROO_PAIN: u16 = 455;
pub const S_TROO_PAIN2: u16 = 456;
pub const S_TROO_DIE1: u16 = 457;
pub const S_TROO_DIE2: u16 = 458;
pub const S_TROO_DIE3: u16 = 459;
pub const S_TROO_DIE4: u16 = 460;
pub const S_TROO_DIE5: u16 = 461;
pub const S_TROO_XDIE1: u16 = 462;
pub const S_TROO_XDIE2: u16 = 463;
pub const S_TROO_XDIE3: u16 = 464;
pub const S_TROO_XDIE4: u16 = 465;
pub const S_TROO_XDIE5: u16 = 466;
pub const S_TROO_XDIE6: u16 = 467;
pub const S_TROO_XDIE7: u16 = 468;
pub const S_TROO_XDIE8: u16 = 469;
pub const S_TROO_RAISE1: u16 = 470;
pub const S_TROO_RAISE2: u16 = 471;
pub const S_TROO_RAISE3: u16 = 472;
pub const S_TROO_RAISE4: u16 = 473;
pub const S_TROO_RAISE5: u16 = 474;
pub const S_SARG_STND: u16 = 475;
pub const S_SARG_STND2: u16 = 476;
pub const S_SARG_RUN1: u16 = 477;
pub const S_SARG_RUN2: u16 = 478;
pub const S_SARG_RUN3: u16 = 479;
pub const S_SARG_RUN4: u16 = 480;
pub const S_SARG_RUN5: u16 = 481;
pub const S_SARG_RUN6: u16 = 482;
pub const S_SARG_RUN7: u16 = 483;
pub const S_SARG_RUN8: u16 = 484;
pub const S_SARG_ATK1: u16 = 485;
pub const S_SARG_ATK2: u16 = 486;
pub const S_SARG_ATK3: u16 = 487;
pub const S_SARG_PAIN: u16 = 488;
pub const S_SARG_PAIN2: u16 = 489;
pub const S_SARG_DIE1: u16 = 490;
pub const S_SARG_DIE2: u16 = 491;
pub const S_SARG_DIE3: u16 = 492;
pub const S_SARG_DIE4: u16 = 493;
pub const S_SARG_DIE5: u16 = 494;
pub const S_SARG_DIE6: u16 = 495;
pub const S_SARG_RAISE1: u16 = 496;
pub const S_SARG_RAISE2: u16 = 497;
pub const S_SARG_RAISE3: u16 = 498;
pub const S_SARG_RAISE4: u16 = 499;
pub const S_SARG_RAISE5: u16 = 500;
pub const S_SARG_RAISE6: u16 = 501;
pub const S_HEAD_STND: u16 = 502;
pub const S_HEAD_RUN1: u16 = 503;
pub const S_HEAD_ATK1: u16 = 504;
pub const S_HEAD_ATK2: u16 = 505;
pub const S_HEAD_ATK3: u16 = 506;
pub const S_HEAD_PAIN: u16 = 507;
pub const S_HEAD_PAIN2: u16 = 508;
pub const S_HEAD_PAIN3: u16 = 509;
pub const S_HEAD_DIE1: u16 = 510;
pub const S_HEAD_DIE2: u16 = 511;
pub const S_HEAD_DIE3: u16 = 512;
pub const S_HEAD_DIE4: u16 = 513;
pub const S_HEAD_DIE5: u16 = 514;
pub const S_HEAD_DIE6: u16 = 515;
pub const S_HEAD_RAISE1: u16 = 516;
pub const S_HEAD_RAISE2: u16 = 517;
pub const S_HEAD_RAISE3: u16 = 518;
pub const S_HEAD_RAISE4: u16 = 519;
pub const S_HEAD_RAISE5: u16 = 520;
pub const S_HEAD_RAISE6: u16 = 521;
pub const S_BRBALL1: u16 = 522;
pub const S_BRBALL2: u16 = 523;
pub const S_BRBALLX1: u16 = 524;
pub const S_BRBALLX2: u16 = 525;
pub const S_BRBALLX3: u16 = 526;
pub const S_BOSS_STND: u16 = 527;
pub const S_BOSS_STND2: u16 = 528;
pub const S_BOSS_RUN1: u16 = 529;
pub const S_BOSS_RUN2: u16 = 530;
pub const S_BOSS_RUN3: u16 = 531;
pub const S_BOSS_RUN4: u16 = 532;
pub const S_BOSS_RUN5: u16 = 533;
pub const S_BOSS_RUN6: u16 = 534;
pub const S_BOSS_RUN7: u16 = 535;
pub const S_BOSS_RUN8: u16 = 536;
pub const S_BOSS_ATK1: u16 = 537;
pub const S_BOSS_ATK2: u16 = 538;
pub const S_BOSS_ATK3: u16 = 539;
pub const S_BOSS_PAIN: u16 = 540;
pub const S_BOSS_PAIN2: u16 = 541;
pub const S_BOSS_DIE1: u16 = 542;
pub const S_BOSS_DIE2: u16 = 543;
pub const S_BOSS_DIE3: u16 = 544;
pub const S_BOSS_DIE4: u16 = 545;
pub const S_BOSS_DIE5: u16 = 546;
pub const S_BOSS_DIE6: u16 = 547;
pub const S_BOSS_DIE7: u16 = 548;
pub const S_BOSS_RAISE1: u16 = 549;
pub const S_BOSS_RAISE2: u16 = 550;
pub const S_BOSS_RAISE3: u16 = 551;
pub const S_BOSS_RAISE4: u16 = 552;
pub const S_BOSS_RAISE5: u16 = 553;
pub const S_BOSS_RAISE6: u16 = 554;
pub const S_BOSS_RAISE7: u16 = 555;
pub const S_BOS2_STND: u16 = 556;
pub const S_BOS2_STND2: u16 = 557;
pub const S_BOS2_RUN1: u16 = 558;
pub const S_BOS2_RUN2: u16 = 559;
pub const S_BOS2_RUN3: u16 = 560;
pub const S_BOS2_RUN4: u16 = 561;
pub const S_BOS2_RUN5: u16 = 562;
pub const S_BOS2_RUN6: u16 = 563;
pub const S_BOS2_RUN7: u16 = 564;
pub const S_BOS2_RUN8: u16 = 565;
pub const S_BOS2_ATK1: u16 = 566;
pub const S_BOS2_ATK2: u16 = 567;
pub const S_BOS2_ATK3: u16 = 568;
pub const S_BOS2_PAIN: u16 = 569;
pub const S_BOS2_PAIN2: u16 = 570;
pub const S_BOS2_DIE1: u16 = 571;
pub const S_BOS2_DIE2: u16 = 572;
pub const S_BOS2_DIE3: u16 = 573;
pub const S_BOS2_DIE4: u16 = 574;
pub const S_BOS2_DIE5: u16 = 575;
pub const S_BOS2_DIE6: u16 = 576;
pub const S_BOS2_DIE7: u16 = 577;
pub const S_BOS2_RAISE1: u16 = 578;
pub const S_BOS2_RAISE2: u16 = 579;
pub const S_BOS2_RAISE3: u16 = 580;
pub const S_BOS2_RAISE4: u16 = 581;
pub const S_BOS2_RAISE5: u16 = 582;
pub const S_BOS2_RAISE6: u16 = 583;
pub const S_BOS2_RAISE7: u16 = 584;
pub const S_SKULL_STND: u16 = 585;
pub const S_SKULL_STND2: u16 = 586;
pub const S_SKULL_RUN1: u16 = 587;
pub const S_SKULL_RUN2: u16 = 588;
pub const S_SKULL_ATK1: u16 = 589;
pub const S_SKULL_ATK2: u16 = 590;
pub const S_SKULL_ATK3: u16 = 591;
pub const S_SKULL_ATK4: u16 = 592;
pub const S_SKULL_PAIN: u16 = 593;
pub const S_SKULL_PAIN2: u16 = 594;
pub const S_SKULL_DIE1: u16 = 595;
pub const S_SKULL_DIE2: u16 = 596;
pub const S_SKULL_DIE3: u16 = 597;
pub const S_SKULL_DIE4: u16 = 598;
pub const S_SKULL_DIE5: u16 = 599;
pub const S_SKULL_DIE6: u16 = 600;
pub const S_SPID_STND: u16 = 601;
pub const S_SPID_STND2: u16 = 602;
pub const S_SPID_RUN1: u16 = 603;
pub const S_SPID_RUN2: u16 = 604;
pub const S_SPID_RUN3: u16 = 605;
pub const S_SPID_RUN4: u16 = 606;
pub const S_SPID_RUN5: u16 = 607;
pub const S_SPID_RUN6: u16 = 608;
pub const S_SPID_RUN7: u16 = 609;
pub const S_SPID_RUN8: u16 = 610;
pub const S_SPID_RUN9: u16 = 611;
pub const S_SPID_RUN10: u16 = 612;
pub const S_SPID_RUN11: u16 = 613;
pub const S_SPID_RUN12: u16 = 614;
pub const S_SPID_ATK1: u16 = 615;
pub const S_SPID_ATK2: u16 = 616;
pub const S_SPID_ATK3: u16 = 617;
pub const S_SPID_ATK4: u16 = 618;
pub const S_SPID_PAIN: u16 = 619;
pub const S_SPID_PAIN2: u16 = 620;
pub const S_SPID_DIE1: u16 = 621;
pub const S_SPID_DIE2: u16 = 622;
pub const S_SPID_DIE3: u16 = 623;
pub const S_SPID_DIE4: u16 = 624;
pub const S_SPID_DIE5: u16 = 625;
pub const S_SPID_DIE6: u16 = 626;
pub const S_SPID_DIE7: u16 = 627;
pub const S_SPID_DIE8: u16 = 628;
pub const S_SPID_DIE9: u16 = 629;
pub const S_SPID_DIE10: u16 = 630;
pub const S_SPID_DIE11: u16 = 631;
pub const S_BSPI_STND: u16 = 632;
pub const S_BSPI_STND2: u16 = 633;
pub const S_BSPI_SIGHT: u16 = 634;
pub const S_BSPI_RUN1: u16 = 635;
pub const S_BSPI_RUN2: u16 = 636;
pub const S_BSPI_RUN3: u16 = 637;
pub const S_BSPI_RUN4: u16 = 638;
pub const S_BSPI_RUN5: u16 = 639;
pub const S_BSPI_RUN6: u16 = 640;
pub const S_BSPI_RUN7: u16 = 641;
pub const S_BSPI_RUN8: u16 = 642;
pub const S_BSPI_RUN9: u16 = 643;
pub const S_BSPI_RUN10: u16 = 644;
pub const S_BSPI_RUN11: u16 = 645;
pub const S_BSPI_RUN12: u16 = 646;
pub const S_BSPI_ATK1: u16 = 647;
pub const S_BSPI_ATK2: u16 = 648;
pub const S_BSPI_ATK3: u16 = 649;
pub const S_BSPI_ATK4: u16 = 650;
pub const S_BSPI_PAIN: u16 = 651;
pub const S_BSPI_PAIN2: u16 = 652;
pub const S_BSPI_DIE1: u16 = 653;
pub const S_BSPI_DIE2: u16 = 654;
pub const S_BSPI_DIE3: u16 = 655;
pub const S_BSPI_DIE4: u16 = 656;
pub const S_BSPI_DIE5: u16 = 657;
pub const S_BSPI_DIE6: u16 = 658;
pub const S_BSPI_DIE7: u16 = 659;
pub const S_BSPI_RAISE1: u16 = 660;
pub const S_BSPI_RAISE2: u16 = 661;
pub const S_BSPI_RAISE3: u16 = 662;
pub const S_BSPI_RAISE4: u16 = 663;
pub const S_BSPI_RAISE5: u16 = 664;
pub const S_BSPI_RAISE6: u16 = 665;
pub const S_BSPI_RAISE7: u16 = 666;
pub const S_ARACH_PLAZ: u16 = 667;
pub const S_ARACH_PLAZ2: u16 = 668;
pub const S_ARACH_PLEX: u16 = 669;
pub const S_ARACH_PLEX2: u16 = 670;
pub const S_ARACH_PLEX3: u16 = 671;
pub const S_ARACH_PLEX4: u16 = 672;
pub const S_ARACH_PLEX5: u16 = 673;
pub const S_CYBER_STND: u16 = 674;
pub const S_CYBER_STND2: u16 = 675;
pub const S_CYBER_RUN1: u16 = 676;
pub const S_CYBER_RUN2: u16 = 677;
pub const S_CYBER_RUN3: u16 = 678;
pub const S_CYBER_RUN4: u16 = 679;
pub const S_CYBER_RUN5: u16 = 680;
pub const S_CYBER_RUN6: u16 = 681;
pub const S_CYBER_RUN7: u16 = 682;
pub const S_CYBER_RUN8: u16 = 683;
pub const S_CYBER_ATK1: u16 = 684;
pub const S_CYBER_ATK2: u16 = 685;
pub const S_CYBER_ATK3: u16 = 686;
pub const S_CYBER_ATK4: u16 = 687;
pub const S_CYBER_ATK5: u16 = 688;
pub const S_CYBER_ATK6: u16 = 689;
pub const S_CYBER_PAIN: u16 = 690;
pub const S_CYBER_DIE1: u16 = 691;
pub const S_CYBER_DIE2: u16 = 692;
pub const S_CYBER_DIE3: u16 = 693;
pub const S_CYBER_DIE4: u16 = 694;
pub const S_CYBER_DIE5: u16 = 695;
pub const S_CYBER_DIE6: u16 = 696;
pub const S_CYBER_DIE7: u16 = 697;
pub const S_CYBER_DIE8: u16 = 698;
pub const S_CYBER_DIE9: u16 = 699;
pub const S_CYBER_DIE10: u16 = 700;
pub const S_PAIN_STND: u16 = 701;
pub const S_PAIN_RUN1: u16 = 702;
pub const S_PAIN_RUN2: u16 = 703;
pub const S_PAIN_RUN3: u16 = 704;
pub const S_PAIN_RUN4: u16 = 705;
pub const S_PAIN_RUN5: u16 = 706;
pub const S_PAIN_RUN6: u16 = 707;
pub const S_PAIN_ATK1: u16 = 708;
pub const S_PAIN_ATK2: u16 = 709;
pub const S_PAIN_ATK3: u16 = 710;
pub const S_PAIN_ATK4: u16 = 711;
pub const S_PAIN_PAIN: u16 = 712;
pub const S_PAIN_PAIN2: u16 = 713;
pub const S_PAIN_DIE1: u16 = 714;
pub const S_PAIN_DIE2: u16 = 715;
pub const S_PAIN_DIE3: u16 = 716;
pub const S_PAIN_DIE4: u16 = 717;
pub const S_PAIN_DIE5: u16 = 718;
pub const S_PAIN_DIE6: u16 = 719;
pub const S_PAIN_RAISE1: u16 = 720;
pub const S_PAIN_RAISE2: u16 = 721;
pub const S_PAIN_RAISE3: u16 = 722;
pub const S_PAIN_RAISE4: u16 = 723;
pub const S_PAIN_RAISE5: u16 = 724;
pub const S_PAIN_RAISE6: u16 = 725;
pub const S_SSWV_STND: u16 = 726;
pub const S_SSWV_STND2: u16 = 727;
pub const S_SSWV_RUN1: u16 = 728;
pub const S_SSWV_RUN2: u16 = 729;
pub const S_SSWV_RUN3: u16 = 730;
pub const S_SSWV_RUN4: u16 = 731;
pub const S_SSWV_RUN5: u16 = 732;
pub const S_SSWV_RUN6: u16 = 733;
pub const S_SSWV_RUN7: u16 = 734;
pub const S_SSWV_RUN8: u16 = 735;
pub const S_SSWV_ATK1: u16 = 736;
pub const S_SSWV_ATK2: u16 = 737;
pub const S_SSWV_ATK3: u16 = 738;
pub const S_SSWV_ATK4: u16 = 739;
pub const S_SSWV_ATK5: u16 = 740;
pub const S_SSWV_ATK6: u16 = 741;
pub const S_SSWV_PAIN: u16 = 742;
pub const S_SSWV_PAIN2: u16 = 743;
pub const S_SSWV_DIE1: u16 = 744;
pub const S_SSWV_DIE2: u16 = 745;
pub const S_SSWV_DIE3: u16 = 746;
pub const S_SSWV_DIE4: u16 = 747;
pub const S_SSWV_DIE5: u16 = 748;
pub const S_SSWV_XDIE1: u16 = 749;
pub const S_SSWV_XDIE2: u16 = 750;
pub const S_SSWV_XDIE3: u16 = 751;
pub const S_SSWV_XDIE4: u16 = 752;
pub const S_SSWV_XDIE5: u16 = 753;
pub const S_SSWV_XDIE6: u16 = 754;
pub const S_SSWV_XDIE7: u16 = 755;
pub const S_SSWV_XDIE8: u16 = 756;
pub const S_SSWV_XDIE9: u16 = 757;
pub const S_SSWV_RAISE1: u16 = 758;
pub const S_SSWV_RAISE2: u16 = 759;
pub const S_SSWV_RAISE3: u16 = 760;
pub const S_SSWV_RAISE4: u16 = 761;
pub const S_SSWV_RAISE5: u16 = 762;
pub const S_KEENSTND: u16 = 763;
pub const S_COMMKEEN: u16 = 764;
pub const S_COMMKEEN2: u16 = 765;
pub const S_COMMKEEN3: u16 = 766;
pub const S_COMMKEEN4: u16 = 767;
pub const S_COMMKEEN5: u16 = 768;
pub const S_COMMKEEN6: u16 = 769;
pub const S_COMMKEEN7: u16 = 770;
pub const S_COMMKEEN8: u16 = 771;
pub const S_COMMKEEN9: u16 = 772;
pub const S_COMMKEEN10: u16 = 773;
pub const S_COMMKEEN11: u16 = 774;
pub const S_COMMKEEN12: u16 = 775;
pub const S_KEENPAIN: u16 = 776;
pub const S_KEENPAIN2: u16 = 777;
pub const S_BRAIN: u16 = 778;
pub const S_BRAIN_PAIN: u16 = 779;
pub const S_BRAIN_DIE1: u16 = 780;
pub const S_BRAIN_DIE2: u16 = 781;
pub const S_BRAIN_DIE3: u16 = 782;
pub const S_BRAIN_DIE4: u16 = 783;
pub const S_BRAINEYE: u16 = 784;
pub const S_BRAINEYESEE: u16 = 785;
pub const S_BRAINEYE1: u16 = 786;
pub const S_SPAWN1: u16 = 787;
pub const S_SPAWN2: u16 = 788;
pub const S_SPAWN3: u16 = 789;
pub const S_SPAWN4: u16 = 790;
pub const S_SPAWNFIRE1: u16 = 791;
pub const S_SPAWNFIRE2: u16 = 792;
pub const S_SPAWNFIRE3: u16 = 793;
pub const S_SPAWNFIRE4: u16 = 794;
pub const S_SPAWNFIRE5: u16 = 795;
pub const S_SPAWNFIRE6: u16 = 796;
pub const S_SPAWNFIRE7: u16 = 797;
pub const S_SPAWNFIRE8: u16 = 798;
pub const S_BRAINEXPLODE1: u16 = 799;
pub const S_BRAINEXPLODE2: u16 = 800;
pub const S_BRAINEXPLODE3: u16 = 801;
pub const S_ARM1: u16 = 802;
pub const S_ARM1A: u16 = 803;
pub const S_ARM2: u16 = 804;
pub const S_ARM2A: u16 = 805;
pub const S_BAR1: u16 = 806;
pub const S_BAR2: u16 = 807;
pub const S_BEXP: u16 = 808;
pub const S_BEXP2: u16 = 809;
pub const S_BEXP3: u16 = 810;
pub const S_BEXP4: u16 = 811;
pub const S_BEXP5: u16 = 812;
pub const S_BBAR1: u16 = 813;
pub const S_BBAR2: u16 = 814;
pub const S_BBAR3: u16 = 815;
pub const S_BON1: u16 = 816;
pub const S_BON1A: u16 = 817;
pub const S_BON1B: u16 = 818;
pub const S_BON1C: u16 = 819;
pub const S_BON1D: u16 = 820;
pub const S_BON1E: u16 = 821;
pub const S_BON2: u16 = 822;
pub const S_BON2A: u16 = 823;
pub const S_BON2B: u16 = 824;
pub const S_BON2C: u16 = 825;
pub const S_BON2D: u16 = 826;
pub const S_BON2E: u16 = 827;
pub const S_BKEY: u16 = 828;
pub const S_BKEY2: u16 = 829;
pub const S_RKEY: u16 = 830;
pub const S_RKEY2: u16 = 831;
pub const S_YKEY: u16 = 832;
pub const S_YKEY2: u16 = 833;
pub const S_BSKULL: u16 = 834;
pub const S_BSKULL2: u16 = 835;
pub const S_RSKULL: u16 = 836;
pub const S_RSKULL2: u16 = 837;
pub const S_YSKULL: u16 = 838;
pub const S_YSKULL2: u16 = 839;
pub const S_STIM: u16 = 840;
pub const S_MEDI: u16 = 841;
pub const S_SOUL: u16 = 842;
pub const S_SOUL2: u16 = 843;
pub const S_SOUL3: u16 = 844;
pub const S_SOUL4: u16 = 845;
pub const S_SOUL5: u16 = 846;
pub const S_SOUL6: u16 = 847;
pub const S_PINV: u16 = 848;
pub const S_PINV2: u16 = 849;
pub const S_PINV3: u16 = 850;
pub const S_PINV4: u16 = 851;
pub const S_PSTR: u16 = 852;
pub const S_PINS: u16 = 853;
pub const S_PINS2: u16 = 854;
pub const S_PINS3: u16 = 855;
pub const S_PINS4: u16 = 856;
pub const S_MEGA: u16 = 857;
pub const S_MEGA2: u16 = 858;
pub const S_MEGA3: u16 = 859;
pub const S_MEGA4: u16 = 860;
pub const S_SUIT: u16 = 861;
pub const S_PMAP: u16 = 862;
pub const S_PMAP2: u16 = 863;
pub const S_PMAP3: u16 = 864;
pub const S_PMAP4: u16 = 865;
pub const S_PMAP5: u16 = 866;
pub const S_PMAP6: u16 = 867;
pub const S_PVIS: u16 = 868;
pub const S_PVIS2: u16 = 869;
pub const S_CLIP: u16 = 870;
pub const S_AMMO: u16 = 871;
pub const S_ROCK: u16 = 872;
pub const S_BROK: u16 = 873;
pub const S_CELL: u16 = 874;
pub const S_CELP: u16 = 875;
pub const S_SHEL: u16 = 876;
pub const S_SBOX: u16 = 877;
pub const S_BPAK: u16 = 878;
pub const S_BFUG: u16 = 879;
pub const S_MGUN: u16 = 880;
pub const S_CSAW: u16 = 881;
pub const S_LAUN: u16 = 882;
pub const S_PLAS: u16 = 883;
pub const S_SHOT: u16 = 884;
pub const S_SHOT2: u16 = 885;
pub const S_COLU: u16 = 886;
pub const S_STALAG: u16 = 887;
pub const S_BLOODYTWITCH: u16 = 888;
pub const S_BLOODYTWITCH2: u16 = 889;
pub const S_BLOODYTWITCH3: u16 = 890;
pub const S_BLOODYTWITCH4: u16 = 891;
pub const S_DEADTORSO: u16 = 892;
pub const S_DEADBOTTOM: u16 = 893;
pub const S_HEADSONSTICK: u16 = 894;
pub const S_GIBS: u16 = 895;
pub const S_HEADONASTICK: u16 = 896;
pub const S_HEADCANDLES: u16 = 897;
pub const S_HEADCANDLES2: u16 = 898;
pub const S_DEADSTICK: u16 = 899;
pub const S_LIVESTICK: u16 = 900;
pub const S_LIVESTICK2: u16 = 901;
pub const S_MEAT2: u16 = 902;
pub const S_MEAT3: u16 = 903;
pub const S_MEAT4: u16 = 904;
pub const S_MEAT5: u16 = 905;
pub const S_STALAGTITE: u16 = 906;
pub const S_TALLGRNCOL: u16 = 907;
pub const S_SHRTGRNCOL: u16 = 908;
pub const S_TALLREDCOL: u16 = 909;
pub const S_SHRTREDCOL: u16 = 910;
pub const S_CANDLESTIK: u16 = 911;
pub const S_CANDELABRA: u16 = 912;
pub const S_SKULLCOL: u16 = 913;
pub const S_TORCHTREE: u16 = 914;
pub const S_BIGTREE: u16 = 915;
pub const S_TECHPILLAR: u16 = 916;
pub const S_EVILEYE: u16 = 917;
pub const S_EVILEYE2: u16 = 918;
pub const S_EVILEYE3: u16 = 919;
pub const S_EVILEYE4: u16 = 920;
pub const S_FLOATSKULL: u16 = 921;
pub const S_FLOATSKULL2: u16 = 922;
pub const S_FLOATSKULL3: u16 = 923;
pub const S_HEARTCOL: u16 = 924;
pub const S_HEARTCOL2: u16 = 925;
pub const S_BLUETORCH: u16 = 926;
pub const S_BLUETORCH2: u16 = 927;
pub const S_BLUETORCH3: u16 = 928;
pub const S_BLUETORCH4: u16 = 929;
pub const S_GREENTORCH: u16 = 930;
pub const S_GREENTORCH2: u16 = 931;
pub const S_GREENTORCH3: u16 = 932;
pub const S_GREENTORCH4: u16 = 933;
pub const S_REDTORCH: u16 = 934;
pub const S_REDTORCH2: u16 = 935;
pub const S_REDTORCH3: u16 = 936;
pub const S_REDTORCH4: u16 = 937;
pub const S_BTORCHSHRT: u16 = 938;
pub const S_BTORCHSHRT2: u16 = 939;
pub const S_BTORCHSHRT3: u16 = 940;
pub const S_BTORCHSHRT4: u16 = 941;
pub const S_GTORCHSHRT: u16 = 942;
pub const S_GTORCHSHRT2: u16 = 943;
pub const S_GTORCHSHRT3: u16 = 944;
pub const S_GTORCHSHRT4: u16 = 945;
pub const S_RTORCHSHRT: u16 = 946;
pub const S_RTORCHSHRT2: u16 = 947;
pub const S_RTORCHSHRT3: u16 = 948;
pub const S_RTORCHSHRT4: u16 = 949;
pub const S_HANGNOGUTS: u16 = 950;
pub const S_HANGBNOBRAIN: u16 = 951;
pub const S_HANGTLOOKDN: u16 = 952;
pub const S_HANGTSKULL: u16 = 953;
pub const S_HANGTLOOKUP: u16 = 954;
pub const S_HANGTNOBRAIN: u16 = 955;
pub const S_COLONGIBS: u16 = 956;
pub const S_SMALLPOOL: u16 = 957;
pub const S_BRAINSTEM: u16 = 958;
pub const S_TECHLAMP: u16 = 959;
pub const S_TECHLAMP2: u16 = 960;
pub const S_TECHLAMP3: u16 = 961;
pub const S_TECHLAMP4: u16 = 962;
pub const S_TECH2LAMP: u16 = 963;
pub const S_TECH2LAMP2: u16 = 964;
pub const S_TECH2LAMP3: u16 = 965;
pub const S_TECH2LAMP4: u16 = 966;

/// `mobjtype_t` (info.h): mobj type indices.
pub const MT_PLAYER: u16 = 0;
pub const MT_POSSESSED: u16 = 1;
pub const MT_SHOTGUY: u16 = 2;
pub const MT_VILE: u16 = 3;
pub const MT_FIRE: u16 = 4;
pub const MT_UNDEAD: u16 = 5;
pub const MT_TRACER: u16 = 6;
pub const MT_SMOKE: u16 = 7;
pub const MT_FATSO: u16 = 8;
pub const MT_FATSHOT: u16 = 9;
pub const MT_CHAINGUY: u16 = 10;
pub const MT_TROOP: u16 = 11;
pub const MT_SERGEANT: u16 = 12;
pub const MT_SHADOWS: u16 = 13;
pub const MT_HEAD: u16 = 14;
pub const MT_BRUISER: u16 = 15;
pub const MT_BRUISERSHOT: u16 = 16;
pub const MT_KNIGHT: u16 = 17;
pub const MT_SKULL: u16 = 18;
pub const MT_SPIDER: u16 = 19;
pub const MT_BABY: u16 = 20;
pub const MT_CYBORG: u16 = 21;
pub const MT_PAIN: u16 = 22;
pub const MT_WOLFSS: u16 = 23;
pub const MT_KEEN: u16 = 24;
pub const MT_BOSSBRAIN: u16 = 25;
pub const MT_BOSSSPIT: u16 = 26;
pub const MT_BOSSTARGET: u16 = 27;
pub const MT_SPAWNSHOT: u16 = 28;
pub const MT_SPAWNFIRE: u16 = 29;
pub const MT_BARREL: u16 = 30;
pub const MT_TROOPSHOT: u16 = 31;
pub const MT_HEADSHOT: u16 = 32;
pub const MT_ROCKET: u16 = 33;
pub const MT_PLASMA: u16 = 34;
pub const MT_BFG: u16 = 35;
pub const MT_ARACHPLAZ: u16 = 36;
pub const MT_PUFF: u16 = 37;
pub const MT_BLOOD: u16 = 38;
pub const MT_TFOG: u16 = 39;
pub const MT_IFOG: u16 = 40;
pub const MT_TELEPORTMAN: u16 = 41;
pub const MT_EXTRABFG: u16 = 42;
pub const MT_MISC0: u16 = 43;
pub const MT_MISC1: u16 = 44;
pub const MT_MISC2: u16 = 45;
pub const MT_MISC3: u16 = 46;
pub const MT_MISC4: u16 = 47;
pub const MT_MISC5: u16 = 48;
pub const MT_MISC6: u16 = 49;
pub const MT_MISC7: u16 = 50;
pub const MT_MISC8: u16 = 51;
pub const MT_MISC9: u16 = 52;
pub const MT_MISC10: u16 = 53;
pub const MT_MISC11: u16 = 54;
pub const MT_MISC12: u16 = 55;
pub const MT_INV: u16 = 56;
pub const MT_MISC13: u16 = 57;
pub const MT_INS: u16 = 58;
pub const MT_MISC14: u16 = 59;
pub const MT_MISC15: u16 = 60;
pub const MT_MISC16: u16 = 61;
pub const MT_MEGA: u16 = 62;
pub const MT_CLIP: u16 = 63;
pub const MT_MISC17: u16 = 64;
pub const MT_MISC18: u16 = 65;
pub const MT_MISC19: u16 = 66;
pub const MT_MISC20: u16 = 67;
pub const MT_MISC21: u16 = 68;
pub const MT_MISC22: u16 = 69;
pub const MT_MISC23: u16 = 70;
pub const MT_MISC24: u16 = 71;
pub const MT_MISC25: u16 = 72;
pub const MT_CHAINGUN: u16 = 73;
pub const MT_MISC26: u16 = 74;
pub const MT_MISC27: u16 = 75;
pub const MT_MISC28: u16 = 76;
pub const MT_SHOTGUN: u16 = 77;
pub const MT_SUPERSHOTGUN: u16 = 78;
pub const MT_MISC29: u16 = 79;
pub const MT_MISC30: u16 = 80;
pub const MT_MISC31: u16 = 81;
pub const MT_MISC32: u16 = 82;
pub const MT_MISC33: u16 = 83;
pub const MT_MISC34: u16 = 84;
pub const MT_MISC35: u16 = 85;
pub const MT_MISC36: u16 = 86;
pub const MT_MISC37: u16 = 87;
pub const MT_MISC38: u16 = 88;
pub const MT_MISC39: u16 = 89;
pub const MT_MISC40: u16 = 90;
pub const MT_MISC41: u16 = 91;
pub const MT_MISC42: u16 = 92;
pub const MT_MISC43: u16 = 93;
pub const MT_MISC44: u16 = 94;
pub const MT_MISC45: u16 = 95;
pub const MT_MISC46: u16 = 96;
pub const MT_MISC47: u16 = 97;
pub const MT_MISC48: u16 = 98;
pub const MT_MISC49: u16 = 99;
pub const MT_MISC50: u16 = 100;
pub const MT_MISC51: u16 = 101;
pub const MT_MISC52: u16 = 102;
pub const MT_MISC53: u16 = 103;
pub const MT_MISC54: u16 = 104;
pub const MT_MISC55: u16 = 105;
pub const MT_MISC56: u16 = 106;
pub const MT_MISC57: u16 = 107;
pub const MT_MISC58: u16 = 108;
pub const MT_MISC59: u16 = 109;
pub const MT_MISC60: u16 = 110;
pub const MT_MISC61: u16 = 111;
pub const MT_MISC62: u16 = 112;
pub const MT_MISC63: u16 = 113;
pub const MT_MISC64: u16 = 114;
pub const MT_MISC65: u16 = 115;
pub const MT_MISC66: u16 = 116;
pub const MT_MISC67: u16 = 117;
pub const MT_MISC68: u16 = 118;
pub const MT_MISC69: u16 = 119;
pub const MT_MISC70: u16 = 120;
pub const MT_MISC71: u16 = 121;
pub const MT_MISC72: u16 = 122;
pub const MT_MISC73: u16 = 123;
pub const MT_MISC74: u16 = 124;
pub const MT_MISC75: u16 = 125;
pub const MT_MISC76: u16 = 126;
pub const MT_MISC77: u16 = 127;
pub const MT_MISC78: u16 = 128;
pub const MT_MISC79: u16 = 129;
pub const MT_MISC80: u16 = 130;
pub const MT_MISC81: u16 = 131;
pub const MT_MISC82: u16 = 132;
pub const MT_MISC83: u16 = 133;
pub const MT_MISC84: u16 = 134;
pub const MT_MISC85: u16 = 135;
pub const MT_MISC86: u16 = 136;

/// `sfxenum_t` (sounds.h): sound effect indices.
pub const sfx_None: i32 = 0;
pub const sfx_pistol: i32 = 1;
pub const sfx_shotgn: i32 = 2;
pub const sfx_sgcock: i32 = 3;
pub const sfx_dshtgn: i32 = 4;
pub const sfx_dbopn: i32 = 5;
pub const sfx_dbcls: i32 = 6;
pub const sfx_dbload: i32 = 7;
pub const sfx_plasma: i32 = 8;
pub const sfx_bfg: i32 = 9;
pub const sfx_sawup: i32 = 10;
pub const sfx_sawidl: i32 = 11;
pub const sfx_sawful: i32 = 12;
pub const sfx_sawhit: i32 = 13;
pub const sfx_rlaunc: i32 = 14;
pub const sfx_rxplod: i32 = 15;
pub const sfx_firsht: i32 = 16;
pub const sfx_firxpl: i32 = 17;
pub const sfx_pstart: i32 = 18;
pub const sfx_pstop: i32 = 19;
pub const sfx_doropn: i32 = 20;
pub const sfx_dorcls: i32 = 21;
pub const sfx_stnmov: i32 = 22;
pub const sfx_swtchn: i32 = 23;
pub const sfx_swtchx: i32 = 24;
pub const sfx_plpain: i32 = 25;
pub const sfx_dmpain: i32 = 26;
pub const sfx_popain: i32 = 27;
pub const sfx_vipain: i32 = 28;
pub const sfx_mnpain: i32 = 29;
pub const sfx_pepain: i32 = 30;
pub const sfx_slop: i32 = 31;
pub const sfx_itemup: i32 = 32;
pub const sfx_wpnup: i32 = 33;
pub const sfx_oof: i32 = 34;
pub const sfx_telept: i32 = 35;
pub const sfx_posit1: i32 = 36;
pub const sfx_posit2: i32 = 37;
pub const sfx_posit3: i32 = 38;
pub const sfx_bgsit1: i32 = 39;
pub const sfx_bgsit2: i32 = 40;
pub const sfx_sgtsit: i32 = 41;
pub const sfx_cacsit: i32 = 42;
pub const sfx_brssit: i32 = 43;
pub const sfx_cybsit: i32 = 44;
pub const sfx_spisit: i32 = 45;
pub const sfx_bspsit: i32 = 46;
pub const sfx_kntsit: i32 = 47;
pub const sfx_vilsit: i32 = 48;
pub const sfx_mansit: i32 = 49;
pub const sfx_pesit: i32 = 50;
pub const sfx_sklatk: i32 = 51;
pub const sfx_sgtatk: i32 = 52;
pub const sfx_skepch: i32 = 53;
pub const sfx_vilatk: i32 = 54;
pub const sfx_claw: i32 = 55;
pub const sfx_skeswg: i32 = 56;
pub const sfx_pldeth: i32 = 57;
pub const sfx_pdiehi: i32 = 58;
pub const sfx_podth1: i32 = 59;
pub const sfx_podth2: i32 = 60;
pub const sfx_podth3: i32 = 61;
pub const sfx_bgdth1: i32 = 62;
pub const sfx_bgdth2: i32 = 63;
pub const sfx_sgtdth: i32 = 64;
pub const sfx_cacdth: i32 = 65;
pub const sfx_skldth: i32 = 66;
pub const sfx_brsdth: i32 = 67;
pub const sfx_cybdth: i32 = 68;
pub const sfx_spidth: i32 = 69;
pub const sfx_bspdth: i32 = 70;
pub const sfx_vildth: i32 = 71;
pub const sfx_kntdth: i32 = 72;
pub const sfx_pedth: i32 = 73;
pub const sfx_skedth: i32 = 74;
pub const sfx_posact: i32 = 75;
pub const sfx_bgact: i32 = 76;
pub const sfx_dmact: i32 = 77;
pub const sfx_bspact: i32 = 78;
pub const sfx_bspwlk: i32 = 79;
pub const sfx_vilact: i32 = 80;
pub const sfx_noway: i32 = 81;
pub const sfx_barexp: i32 = 82;
pub const sfx_punch: i32 = 83;
pub const sfx_hoof: i32 = 84;
pub const sfx_metal: i32 = 85;
pub const sfx_chgun: i32 = 86;
pub const sfx_tink: i32 = 87;
pub const sfx_bdopn: i32 = 88;
pub const sfx_bdcls: i32 = 89;
pub const sfx_itmbk: i32 = 90;
pub const sfx_flame: i32 = 91;
pub const sfx_flamst: i32 = 92;
pub const sfx_getpow: i32 = 93;
pub const sfx_bospit: i32 = 94;
pub const sfx_boscub: i32 = 95;
pub const sfx_bossit: i32 = 96;
pub const sfx_bospn: i32 = 97;
pub const sfx_bosdth: i32 = 98;
pub const sfx_manatk: i32 = 99;
pub const sfx_mandth: i32 = 100;
pub const sfx_sssit: i32 = 101;
pub const sfx_ssdth: i32 = 102;
pub const sfx_keenpn: i32 = 103;
pub const sfx_keendt: i32 = 104;
pub const sfx_skeact: i32 = 105;
pub const sfx_skesit: i32 = 106;
pub const sfx_skeatk: i32 = 107;
pub const sfx_radio: i32 = 108;

// ---- d_items.h / p_local.h / d_player.h tables and constants ----

/// `spritenum_t` values used by `P_TouchSpecialThing`'s switch (info.h).
pub const SPR_ARM1: i32 = 55;
pub const SPR_ARM2: i32 = 56;
pub const SPR_BON1: i32 = 60;
pub const SPR_BON2: i32 = 61;
pub const SPR_BKEY: i32 = 62;
pub const SPR_RKEY: i32 = 63;
pub const SPR_YKEY: i32 = 64;
pub const SPR_BSKU: i32 = 65;
pub const SPR_RSKU: i32 = 66;
pub const SPR_YSKU: i32 = 67;
pub const SPR_STIM: i32 = 68;
pub const SPR_MEDI: i32 = 69;
pub const SPR_SOUL: i32 = 70;
pub const SPR_PINV: i32 = 71;
pub const SPR_PSTR: i32 = 72;
pub const SPR_PINS: i32 = 73;
pub const SPR_MEGA: i32 = 74;
pub const SPR_SUIT: i32 = 75;
pub const SPR_PMAP: i32 = 76;
pub const SPR_PVIS: i32 = 77;
pub const SPR_CLIP: i32 = 78;
pub const SPR_AMMO: i32 = 79;
pub const SPR_ROCK: i32 = 80;
pub const SPR_BROK: i32 = 81;
pub const SPR_CELL: i32 = 82;
pub const SPR_CELP: i32 = 83;
pub const SPR_SHEL: i32 = 84;
pub const SPR_SBOX: i32 = 85;
pub const SPR_BPAK: i32 = 86;
pub const SPR_BFUG: i32 = 87;
pub const SPR_MGUN: i32 = 88;
pub const SPR_CSAW: i32 = 89;
pub const SPR_LAUN: i32 = 90;
pub const SPR_PLAS: i32 = 91;
pub const SPR_SHOT: i32 = 92;
pub const SPR_SGN2: i32 = 93;

/// `ammotype_t` (doomdef.h:128). Note `am_noammo` sits **after** `NUMAMMO`.
pub const AM_CLIP: i32 = 0;
pub const AM_SHELL: i32 = 1;
pub const AM_CELL: i32 = 2;
pub const AM_MISL: i32 = 3;
pub const AM_NOAMMO: i32 = 4;
/// `NUMAMMO` (doomdef.h:128).
pub const NUMAMMO: i32 = 4;

/// `weaponenum_t` (d_player.h), in [`WEAPONINFO`] order.
pub const WP_FIST: i32 = 0;
pub const WP_PISTOL: i32 = 1;
pub const WP_SHOTGUN: i32 = 2;
pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4;
pub const WP_PLASMA: i32 = 5;
pub const WP_BFG: i32 = 6;
pub const WP_CHAINSAW: i32 = 7;
pub const WP_SUPERSHOTGUN: i32 = 8;
/// `wp_nochange` (doomdef.h:121): sits after `NUMWEAPONS`, meaning "no
/// pending weapon change".
pub const WP_NOCHANGE: i32 = 9;

/// `powertype_t` (doomdef.h:140).
pub const PW_INVULNERABILITY: i32 = 0;
pub const PW_STRENGTH: i32 = 1;
pub const PW_INVISIBILITY: i32 = 2;
pub const PW_IRONFEET: i32 = 3;
pub const PW_ALLMAP: i32 = 4;
pub const PW_INFRARED: i32 = 5;

/// Power-up durations in tics (doomdef.h:161), TICRATE = 35.
pub const INVULNTICS: i32 = 30 * 35;
pub const INVISTICS: i32 = 60 * 35;
pub const INFRATICS: i32 = 120 * 35;
pub const IRONTICS: i32 = 60 * 35;

/// `psprnum_t` (p_pspr.h).
pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;
pub const NUMPSPRITES: usize = 2;

/// `FF_FULLBRIGHT` / `FF_FRAMEMASK` (r_defs.h), for psprite rendering.
pub const FF_FULLBRIGHT: i32 = 0x8000;
pub const FF_FRAMEMASK: i32 = 0x7fff;

/// `MAXHEALTH` (p_local.h).
pub const MAXHEALTH: i32 = 100;
/// `BONUSADD` (p_inter.c).
pub const BONUSADD: i32 = 6;
/// `MISSILERANGE` (p_local.h).
pub const MISSILERANGE: i32 = 32 * 64 * 65536;
/// `BASETHRESHOLD` (p_local.h).
pub const BASETHRESHOLD: i32 = 100;

/// One entry of `weaponinfo[NUMWEAPONS]` (d_items.c).
#[derive(Clone, Copy, Debug)]
pub struct WeaponInfo {
    pub ammo: i32,
    pub upstate: u16,
    pub downstate: u16,
    pub readystate: u16,
    pub atkstate: u16,
    pub flashstate: u16,
}

/// `weaponinfo[NUMWEAPONS]` (d_items.c), indexed by [`WP_*`].
pub const WEAPONINFO: [WeaponInfo; 9] = [
    WeaponInfo {
        ammo: AM_NOAMMO,
        upstate: S_PUNCHUP,
        downstate: S_PUNCHDOWN,
        readystate: S_PUNCH,
        atkstate: S_PUNCH1,
        flashstate: S_NULL,
    },
    WeaponInfo {
        ammo: AM_CLIP,
        upstate: S_PISTOLUP,
        downstate: S_PISTOLDOWN,
        readystate: S_PISTOL,
        atkstate: S_PISTOL1,
        flashstate: S_PISTOLFLASH,
    },
    WeaponInfo {
        ammo: AM_SHELL,
        upstate: S_SGUNUP,
        downstate: S_SGUNDOWN,
        readystate: S_SGUN,
        atkstate: S_SGUN1,
        flashstate: S_SGUNFLASH1,
    },
    WeaponInfo {
        ammo: AM_CLIP,
        upstate: S_CHAINUP,
        downstate: S_CHAINDOWN,
        readystate: S_CHAIN,
        atkstate: S_CHAIN1,
        flashstate: S_CHAINFLASH1,
    },
    WeaponInfo {
        ammo: AM_MISL,
        upstate: S_MISSILEUP,
        downstate: S_MISSILEDOWN,
        readystate: S_MISSILE,
        atkstate: S_MISSILE1,
        flashstate: S_MISSILEFLASH1,
    },
    WeaponInfo {
        ammo: AM_CELL,
        upstate: S_PLASMAUP,
        downstate: S_PLASMADOWN,
        readystate: S_PLASMA,
        atkstate: S_PLASMA1,
        flashstate: S_PLASMAFLASH1,
    },
    WeaponInfo {
        ammo: AM_CELL,
        upstate: S_BFGUP,
        downstate: S_BFGDOWN,
        readystate: S_BFG,
        atkstate: S_BFG1,
        flashstate: S_BFGFLASH1,
    },
    WeaponInfo {
        ammo: AM_NOAMMO,
        upstate: S_SAWUP,
        downstate: S_SAWDOWN,
        readystate: S_SAW,
        atkstate: S_SAW1,
        flashstate: S_NULL,
    },
    WeaponInfo {
        ammo: AM_SHELL,
        upstate: S_DSGUNUP,
        downstate: S_DSGUNDOWN,
        readystate: S_DSGUN,
        atkstate: S_DSGUN1,
        flashstate: S_DSGUNFLASH1,
    },
];

/// `maxammo[NUMAMMO]` (p_inter.c).
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];
/// `clipammo[NUMAMMO]` (p_inter.c).
pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
