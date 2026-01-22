//! Sector Record
//!
//! Represents a convex polygon area in the map with uniform
//! floor/ceiling heights and lighting level.

use crate::fixed::Fixed;

/// Unique identifier for a sector.
pub type SectorId = u16;

/// Sector special types (floor/ceiling behaviors).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u16)]
pub enum SectorSpecial {
    #[default]
    None = 0,
    LightBlinks = 1,
    LightFast = 2,
    LightSlow = 3,
    DamageHellslime = 4,
    Damage10 = 5,
    // ... more special types
    DamageEnd = 11,
    LightSync = 12,
    LightFlicker = 13,
    Damage20 = 16,
    LightFlash = 17,
}

/// Sector Record - a distinct area in the map.
#[derive(Clone, Debug)]
pub struct SectorRecord {
    pub id: SectorId,
    
    // Heights (in fixed-point)
    pub floor_height: Fixed,
    pub ceiling_height: Fixed,
    
    // Textures (indices into texture table)
    pub floor_pic: u16,
    pub ceiling_pic: u16,
    
    // Lighting (0-255)
    pub light_level: i16,
    
    // Special behavior
    pub special: SectorSpecial,
    pub tag: i16,               // Tag for linedef triggers
    
    // Dynamic state (updated by SectorProcessor)
    pub sound_target: Option<u32>,  // Mobj that made noise
    
    // Moving sector state (doors, lifts, crushers)
    pub is_moving: bool,
    pub target_height: Fixed,       // Target floor/ceiling height
    pub move_speed: Fixed,          // Current movement speed
}

impl Default for SectorRecord {
    fn default() -> Self {
        Self {
            id: 0,
            floor_height: Fixed::default(),
            ceiling_height: Fixed::from_int(128),
            floor_pic: 0,
            ceiling_pic: 0,
            light_level: 160,
            special: SectorSpecial::None,
            tag: 0,
            sound_target: None,
            is_moving: false,
            target_height: Fixed::default(),
            move_speed: Fixed::default(),
        }
    }
}
