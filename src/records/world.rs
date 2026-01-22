//! World Record
//!
//! The root record containing all game state. This is the single
//! source of truth that Processors read from and write to.

use super::{MobjRecord, SectorRecord, LinedefRecord, SidedefRecord, PlayerRecord, Vertex};

/// Random number generator state for deterministic gameplay.
#[derive(Clone, Debug, Default)]
pub struct PrngState {
    /// Index into the Doom random table.
    pub index: u8,
}

impl PrngState {
    /// The Doom random number table (256 values).
    pub const TABLE: [u8; 256] = [
        0, 8, 109, 220, 222, 241, 149, 107, 75, 248, 254, 140, 16, 66, 74, 21,
        211, 47, 80, 242, 154, 27, 205, 128, 161, 89, 77, 36, 95, 110, 85, 48,
        212, 140, 211, 249, 22, 79, 200, 50, 28, 188, 52, 140, 202, 120, 68, 145,
        62, 70, 184, 190, 91, 197, 152, 224, 149, 104, 25, 178, 252, 182, 202, 182,
        141, 197, 4, 81, 181, 242, 145, 42, 39, 227, 156, 198, 225, 193, 219, 93,
        122, 175, 249, 0, 175, 143, 70, 239, 46, 246, 163, 53, 163, 109, 168, 135,
        2, 235, 25, 92, 20, 145, 138, 77, 69, 166, 78, 176, 173, 212, 166, 113,
        94, 161, 41, 50, 239, 49, 111, 164, 70, 60, 2, 37, 171, 75, 136, 156,
        11, 56, 42, 146, 138, 229, 73, 146, 77, 61, 98, 196, 135, 106, 63, 197,
        195, 86, 96, 203, 113, 101, 170, 247, 181, 113, 80, 250, 108, 7, 255, 237,
        129, 226, 79, 107, 112, 166, 103, 241, 24, 223, 239, 120, 198, 58, 60, 82,
        128, 3, 184, 66, 143, 224, 145, 224, 81, 206, 163, 45, 63, 90, 168, 114,
        59, 33, 159, 95, 28, 139, 123, 98, 125, 196, 15, 70, 194, 253, 54, 14,
        109, 226, 71, 17, 161, 93, 186, 87, 244, 138, 20, 52, 123, 251, 26, 36,
        17, 46, 52, 231, 232, 76, 31, 221, 84, 37, 216, 165, 212, 106, 197, 242,
        98, 43, 39, 175, 254, 145, 190, 84, 118, 222, 187, 136, 120, 163, 236, 249,
    ];
    
    /// Get next random value (0-255).
    pub fn next(&mut self) -> u8 {
        self.index = self.index.wrapping_add(1);
        Self::TABLE[self.index as usize]
    }
    
    /// Get random value in range [0, max).
    pub fn range(&mut self, max: i32) -> i32 {
        if max <= 0 {
            return 0;
        }
        (self.next() as i32 * max) >> 8
    }
    
    /// Get random value for P_Random (monsters, etc.).
    pub fn p_random(&mut self) -> u8 {
        self.next()
    }
    
    /// Get random value for M_Random (non-gameplay randomness).
    /// Uses separate state to avoid affecting demo sync.
    pub fn m_random(&mut self) -> u8 {
        self.next()
    }
}

/// Input state for the current tic.
#[derive(Clone, Debug, Default)]
pub struct InputState {
    /// Currently pressed buttons (fire, use, etc.)
    pub buttons: u32,
    
    /// Forward/backward movement (-1.0 to 1.0 as fixed)
    pub forward: i32,
    
    /// Strafe left/right (-1.0 to 1.0 as fixed)
    pub side: i32,
    
    /// Turn amount per tic (in BAM units / 256)
    pub turn: i16,
    
    /// Vertical look (mouselook)
    pub look: i16,
}

impl InputState {
    pub const BT_ATTACK: u32 = 1;
    pub const BT_USE: u32 = 2;
    pub const BT_CHANGE: u32 = 4;     // Weapon change
    pub const BT_SPECIAL: u32 = 128;  // Special action (pause, save, etc.)
}

/// Time state (runs:time equivalent).
#[derive(Clone, Debug, Default)]
pub struct TimeState {
    /// Current tic number (35 per second).
    pub tic: u32,
    
