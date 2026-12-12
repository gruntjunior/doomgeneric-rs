//! `p_inter.c`: the interaction layer — `P_DamageMobj` / `P_KillMobj`, the
//! `P_Give*` pickup helpers and `P_TouchSpecialThing`'s item switch.
//!
//! The C's `P_TouchSpecialThing` switches on `special->sprite`; the port's
//! [`Thinker`] carries no sprite field, so the sprite is read off the thing's
//! current state (`STATES[state].sprite`), which is exactly where
//! doomgeneric's `P_SetMobjState` keeps it in sync (p_mobj.c:66).

use crate::engine::Engine;
use crate::game::PST_DEAD;
use crate::info::{
    self, MOBJINFO, STATES, BONUSADD, CLIPAMMO, INFRATICS, INVISTICS, INVULNTICS,
    IRONTICS, MAXHEALTH, MF_CORPSE, MF_COUNTITEM, MF_COUNTKILL, MF_DROPPED, MF_FLOAT,
    MF_JUSTHIT, MF_NOCLIP, MF_NOGRAVITY, MF_SHOOTABLE, MF_SKULLFLY, MF_SOLID, MF_SHADOW,
    MT_CHAINGUN, MT_CHAINGUY, MT_CLIP, MT_POSSESSED, MT_SHOTGUN, MT_SHOTGUY,
    MT_SKULL, MT_VILE, MT_WOLFSS, NUMAMMO, PW_ALLMAP, PW_INFRARED, PW_INVISIBILITY,
    PW_INVULNERABILITY, PW_IRONFEET, PW_STRENGTH, S_NULL, WP_BFG, WP_CHAINSAW, WP_CHAINGUN,
    WP_FIST, WP_MISSILE, WP_PLASMA, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WEAPONINFO,
};
use crate::m_fixed::fixed_mul;
use crate::p_mobj::CF_GODMODE;
use crate::p_setup::FRACUNIT;
use crate::stubs::{EXE_CHEX, MODE_COMMERCIAL};
use crate::tables_math::{finesine, finecosine, point_to_angle2, ANG180, ANGLETOFINESHIFT};

/// `deh_green_armor_class` / `deh_blue_armor_class` / `deh_max_health` /
/// `deh_max_armor` / `deh_soulsphere_health` / `deh_max_soulsphere` /
/// `deh_megasphere_health` (deh_misc.h).
pub const DEH_GREEN_ARMOR_CLASS: i32 = 1;
pub const DEH_BLUE_ARMOR_CLASS: i32 = 2;
pub const DEH_MAX_HEALTH: i32 = 100;
pub const DEH_MAX_ARMOR: i32 = 200;
pub const DEH_SOULSPHERE_HEALTH: i32 = 50;
pub const DEH_MAX_SOULSPHERE: i32 = 150;
pub const DEH_MEGASPHERE_HEALTH: i32 = 200;
/// `deh_bfg_cells_per_shot` (p_pspr.c).
pub const DEH_BFG_CELLS_PER_SHOT: i32 = 40;

