//! RUNS Records - Pure data containers for all game state.
//!
//! Records are the "atoms" of the RUNS architecture - they hold data
//! but have no methods or behavior. All logic lives in Processors.

pub mod mobj;
pub mod sector;
pub mod linedef;
pub mod player;
pub mod world;

pub use mobj::*;
pub use sector::*;
pub use linedef::*;
pub use player::*;
pub use world::*;