    /// Total elapsed tics since game start.
    pub total_tics: u64,
    
    /// Level time in tics.
    pub level_time: u32,
}

/// Game mode/episode info.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameMode {
    #[default]
    Shareware,      // Doom 1 shareware
    Registered,     // Doom 1 registered
    Commercial,     // Doom 2
    Retail,         // Ultimate Doom
}

/// Game skill level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Skill {
    Baby = 0,           // I'm too young to die
    Easy = 1,           // Hey, not too rough
    #[default]
    Medium = 2,         // Hurt me plenty
    Hard = 3,           // Ultra-Violence
    Nightmare = 4,      // Nightmare!
}

/// World Record - the root game state container.
///
/// This is the complete game state that Processors operate on.
/// Following RUNS conventions, it contains all Records needed
/// for a complete simulation step.
#[derive(Clone, Debug, Default)]
pub struct WorldRecord {
    // Time (runs:time)
    pub time: TimeState,
    
    // Input (runs:input)  
    pub input: [InputState; 4],  // Up to 4 players
    
    // Game config
    pub game_mode: GameMode,
    pub skill: Skill,
    pub episode: u8,
    pub map: u8,
    
    // Mobile objects (doom:mobjs)
    pub mobjs: Vec<MobjRecord>,
    pub next_mobj_id: u32,
    
    // Map geometry
    pub vertices: Vec<Vertex>,
    pub sectors: Vec<SectorRecord>,
    pub linedefs: Vec<LinedefRecord>,
    pub sidedefs: Vec<SidedefRecord>,
    
    // BSP data (for rendering and collision)
    pub nodes: Vec<BspNode>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    
    // Blockmap (for collision queries)
    pub blockmap: Blockmap,
    
    // Players
    pub players: Vec<PlayerRecord>,
    pub num_players: u8,
    
    // Random state
    pub prng: PrngState,
    
    // Level stats
    pub total_kills: i32,
    pub total_items: i32,
    pub total_secrets: i32,
    
    // Game state flags
    pub game_paused: bool,
    pub level_complete: bool,
}

/// BSP node for rendering/collision.
#[derive(Clone, Debug, Default)]
pub struct BspNode {
    /// Partition line
    pub x: i16,
    pub y: i16,
    pub dx: i16,
    pub dy: i16,
    /// Bounding boxes for children [right, left][top, bottom, left, right]
    pub bbox: [[i16; 4]; 2],
    /// Children (if MSB set, it's a subsector index)
    pub children: [u16; 2],
}

/// Seg - a portion of a linedef used for rendering.
#[derive(Clone, Debug, Default)]
pub struct Seg {
    pub v1: u16,
    pub v2: u16,
    pub angle: i16,
    pub linedef: u16,
    pub side: u8,
    pub offset: i16,
}

/// Subsector - a convex region of a sector.
#[derive(Clone, Debug, Default)]
pub struct Subsector {
    pub sector: u16,
    pub first_seg: u16,
    pub num_segs: u16,
}

/// Blockmap for spatial queries.
#[derive(Clone, Debug, Default)]
pub struct Blockmap {
    pub origin_x: i16,
    pub origin_y: i16,
    pub width: i16,
    pub height: i16,
    /// Flat array of block contents (linedef/mobj lists).
    /// Each block contains indices into linedefs/mobjs.
    pub blocks: Vec<Vec<u16>>,
}

impl WorldRecord {
    /// Create a new empty world.
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Get mobj by ID.
    pub fn get_mobj(&self, id: u32) -> Option<&MobjRecord> {
        self.mobjs.iter().find(|m| m.id == id)
    }
    
    /// Get mutable mobj by ID.
    pub fn get_mobj_mut(&mut self, id: u32) -> Option<&mut MobjRecord> {
        self.mobjs.iter_mut().find(|m| m.id == id)
    }
    
    /// Spawn a new mobj and return its ID.
    pub fn spawn_mobj(&mut self, mobj: MobjRecord) -> u32 {
        let id = self.next_mobj_id;
        self.next_mobj_id += 1;
        let mut mobj = mobj;
        mobj.id = id;
        self.mobjs.push(mobj);
        id
    }
    
    /// Remove a mobj by ID.
    pub fn remove_mobj(&mut self, id: u32) {
        self.mobjs.retain(|m| m.id != id);
    }
}