/// The pickup messages `P_TouchSpecialThing` sets (dstrings.c).
pub const GOTARMOR: &str = "Picked up the armor.";
pub const GOTMEGA: &str = "Picked up the MegaArmor!";
pub const GOTHTHBONUS: &str = "Picked up a health bonus.";
pub const GOTARMBONUS: &str = "Picked up an armor bonus.";
pub const GOTSTIM: &str = "Picked up a stimpack.";
pub const GOTMEDINEED: &str = "Picked up a medikit that you REALLY need!";
pub const GOTMEDIKIT: &str = "Picked up a medikit.";
pub const GOTSUPER: &str = "Supercharge!";
pub const GOTBLUECARD: &str = "Picked up a blue keycard.";
pub const GOTYELWCARD: &str = "Picked up a yellow keycard.";
pub const GOTREDCARD: &str = "Picked up a red keycard.";
pub const GOTBLUESKUL: &str = "Picked up a blue skull key.";
pub const GOTYELWSKUL: &str = "Picked up a yellow skull key.";
pub const GOTREDSKULL: &str = "Picked up a red skull key.";
pub const GOTINVUL: &str = "Invulnerability!";
pub const GOTBERSERK: &str = "Berserk!";
pub const GOTINVIS: &str = "Partial Invisibility";
pub const GOTSUIT: &str = "Radiation Shielding Suit";
pub const GOTMAP: &str = "Computer Area Map";
pub const GOTVISOR: &str = "Light Amplification Visor";
pub const GOTMSPHERE: &str = "MegaSphere!";
pub const GOTCLIP: &str = "Picked up a clip.";
pub const GOTCLIPBOX: &str = "Picked up a box of bullets.";
pub const GOTROCKET: &str = "Picked up a rocket.";
pub const GOTROCKBOX: &str = "Picked up a box of rockets.";
pub const GOTCELL: &str = "Picked up an energy cell.";
pub const GOTCELLBOX: &str = "Picked up an energy cell pack.";
pub const GOTSHELLS: &str = "Picked up 4 shotgun shells.";
pub const GOTSHELLBOX: &str = "Picked up a box of shotgun shells.";
pub const GOTBACKPACK: &str = "Picked up a backpack full of ammo!";
pub const GOTBFG9000: &str = "You got the BFG9000!  Oh, yes.";
pub const GOTCHAINGUN: &str = "You got the chaingun!";
pub const GOTCHAINSAW: &str = "A chainsaw!  Find some meat!";
pub const GOTLAUNCHER: &str = "You got the rocket launcher!";
pub const GOTPLASMA: &str = "You got the plasma gun!";
pub const GOTSHOTGUN: &str = "You got the shotgun!";
pub const GOTSHOTGUN2: &str = "You got the super shotgun!";

/// `it_bluecard .. it_redskull` (doomdef.h:90).
const IT_BLUECARD: i32 = 0;
const IT_YELLOWCARD: i32 = 1;
const IT_REDCARD: i32 = 2;
const IT_BLUESKULL: i32 = 3;
const IT_YELLOWSKULL: i32 = 4;
const IT_REDSKULL: i32 = 5;

impl Engine {
    /// `P_GiveAmmo` (p_inter.c:66). `num` is a count of clip loads, not an
    /// individual count (0 = half a clip).
    pub fn p_give_ammo(&mut self, player: u32, ammo: i32, num: i32) -> bool {
        if ammo == info::AM_NOAMMO {
            return false;
        }
        if ammo > NUMAMMO as i32 {
            crate::stubs::i_error("P_GiveAmmo: bad type");
        }
        let p = player as usize;
        if self.players[p].ammo[ammo as usize] == self.players[p].maxammo[ammo as usize] {
            return false;
        }
        let mut num = num;
        if num != 0 {
            num *= CLIPAMMO[ammo as usize];
        } else {
            num = CLIPAMMO[ammo as usize] / 2;
        }
        if self.gameskill == 1 || self.gameskill == 5 {
            // sk_baby / sk_nightmare
            num <<= 1;
        }
        let oldammo = self.players[p].ammo[ammo as usize];
        self.players[p].ammo[ammo as usize] += num;
        if self.players[p].ammo[ammo as usize] > self.players[p].maxammo[ammo as usize] {
            self.players[p].ammo[ammo as usize] = self.players[p].maxammo[ammo as usize];
        }
        // If non zero ammo, don't change up weapons; the player was lower on
        // purpose.
        if oldammo != 0 {
            return true;
        }
        match ammo {
            info::AM_CLIP => {
                if self.players[p].readyweapon == WP_FIST {
                    if self.players[p].weaponowned[WP_CHAINGUN as usize] != 0 {
                        self.players[p].pendingweapon = WP_CHAINGUN;
                    } else {
                        self.players[p].pendingweapon = WP_PISTOL;
                    }
                }
            }
            info::AM_SHELL => {
                if self.players[p].readyweapon == WP_FIST
                    || self.players[p].readyweapon == WP_PISTOL
                {
                    if self.players[p].weaponowned[WP_SHOTGUN as usize] != 0 {
                        self.players[p].pendingweapon = WP_SHOTGUN;
                    }
                }
            }
            info::AM_CELL => {
                if self.players[p].readyweapon == WP_FIST
                    || self.players[p].readyweapon == WP_PISTOL
                {
                    if self.players[p].weaponowned[WP_PLASMA as usize] != 0 {
                        self.players[p].pendingweapon = WP_PLASMA;
                    }
                }
            }
            info::AM_MISL => {
                if self.players[p].readyweapon == WP_FIST {
                    if self.players[p].weaponowned[WP_MISSILE as usize] != 0 {
                        self.players[p].pendingweapon = WP_MISSILE;
                    }
                }
            }
            _ => {}
        }
        true
    }

