//! Mobile Object (Mobj) Record
//!
//! Represents any dynamic entity in the game world: players, monsters,
//! projectiles, decorations, and pickups. This is Doom's `mobj_t`.

use crate::fixed::{Fixed, Angle};

/// Unique identifier for a mobile object.
pub type MobjId = u32;

/// Mobile object type (MT_* in Doom).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum MobjType {
    Player = 0,
    // Monsters
    Possessed = 1,      // Former Human (Zombieman)
    Shotguy = 2,        // Former Sergeant
    Troop = 3,          // Imp
    Sergeant = 4,       // Demon (Pinky)
    Shadows = 5,        // Spectre
    Head = 6,           // Cacodemon
    Skull = 7,          // Lost Soul
    Knight = 8,         // Hell Knight
    Bruiser = 9,        // Baron of Hell
    Spider = 10,        // Spider Mastermind
    Baby = 11,          // Arachnotron
    Cyborg = 12,        // Cyberdemon
    Pain = 13,          // Pain Elemental
    Fatso = 14,         // Mancubus
    Chainguy = 15,      // Chaingunner
    Undead = 16,        // Revenant
    Vile = 17,          // Arch-vile
    // Projectiles
    Rocket = 100,
    Plasma = 101,
    BfgBall = 102,
    Tracer = 103,       // Revenant missile
    // Items
    Clip = 200,
    Shell = 201,
    // ... more types defined as needed
    Unknown = 0xFFFF,
}

/// Mobj flags (MF_* in Doom).
#[derive(Clone, Copy, Debug, Default)]
pub struct MobjFlags(pub u32);

impl MobjFlags {
    pub const SPECIAL: u32 = 0x00000001;    // Call P_TouchSpecialThing when touched
    pub const SOLID: u32 = 0x00000002;      // Block movement
    pub const SHOOTABLE: u32 = 0x00000004;  // Can be damaged
    pub const NOSECTOR: u32 = 0x00000008;   // Not in sector links
    pub const NOBLOCKMAP: u32 = 0x00000010; // Not in blockmap
    pub const AMBUSH: u32 = 0x00000020;     // Deaf monster
    pub const JUSTHIT: u32 = 0x00000040;    // Just took damage
    pub const JUSTATTACKED: u32 = 0x00000080; // Just attacked
    pub const SPAWNCEILING: u32 = 0x00000100; // Hang from ceiling
    pub const NOGRAVITY: u32 = 0x00000200;  // No gravity
    pub const DROPOFF: u32 = 0x00000400;    // Can jump off ledges
    pub const PICKUP: u32 = 0x00000800;     // Can pick up items
    pub const NOCLIP: u32 = 0x00001000;     // No clipping
    pub const SLIDE: u32 = 0x00002000;      // Slide move
    pub const FLOAT: u32 = 0x00004000;      // Flying monster
    pub const TELEPORT: u32 = 0x00008000;   // Don't cross teleporters
    pub const MISSILE: u32 = 0x00010000;    // Is a projectile
    pub const DROPPED: u32 = 0x00020000;    // Dropped by monster
    pub const SHADOW: u32 = 0x00040000;     // Partial invisibility (spectre)
    pub const NOBLOOD: u32 = 0x00080000;    // Don't bleed when shot
    pub const CORPSE: u32 = 0x00100000;     // Is a corpse
    pub const INFLOAT: u32 = 0x00200000;    // Floating to target height
    pub const COUNTKILL: u32 = 0x00400000;  // Count towards kills
    pub const COUNTITEM: u32 = 0x00800000;  // Count towards items
    pub const SKULLFLY: u32 = 0x01000000;   // Lost Soul charging
    pub const NOTDMATCH: u32 = 0x02000000;  // Don't spawn in deathmatch
    
    #[inline]
    pub fn has(&self, flag: u32) -> bool {
        (self.0 & flag) != 0
    }
    
    #[inline]
    pub fn set(&mut self, flag: u32) {
        self.0 |= flag;
    }
    
    #[inline]
    pub fn clear(&mut self, flag: u32) {
        self.0 &= !flag;
    }
}

/// State identifier for animation/behavior state machine.
pub type StateId = u16;

/// Mobile Object Record - the core entity type in Doom.
///
/// Following RUNS convention, fields are namespaced:
/// - `doom:*` - Doom-specific game state
/// - `runs:transform` - Standard spatial data
#[derive(Clone, Debug)]
pub struct MobjRecord {
    // Identity
    pub id: MobjId,
    pub mobj_type: MobjType,
    
    // Spatial (runs:transform equivalent)
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    
    // Velocity (doom:velocity)
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    
    // Physical properties
    pub radius: Fixed,
    pub height: Fixed,
    pub floor_z: Fixed,
    pub ceiling_z: Fixed,
    
    // Game state (doom:*)
    pub health: i32,
    pub flags: MobjFlags,
    pub state: StateId,
    pub tics: i32,          // Tics remaining in current state
    pub sprite: u16,        // Current sprite
    pub frame: u16,         // Current frame
    
    // AI/behavior
    pub target: Option<MobjId>,     // Attack target
    pub tracer: Option<MobjId>,     // For homing missiles
    pub threshold: i32,             // Attack threshold
    pub reaction_time: i32,
    pub move_count: i32,            // Movement counter for AI
    pub move_dir: u8,               // Current movement direction (0-7)
    
    // Sector linkage
    pub subsector: Option<u32>,     // Current subsector
    
    // Player-specific (only used if mobj_type == Player)
    pub player_id: Option<u8>,
}

impl Default for MobjRecord {
    fn default() -> Self {
        Self {
            id: 0,
            mobj_type: MobjType::Unknown,
            x: Fixed::default(),
            y: Fixed::default(),
            z: Fixed::default(),
            angle: Angle::default(),
            momx: Fixed::default(),
            momy: Fixed::default(),
            momz: Fixed::default(),
            radius: Fixed::from_int(20),    // Default radius
            height: Fixed::from_int(56),    // Default height
            floor_z: Fixed::default(),
            ceiling_z: Fixed::default(),
            health: 0,
            flags: MobjFlags::default(),
            state: 0,
            tics: 0,
            sprite: 0,
            frame: 0,
            target: None,
            tracer: None,
            threshold: 0,
            reaction_time: 8,
            move_count: 0,
            move_dir: 0,
            subsector: None,
            player_id: None,
        }
    }
}
