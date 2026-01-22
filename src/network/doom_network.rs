//! Doom Network
//!
//! The directed graph of Processors matching Doom's tic execution order.
//! This is the "motherboard" that connects all the processors.

use crate::records::WorldRecord;
use crate::processors::{
    clear_input, process_input,
    process_player_movement, calc_player_height,
    process_collision,
    process_ai,
    process_projectiles, process_weapons,
    process_sector_specials,
    render::{Framebuffer, render_player_view},
};

/// Execute one game tic.
///
/// This runs all processors in the correct order, matching
/// Doom's original G_Ticker execution flow.
pub fn run_tic(world: &mut WorldRecord, fb: &mut Framebuffer) {
    // Phase 1: Input (already populated by runtime)
    // Input is set before run_tic is called
    
    // Phase 2: Player movement
    process_player_movement(world);
    calc_player_height(world);
    
    // Phase 3: Collision (apply momentum)
    process_collision(world);
    
    // Phase 4: AI (monster behavior)
    process_ai(world);
    
    // Phase 5: Projectiles and weapons
    process_projectiles(world);
    process_weapons(world);
    
    // Phase 6: World updates (sectors, lighting)
    process_sector_specials(world);
    
    // Phase 7: Render
    render_player_view(world, 0, fb);
    
    // Advance time
    world.time.tic += 1;
    world.time.total_tics += 1;
    world.time.level_time += 1;
    
    // Clear input for next tic
    clear_input(world);
}

/// The network definition as data (for introspection/debugging).
pub const DOOM_NETWORK: &[&str] = &[
    "InputProcessor",
    "PlayerIntentProcessor",
    "PlayerMovementProcessor",
    "CollisionProcessor",
    "AIProcessor",
    "ProjectileProcessor",
    "WeaponProcessor",
    "SectorProcessor",
    "LightingProcessor",
    "RenderProcessor",
];