    /// `P_GiveWeapon` (p_inter.c:155).
    pub fn p_give_weapon(&mut self, player: u32, weapon: i32, dropped: bool) -> bool {
        let p = player as usize;
        if self.netgame && self.deathmatch != 2 && !dropped {
            // Leave placed weapons forever on net games.
            if self.players[p].weaponowned[weapon as usize] != 0 {
                return false;
            }
            self.players[p].bonuscount += BONUSADD;
            self.players[p].weaponowned[weapon as usize] = 1;
            if self.deathmatch != 0 {
                self.p_give_ammo(player, WEAPONINFO[weapon as usize].ammo, 5);
            } else {
                self.p_give_ammo(player, WEAPONINFO[weapon as usize].ammo, 2);
            }
            self.players[p].pendingweapon = weapon;
            if p == self.consoleplayer as usize {
                self.s_start_sound(-1, info::sfx_wpnup);
            }
            return false;
        }
        let gaveammo = if WEAPONINFO[weapon as usize].ammo != info::AM_NOAMMO {
            // One clip with a dropped weapon, two with a found one.
            self.p_give_ammo(
                player,
                WEAPONINFO[weapon as usize].ammo,
                if dropped { 1 } else { 2 },
            )
        } else {
            false
        };
        let gaveweapon;
        if self.players[p].weaponowned[weapon as usize] != 0 {
            gaveweapon = false;
        } else {
            gaveweapon = true;
            self.players[p].weaponowned[weapon as usize] = 1;
            self.players[p].pendingweapon = weapon;
        }
        gaveweapon || gaveammo
    }

    /// `P_GiveBody` (p_inter.c:211).
    pub fn p_give_body(&mut self, player: u32, num: i32) -> bool {
        let p = player as usize;
        if self.players[p].health >= MAXHEALTH {
            return false;
        }
        self.players[p].health += num;
        if self.players[p].health > MAXHEALTH {
            self.players[p].health = MAXHEALTH;
        }
        if let Some(mo) = self.players[p].mo {
            self.thinkers[mo as usize].health = self.players[p].health;
        }
        true
    }

    /// `P_GiveArmor` (p_inter.c:232).
    pub fn p_give_armor(&mut self, player: u32, armortype: i32) -> bool {
        let p = player as usize;
        let hits = armortype * 100;
        if self.players[p].armorpoints >= hits {
            return false;
        }
        self.players[p].armortype = armortype;
        self.players[p].armorpoints = hits;
        true
    }

    /// `P_GiveCard` (p_inter.c:254).
    pub fn p_give_card(&mut self, player: u32, card: i32) {
        let p = player as usize;
        if self.players[p].cards[card as usize] != 0 {
            return;
        }
        self.players[p].bonuscount += BONUSADD;
        self.players[p].cards[card as usize] = 1;
    }

    /// `P_GivePower` (p_inter.c:270).
    pub fn p_give_power(&mut self, player: u32, power: i32) -> bool {
        let p = player as usize;
        if power == PW_INVULNERABILITY {
            self.players[p].powers[power as usize] = INVULNTICS;
            return true;
        }
        if power == PW_INVISIBILITY {
            self.players[p].powers[power as usize] = INVISTICS;
            if let Some(mo) = self.players[p].mo {
                self.thinkers[mo as usize].flags |= MF_SHADOW;
            }
            return true;
        }
        if power == PW_INFRARED {
            self.players[p].powers[power as usize] = INFRATICS;
            return true;
        }
        if power == PW_IRONFEET {
            self.players[p].powers[power as usize] = IRONTICS;
            return true;
        }
        if power == PW_STRENGTH {
            self.p_give_body(player, 100);
            self.players[p].powers[power as usize] = 1;
            return true;
        }
        if self.players[p].powers[power as usize] != 0 {
            return false;
        }
        self.players[p].powers[power as usize] = 1;
        true
    }

