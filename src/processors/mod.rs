//! RUNS Processors - Stateless functions that transform Records.
//!
//! Each Processor reads from and writes to the WorldRecord,
//! implementing one piece of game logic.

pub mod input;
pub mod player_movement;
pub mod collision;
pub mod ai;
pub mod projectile;
pub mod sector_specials;
pub mod render;

pub use input::*;
pub use player_movement::*;
pub use collision::*;
pub use ai::*;
pub use projectile::*;
pub use sector_specials::*;
