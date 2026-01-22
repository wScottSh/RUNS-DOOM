//! Linedef and Sidedef Records
//!
//! Lines define the edges of sectors and can trigger special actions.

use crate::fixed::Fixed;
use super::SectorId;

/// Unique identifier for a linedef.
pub type LinedefId = u16;

/// Line flags.
#[derive(Clone, Copy, Debug, Default)]
pub struct LineFlags(pub u16);

impl LineFlags {
    pub const BLOCKING: u16 = 0x0001;       // Blocks players and monsters
    pub const BLOCKMONSTERS: u16 = 0x0002;  // Blocks monsters only
    pub const TWOSIDED: u16 = 0x0004;       // Has back side (can see through)
    pub const DONTPEGTOP: u16 = 0x0008;     // Upper texture unpegged
    pub const DONTPEGBOTTOM: u16 = 0x0010;  // Lower texture unpegged
    pub const SECRET: u16 = 0x0020;         // Secret (shows as wall on automap)
    pub const SOUNDBLOCK: u16 = 0x0040;     // Blocks sound propagation
    pub const DONTDRAW: u16 = 0x0080;       // Hidden on automap
    pub const MAPPED: u16 = 0x0100;         // Already seen on automap
    
    #[inline]
    pub fn has(&self, flag: u16) -> bool {
        (self.0 & flag) != 0
    }
}

/// Line special types (actions when activated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LineSpecial(pub u16);

impl LineSpecial {
    pub const NONE: Self = Self(0);
    
    // Door types
    pub const DR_DOOR_OPEN_WAIT_CLOSE: Self = Self(1);
    pub const W1_DOOR_OPEN_STAY: Self = Self(2);
    pub const W1_DOOR_CLOSE: Self = Self(3);
    pub const W1_DOOR_OPEN_WAIT_CLOSE: Self = Self(4);
    pub const W1_FLOOR_RAISE_LIC: Self = Self(5);  // Raise floor to lowest ceiling
    
    // Lift types
    pub const SR_LIFT_LOWER_WAIT_RAISE: Self = Self(62);
    pub const S1_LIFT_LOWER_WAIT_RAISE: Self = Self(21);
    
    // ... many more line types
    
    /// Is this a manual (player-activated) trigger?
    pub fn is_manual(&self) -> bool {
        let t = self.0;
        // D = Door, S = Switch manual triggers
        (t >= 1 && t <= 4) || (t >= 26 && t <= 28) || (t >= 31 && t <= 34)
    }
}

/// Sidedef Record - texture and sector reference for one side of a line.
#[derive(Clone, Debug, Default)]
pub struct SidedefRecord {
    /// Texture offsets
    pub x_offset: i16,
    pub y_offset: i16,
    
    /// Texture indices (indexes into texture table, -1 = no texture)
    pub top_texture: i16,
    pub bottom_texture: i16,
    pub mid_texture: i16,
    
    /// Which sector this side faces
    pub sector: SectorId,
}

/// Linedef Record - a line segment defining sector boundaries.
#[derive(Clone, Debug)]
pub struct LinedefRecord {
    pub id: LinedefId,
    
    /// Vertex endpoints (indices into vertex array)
    pub v1: u16,
    pub v2: u16,
    
    /// Line properties
    pub flags: LineFlags,
    pub special: LineSpecial,
    pub tag: i16,
    
    /// Sidedef indices (-1 = no sidedef)
    pub front_sidedef: i16,
    pub back_sidedef: i16,
    
    // Precomputed for collision/rendering
    pub dx: Fixed,
    pub dy: Fixed,
    
    /// Bounding box for quick rejection
    pub bbox: [Fixed; 4],  // top, bottom, left, right
    
    /// Which side of line the sound came from (for AI)
    pub sound_org_x: Fixed,
    pub sound_org_y: Fixed,
}

impl Default for LinedefRecord {
    fn default() -> Self {
        Self {
            id: 0,
            v1: 0,
            v2: 0,
            flags: LineFlags::default(),
            special: LineSpecial::NONE,
            tag: 0,
            front_sidedef: -1,
            back_sidedef: -1,
            dx: Fixed::default(),
            dy: Fixed::default(),
            bbox: [Fixed::default(); 4],
            sound_org_x: Fixed::default(),
            sound_org_y: Fixed::default(),
        }
    }
}

/// Vertex - a point in map space.
#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}