    /// `P_TouchSpecialThing` (p_inter.c:331).
    pub fn p_touch_special_thing(&mut self, toucher: u32, special: u32) {
        let delta = self.thinkers[special as usize]
            .z
            .wrapping_sub(self.thinkers[toucher as usize].z);
        if delta > self.thinkers[toucher as usize].height || delta < -(8 * FRACUNIT) {
            // Out of reach.
            return;
        }
        let mut sound = info::sfx_itemup;
        let player = match self.thinkers[toucher as usize].player {
            Some(p) => p,
            None => return,
        };
        // Dead thing touching: can happen with a sliding player corpse.
        if self.thinkers[toucher as usize].health <= 0 {
            return;
        }
        // Identify by sprite, read off the thing's current state.
        let state = self.thinkers[special as usize].state;
        let sprite = if state >= 0 {
            STATES[state as usize].sprite as i32
        } else {
            -1
        };
        let flags = self.thinkers[special as usize].flags;
        let p = player as usize;
        match sprite {
            // armor
            info::SPR_ARM1 => {
                if !self.p_give_armor(player, DEH_GREEN_ARMOR_CLASS) {
                    return;
                }
                self.players[p].message = Some(GOTARMOR.to_string());
            }
            info::SPR_ARM2 => {
                if !self.p_give_armor(player, DEH_BLUE_ARMOR_CLASS) {
                    return;
                }
                self.players[p].message = Some(GOTMEGA.to_string());
            }
            // bonus items
            info::SPR_BON1 => {
                self.players[p].health += 1; // can go over 100%
                if self.players[p].health > DEH_MAX_HEALTH {
                    self.players[p].health = DEH_MAX_HEALTH;
                }
                if let Some(mo) = self.players[p].mo {
                    self.thinkers[mo as usize].health = self.players[p].health;
                }
                self.players[p].message = Some(GOTHTHBONUS.to_string());
            }
            info::SPR_BON2 => {
                self.players[p].armorpoints += 1; // can go over 100%
                if self.players[p].armorpoints > DEH_MAX_ARMOR {
                    self.players[p].armorpoints = DEH_MAX_ARMOR;
                }
                // deh_green_armor_class only applies to the green armor
                // shirt; for the armor helmets, armortype 1 is always used.
                if self.players[p].armortype == 0 {
                    self.players[p].armortype = 1;
                }
                self.players[p].message = Some(GOTARMBONUS.to_string());
            }
            info::SPR_SOUL => {
                self.players[p].health += DEH_SOULSPHERE_HEALTH;
                if self.players[p].health > DEH_MAX_SOULSPHERE {
                    self.players[p].health = DEH_MAX_SOULSPHERE;
                }
                if let Some(mo) = self.players[p].mo {
                    self.thinkers[mo as usize].health = self.players[p].health;
                }
                self.players[p].message = Some(GOTSUPER.to_string());
                sound = info::sfx_getpow;
            }
            info::SPR_MEGA => {
                if self.gamemode != MODE_COMMERCIAL {
                    return;
                }
                self.players[p].health = DEH_MEGASPHERE_HEALTH;
                if let Some(mo) = self.players[p].mo {
                    self.thinkers[mo as usize].health = self.players[p].health;
                }
                // Always armor type 2 for the megasphere; dehacked only
                // affects the MegaArmor.
                self.p_give_armor(player, 2);
                self.players[p].message = Some(GOTMSPHERE.to_string());
                sound = info::sfx_getpow;
            }
            // cards: leave cards for everyone
            info::SPR_BKEY => {
                if self.players[p].cards[IT_BLUECARD as usize] == 0 {
                    self.players[p].message = Some(GOTBLUECARD.to_string());
                }
                self.p_give_card(player, IT_BLUECARD);
                if self.netgame {
                    return;
                }
            }
            info::SPR_YKEY => {
                if self.players[p].cards[IT_YELLOWCARD as usize] == 0 {
                    self.players[p].message = Some(GOTYELWCARD.to_string());
                }
                self.p_give_card(player, IT_YELLOWCARD);
                if self.netgame {
                    return;
                }
            }
            info::SPR_RKEY => {
                if self.players[p].cards[IT_REDCARD as usize] == 0 {
                    self.players[p].message = Some(GOTREDCARD.to_string());
                }
                self.p_give_card(player, IT_REDCARD);
                if self.netgame {
                    return;
                }
            }
            info::SPR_BSKU => {
                if self.players[p].cards[IT_BLUESKULL as usize] == 0 {
                    self.players[p].message = Some(GOTBLUESKUL.to_string());
                }
                self.p_give_card(player, IT_BLUESKULL);
                if self.netgame {
                    return;
                }
            }
            info::SPR_YSKU => {
                if self.players[p].cards[IT_YELLOWSKULL as usize] == 0 {
                    self.players[p].message = Some(GOTYELWSKUL.to_string());
                }
                self.p_give_card(player, IT_YELLOWSKULL);
                if self.netgame {
                    return;
                }
            }
            info::SPR_RSKU => {
                if self.players[p].cards[IT_REDSKULL as usize] == 0 {
                    self.players[p].message = Some(GOTREDSKULL.to_string());
                }
                self.p_give_card(player, IT_REDSKULL);
                if self.netgame {
                    return;
                }
            }
            // medikits, heals
            info::SPR_STIM => {
                if !self.p_give_body(player, 10) {
                    return;
                }
                self.players[p].message = Some(GOTSTIM.to_string());
            }
            info::SPR_MEDI => {
                if !self.p_give_body(player, 25) {
                    return;
                }
                self.players[p].message = Some(if self.players[p].health < 25 {
                    GOTMEDINEED.to_string()
                } else {
                    GOTMEDIKIT.to_string()
                });
            }
            // power ups
            info::SPR_PINV => {
                if !self.p_give_power(player, PW_INVULNERABILITY) {
                    return;
                }
                self.players[p].message = Some(GOTINVUL.to_string());
                sound = info::sfx_getpow;
            }
            info::SPR_PSTR => {
                if !self.p_give_power(player, PW_STRENGTH) {
                    return;
                }
                self.players[p].message = Some(GOTBERSERK.to_string());
                if self.players[p].readyweapon != WP_FIST {
                    self.players[p].pendingweapon = WP_FIST;
                }
                sound = info::sfx_getpow;
            }
            info::SPR_PINS => {
                if !self.p_give_power(player, PW_INVISIBILITY) {
                    return;
                }
                self.players[p].message = Some(GOTINVIS.to_string());
                sound = info::sfx_getpow;
            }
            info::SPR_SUIT => {
                if !self.p_give_power(player, PW_IRONFEET) {
                    return;
                }
                self.players[p].message = Some(GOTSUIT.to_string());
                sound = info::sfx_getpow;
            }
            info::SPR_PMAP => {
                if !self.p_give_power(player, PW_ALLMAP) {
                    return;
                }
                self.players[p].message = Some(GOTMAP.to_string());
                sound = info::sfx_getpow;
            }
            info::SPR_PVIS => {
                if !self.p_give_power(player, PW_INFRARED) {
                    return;
                }
                self.players[p].message = Some(GOTVISOR.to_string());
                sound = info::sfx_getpow;
            }
            // ammo
            info::SPR_CLIP => {
                if flags & MF_DROPPED != 0 {
                    if !self.p_give_ammo(player, info::AM_CLIP, 0) {
                        return;
                    }
                } else if !self.p_give_ammo(player, info::AM_CLIP, 1) {
                    return;
                }
                self.players[p].message = Some(GOTCLIP.to_string());
            }
            info::SPR_AMMO => {
                if !self.p_give_ammo(player, info::AM_CLIP, 5) {
                    return;
                }
                self.players[p].message = Some(GOTCLIPBOX.to_string());
            }
            info::SPR_ROCK => {
                if !self.p_give_ammo(player, info::AM_MISL, 1) {
                    return;
                }
                self.players[p].message = Some(GOTROCKET.to_string());
            }
            info::SPR_BROK => {
                if !self.p_give_ammo(player, info::AM_MISL, 5) {
                    return;
                }
                self.players[p].message = Some(GOTROCKBOX.to_string());
            }
            info::SPR_CELL => {
                if !self.p_give_ammo(player, info::AM_CELL, 1) {
                    return;
                }
                self.players[p].message = Some(GOTCELL.to_string());
            }
            info::SPR_CELP => {
                if !self.p_give_ammo(player, info::AM_CELL, 5) {
                    return;
                }
                self.players[p].message = Some(GOTCELLBOX.to_string());
            }
            info::SPR_SHEL => {
                if !self.p_give_ammo(player, info::AM_SHELL, 1) {
                    return;
                }
                self.players[p].message = Some(GOTSHELLS.to_string());
            }
            info::SPR_SBOX => {
                if !self.p_give_ammo(player, info::AM_SHELL, 5) {
                    return;
                }
                self.players[p].message = Some(GOTSHELLBOX.to_string());
            }
            info::SPR_BPAK => {
                if self.players[p].backpack == 0 {
                    for i in 0..NUMAMMO as usize {
                        self.players[p].maxammo[i] *= 2;
                    }
                    self.players[p].backpack = 1;
                }
                for i in 0..NUMAMMO as usize {
                    self.p_give_ammo(player, i as i32, 1);
                }
                self.players[p].message = Some(GOTBACKPACK.to_string());
            }
            // weapons
            info::SPR_BFUG => {
                if !self.p_give_weapon(player, WP_BFG, false) {
                    return;
                }
                self.players[p].message = Some(GOTBFG9000.to_string());
                sound = info::sfx_wpnup;
            }
            info::SPR_MGUN => {
                if !self.p_give_weapon(player, WP_CHAINGUN, flags & MF_DROPPED != 0) {
                    return;
                }
                self.players[p].message = Some(GOTCHAINGUN.to_string());
                sound = info::sfx_wpnup;
            }
            info::SPR_CSAW => {
                if !self.p_give_weapon(player, WP_CHAINSAW, false) {
                    return;
                }
                self.players[p].message = Some(GOTCHAINSAW.to_string());
                sound = info::sfx_wpnup;
            }
            info::SPR_LAUN => {
                if !self.p_give_weapon(player, WP_MISSILE, false) {
                    return;
                }
                self.players[p].message = Some(GOTLAUNCHER.to_string());
                sound = info::sfx_wpnup;
            }
            info::SPR_PLAS => {
                if !self.p_give_weapon(player, WP_PLASMA, false) {
                    return;
                }
                self.players[p].message = Some(GOTPLASMA.to_string());
                sound = info::sfx_wpnup;
            }
            info::SPR_SHOT => {
                if !self.p_give_weapon(player, WP_SHOTGUN, flags & MF_DROPPED != 0) {
                    return;
                }
                self.players[p].message = Some(GOTSHOTGUN.to_string());
                sound = info::sfx_wpnup;
            }
            info::SPR_SGN2 => {
                if !self.p_give_weapon(player, WP_SUPERSHOTGUN, flags & MF_DROPPED != 0) {
                    return;
                }
                self.players[p].message = Some(GOTSHOTGUN2.to_string());
                sound = info::sfx_wpnup;
            }
            _ => {
                crate::stubs::i_error("P_SpecialThing: Unknown gettable thing");
            }
        }
        if flags & MF_COUNTITEM != 0 {
            self.players[p].itemcount += 1;
        }
        self.p_remove_mobj(special);
        self.players[p].bonuscount += BONUSADD;
        if p == self.consoleplayer as usize {
            self.s_start_sound(-1, sound);
        }
    }

