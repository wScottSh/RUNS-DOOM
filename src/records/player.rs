//! Player Record
//!
//! Extended state for human-controlled players, including weapons,
//! inventory, view state, and configuration.

use crate::fixed::Fixed;
use super::MobjId;

/// Player number (0-3 for 4-player games).
pub type PlayerId = u8;

/// Weapon types.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum WeaponType {
    Fist = 0,
    #[default]
    Pistol = 1,
    Shotgun = 2,
    Chaingun = 3,
    RocketLauncher = 4,
    PlasmaRifle = 5,
    Bfg9000 = 6,
    Chainsaw = 7,
    SuperShotgun = 8,
}

impl WeaponType {
    pub const COUNT: usize = 9;
}

/// Ammo types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AmmoType {
    Clip = 0,       // Pistol/chaingun
    Shell = 1,      // Shotgun/SSG
    Cell = 2,       // Plasma/BFG
    Rocket = 3,     // Rocket launcher
    NoAmmo = 4,     // Fist/chainsaw
}

impl AmmoType {
    pub const COUNT: usize = 4;
    
    /// Max ammo capacity (without backpack).
    pub fn max_ammo(self) -> i32 {
        match self {
            Self::Clip => 200,
            Self::Shell => 50,
            Self::Cell => 300,
            Self::Rocket => 50,
            Self::NoAmmo => 0,
        }
    }
}

/// Key types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum KeyCard {
    BlueCard = 0,
    YellowCard = 1,
    RedCard = 2,
    BlueSkull = 3,
    YellowSkull = 4,
    RedSkull = 5,
}

impl KeyCard {
    pub const COUNT: usize = 6;
}

/// Player state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum PlayerState {
    #[default]
    Live = 0,
    Dead = 1,
    Reborn = 2,
}

/// Weapon state (for animation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum WeaponState {
    #[default]
    Ready = 0,
    Up = 1,
    Down = 2,
    Fire = 3,
    Flash = 4,
}

/// Player Record - human player state.
#[derive(Clone, Debug)]
pub struct PlayerRecord {
    pub id: PlayerId,
    
    /// The player's mobj (body in the world).
    pub mobj: Option<MobjId>,
    
    /// Current state
    pub player_state: PlayerState,
    
    // View
    pub viewz: Fixed,           // Current view height
    pub viewheight: Fixed,      // View height (41 normally)
    pub delta_viewheight: Fixed, // bob/squat delta
    pub bob: Fixed,             // View bobbing amount
    
    // Movement
    pub forward_move: Fixed,
    pub side_move: Fixed,
    pub angle_turn: i16,        // Turn amount in BAM units / 256
    pub look_dir: i16,          // Vertical look (mlook)
    
    // Weapons
    pub ready_weapon: WeaponType,
    pub pending_weapon: WeaponType,
    pub weapons: [bool; WeaponType::COUNT],
    pub ammo: [i32; AmmoType::COUNT],
    pub max_ammo: [i32; AmmoType::COUNT],
    
    // Weapon animation state
    pub weapon_state: WeaponState,
    pub psprite_sx: Fixed,      // Weapon sprite x offset
    pub psprite_sy: Fixed,      // Weapon sprite y offset
    pub psprite_state: u16,     // Current weapon sprite state
    pub psprite_tics: i32,      // Tics in current state
    
    // Keys
    pub keys: [bool; KeyCard::COUNT],
    
    // Powerups (tics remaining, 0 = inactive)
    pub powers_invuln: i32,
    pub powers_berserk: i32,
    pub powers_invis: i32,
    pub powers_rad: i32,        // Radiation suit
    pub powers_allmap: i32,
    pub powers_infrared: i32,   // Light amplification
    
    // Stats
    pub kill_count: i32,
    pub item_count: i32,
    pub secret_count: i32,
    
    // Damage feedback
    pub damage_count: i32,      // Screen redness from damage
    pub bonus_count: i32,       // Screen yellowness from pickups
    pub attacker: Option<MobjId>,
    
    // Cheats (bitmask)
    pub cheats: u32,
    
    // Refire counter
    pub refire: i32,
    
    // For intermission stats
    pub frags: [i32; 4],        // Kills of each player (deathmatch)
}

impl Default for PlayerRecord {
    fn default() -> Self {
        let mut weapons = [false; WeaponType::COUNT];
        weapons[WeaponType::Fist as usize] = true;
        weapons[WeaponType::Pistol as usize] = true;
        
        let mut ammo = [0i32; AmmoType::COUNT];
        ammo[AmmoType::Clip as usize] = 50; // Start with 50 bullets
        
        let max_ammo = [200, 50, 300, 50]; // Standard max without backpack
        
        Self {
            id: 0,
            mobj: None,
            player_state: PlayerState::Live,
            viewz: Fixed::default(),
            viewheight: Fixed::from_int(41),
            delta_viewheight: Fixed::default(),
            bob: Fixed::default(),
            forward_move: Fixed::default(),
            side_move: Fixed::default(),
            angle_turn: 0,
            look_dir: 0,
            ready_weapon: WeaponType::Pistol,
            pending_weapon: WeaponType::Pistol,
            weapons,
            ammo,
            max_ammo,
            weapon_state: WeaponState::Ready,
            psprite_sx: Fixed::default(),
            psprite_sy: Fixed::default(),
            psprite_state: 0,
            psprite_tics: 0,
            keys: [false; KeyCard::COUNT],
            powers_invuln: 0,
            powers_berserk: 0,
            powers_invis: 0,
            powers_rad: 0,
            powers_allmap: 0,
            powers_infrared: 0,
            kill_count: 0,
            item_count: 0,
            secret_count: 0,
            damage_count: 0,
            bonus_count: 0,
            attacker: None,
            cheats: 0,
            refire: 0,
            frags: [0; 4],
        }
    }
}