    /// `P_KillMobj` (p_inter.c:663).
    pub fn p_kill_mobj(&mut self, source: Option<u32>, target: u32) {
        let ti = target as usize;
        let type_ = self.thinkers[ti].type_;
        self.thinkers[ti].flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
        if type_ != MT_SKULL as i32 {
            self.thinkers[ti].flags &= !MF_NOGRAVITY;
        }
        self.thinkers[ti].flags |= MF_CORPSE | info::MF_DROPOFF;
        self.thinkers[ti].height >>= 2;
        let src_player = source.and_then(|s| self.thinkers[s as usize].player);
        if let Some(sp) = src_player {
            // Count for intermission.
            if self.thinkers[ti].flags & MF_COUNTKILL != 0 {
                self.players[sp as usize].killcount += 1;
            }
            if let Some(tp) = self.thinkers[ti].player {
                self.players[sp as usize].frags[tp as usize] += 1;
            }
        } else if !self.netgame && self.thinkers[ti].flags & MF_COUNTKILL != 0 {
            // Count all monster deaths, even those caused by other monsters.
            self.players[0].killcount += 1;
        }
        if let Some(tp) = self.thinkers[ti].player {
            // Count environment kills against you.
            if source.is_none() {
                self.players[tp as usize].frags[tp as usize] += 1;
            }
            self.thinkers[ti].flags &= !MF_SOLID;
            self.players[tp as usize].playerstate = PST_DEAD;
            self.p_drop_weapon(tp);
            if tp as i32 == self.consoleplayer && self.automapactive {
                // Don't die in the automap: switch view prior to dying.
                // AM_Stop is task 1771.
            }
        }
        let info = &MOBJINFO[type_ as usize];
        let state = if self.thinkers[ti].health < -info.spawnhealth && info.xdeathstate != S_NULL as i32 {
            info.xdeathstate
        } else {
            info.deathstate
        };
        self.p_set_mobj_state(target, state as u16);
        self.thinkers[ti].tics -= self.random.p_random() & 3;
        if self.thinkers[ti].tics < 1 {
            self.thinkers[ti].tics = 1;
        }
        // In Chex Quest, monsters don't drop items.
        if self.gameversion == EXE_CHEX {
            return;
        }
        // Drop stuff: the kind of object spawned during the death frame.
        let item = match type_ {
            t if t == MT_WOLFSS as i32 || t == MT_POSSESSED as i32 => MT_CLIP,
            t if t == MT_SHOTGUY as i32 => MT_SHOTGUN,
            t if t == MT_CHAINGUY as i32 => MT_CHAINGUN,
            _ => return,
        };
        let mo = self.p_spawn_mobj(
            self.thinkers[ti].x,
            self.thinkers[ti].y,
            crate::p_mobj::ONFLOORZ,
            item,
        );
        self.thinkers[mo as usize].flags |= MF_DROPPED;
    }

    /// `P_DamageMobj` (p_inter.c:770). `inflictor` is the thing that caused
    /// the damage; `source` is the thing to target after taking damage. They
    /// are the same for melee attacks; `source` can be NULL for slime and
    /// barrel explosions.
    pub fn p_damage_mobj(
        &mut self,
        target: u32,
        inflictor: Option<u32>,
        source: Option<u32>,
        damage: i32,
    ) {
        let ti = target as usize;
        if self.thinkers[ti].flags & MF_SHOOTABLE == 0 {
            return;
        }
        if self.thinkers[ti].health <= 0 {
            return;
        }
        if self.thinkers[ti].flags & MF_SKULLFLY != 0 {
            self.thinkers[ti].momx = 0;
            self.thinkers[ti].momy = 0;
            self.thinkers[ti].momz = 0;
        }
        let player = self.thinkers[ti].player;
        let mut damage = damage;
        if player.is_some() && self.gameskill == 1 {
            // sk_baby: take half damage in trainer mode.
            damage >>= 1;
        }
        // Some close combat weapons should not inflict thrust and push the
        // victim out of reach, thus kick away unless using the chainsaw.
        let chainsaw = source.and_then(|s| self.thinkers[s as usize].player).map_or(false, |sp| {
            self.players[sp as usize].readyweapon == WP_CHAINSAW
        });
        if inflictor.is_some()
            && self.thinkers[ti].flags & MF_NOCLIP == 0
            && !chainsaw
        {
            let (ix, iy, tx, ty, tz, iz, mass, health) = {
                let inf = &self.thinkers[inflictor.unwrap() as usize];
                let tgt = &self.thinkers[ti];
                (
                    inf.x,
                    inf.y,
                    tgt.x,
                    tgt.y,
                    tgt.z,
                    inf.z,
                    MOBJINFO[tgt.type_ as usize].mass,
                    tgt.health,
                )
            };
            let mut ang = point_to_angle2(ix, iy, tx, ty) as i32;
            let mut thrust = damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100) / mass;
            // Make them fall forwards sometimes.
            if damage < 40 && damage > health && tz.wrapping_sub(iz) > 64 * FRACUNIT {
                if self.random.p_random() & 1 != 0 {
                    ang = ang.wrapping_add(ANG180 as i32);
                    thrust *= 4;
                }
            }
            let ang = ang >> ANGLETOFINESHIFT;
            self.thinkers[ti].momx =
                self.thinkers[ti].momx.wrapping_add(fixed_mul(thrust, finecosine(ang)));
            self.thinkers[ti].momy =
                self.thinkers[ti].momy.wrapping_add(fixed_mul(thrust, finesine(ang)));
        }
        // Player specific.
        if let Some(pl) = player {
            let p = pl as usize;
            // End of game hell hack.
            let sec_special = {
                let lvl = self.level.as_ref().unwrap();
                let ss = self.thinkers[ti].subsector.unwrap() as usize;
                lvl.sectors[lvl.subsectors[ss].sector.unwrap()].special
            };
            if sec_special == 11 && damage >= self.thinkers[ti].health {
                damage = self.thinkers[ti].health - 1;
            }
            // Below certain threshold, ignore damage in GOD mode or with INVUL.
            if damage < 1000
                && ((self.players[p].cheats & CF_GODMODE != 0)
                    || self.players[p].powers[PW_INVULNERABILITY as usize] != 0)
            {
                return;
            }
            if self.players[p].armortype != 0 {
                let mut saved = if self.players[p].armortype == 1 {
                    damage / 3
                } else {
                    damage / 2
                };
                if self.players[p].armorpoints <= saved {
                    // Armor is used up.
                    saved = self.players[p].armorpoints;
                    self.players[p].armortype = 0;
                }
                self.players[p].armorpoints -= saved;
                damage -= saved;
            }
            // Mirror mobj health here for Dave.
            self.players[p].health -= damage;
            if self.players[p].health < 0 {
                self.players[p].health = 0;
            }
            self.players[p].attacker = source;
            // Add damage after armor / invuln.
            self.players[p].damagecount += damage;
            if self.players[p].damagecount > 100 {
                // Teleport stomp does 10k points...
                self.players[p].damagecount = 100;
            }
            let temp = if damage < 100 { damage } else { 100 };
            if p == self.consoleplayer as usize {
                // I_Tactile(40, 10, 40+temp*2): the harness has no tactile
                // channel, so the call is dropped.
                let _ = temp;
            }
        }
        // Do the damage.
        self.thinkers[ti].health -= damage;
        if self.thinkers[ti].health <= 0 {
            self.p_kill_mobj(source, target);
            return;
        }
        if self.random.p_random() < MOBJINFO[self.thinkers[ti].type_ as usize].painchance
            && self.thinkers[ti].flags & MF_SKULLFLY == 0
        {
            self.thinkers[ti].flags |= MF_JUSTHIT; // fight back!
            let pain = MOBJINFO[self.thinkers[ti].type_ as usize].painstate;
            self.p_set_mobj_state(target, pain as u16);
        }
        self.thinkers[ti].reactiontime = 0; // we're awake now...
        if (self.thinkers[ti].threshold == 0 || type_is_vile(self.thinkers[ti].type_))
            && source.is_some()
            && source != Some(target as u32)
            && !source_is_vile(self, source)
        {
            // If not intent on another player, chase after this one.
            self.thinkers[ti].target = source;
            self.thinkers[ti].threshold = info::BASETHRESHOLD;
            let spawn = MOBJINFO[self.thinkers[ti].type_ as usize].spawnstate;
            let see = MOBJINFO[self.thinkers[ti].type_ as usize].seestate;
            if self.thinkers[ti].state == spawn && see != S_NULL as i32 {
                self.p_set_mobj_state(target, see as u16);
            }
        }
    }
}

fn type_is_vile(t: i32) -> bool {
    t == MT_VILE as i32
}

fn source_is_vile(e: &Engine, source: Option<u32>) -> bool {
    match source {
        Some(s) => e.thinkers[s as usize].type_ == MT_VILE as i32,
        None => false,
    }
}