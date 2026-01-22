//! Sector Specials Processor
//!
//! Handles doors, lifts, crushers, lighting effects, and other
//! sector-based special behaviors.

use crate::fixed::Fixed;
use crate::records::{WorldRecord, SectorSpecial};

/// Speed for standard doors.
const DOOR_SPEED: i32 = 2 * 65536; // 2 units per tic

/// Process all sector specials.
pub fn process_sector_specials(world: &mut WorldRecord) {
    process_moving_sectors(world);
    process_lighting(world);
}

/// Process moving sectors (doors, lifts, crushers).
fn process_moving_sectors(world: &mut WorldRecord) {
    for sector in &mut world.sectors {
        if !sector.is_moving {
            continue;
        }
        
        let current = sector.ceiling_height.raw();
        let target = sector.target_height.raw();
        let speed = sector.move_speed.raw();
        
        if current < target {
            // Moving up
            let new_height = (current + speed).min(target);
            sector.ceiling_height = Fixed::from_raw(new_height);
            
            if new_height >= target {
                sector.is_moving = false;
                // TODO: Check for wait time (for doors)
            }
        } else if current > target {
            // Moving down
            let new_height = (current - speed).max(target);
            sector.ceiling_height = Fixed::from_raw(new_height);
            
            if new_height <= target {
                sector.is_moving = false;
            }
        } else {
            sector.is_moving = false;
        }
    }
}

/// Process lighting effects (strobe, flicker, glow).
fn process_lighting(world: &mut WorldRecord) {
    let tic = world.time.tic;
    
    for sector in &mut world.sectors {
        match sector.special {
            SectorSpecial::LightBlinks => {
                // Blink randomly
                if tic % 8 == 0 && world.prng.p_random() < 64 {
                    sector.light_level = if sector.light_level > 128 { 64 } else { 255 };
                }
            }
            SectorSpecial::LightFast => {
                // Fast strobe
                if tic % 4 == 0 {
                    sector.light_level = if sector.light_level > 128 { 64 } else { 255 };
                }
            }
            SectorSpecial::LightSlow => {
                // Slow strobe
                if tic % 16 == 0 {
                    sector.light_level = if sector.light_level > 128 { 64 } else { 255 };
                }
            }
            SectorSpecial::LightFlicker => {
                // Random flicker
                if world.prng.p_random() < 32 {
                    sector.light_level = (sector.light_level as i32 + world.prng.range(32) - 16)
                        .clamp(0, 255) as i16;
                }
            }
            _ => {}
        }
    }
}

/// Activate a door at the given sector.
pub fn activate_door(world: &mut WorldRecord, sector_id: u16) {
    if (sector_id as usize) >= world.sectors.len() {
        return;
    }
    
    let sector = &mut world.sectors[sector_id as usize];
    
    // Find ceiling height of adjacent sectors for door open height
    // TODO: Calculate from connected linedefs
    let open_height = sector.floor_height + Fixed::from_int(128);
    
    sector.is_moving = true;
    sector.target_height = open_height;
    sector.move_speed = Fixed::from_raw(DOOR_SPEED);
    
    // TODO: Play door sound
}

/// Activate a lift at the given sector.
pub fn activate_lift(world: &mut WorldRecord, sector_id: u16) {
    if (sector_id as usize) >= world.sectors.len() {
        return;
    }
    
    let sector = &mut world.sectors[sector_id as usize];
    
    // Lifts lower floor to lowest adjacent floor, wait, then raise
    // TODO: Find lowest adjacent floor height
    let low_height = Fixed::from_raw(0);
    
    sector.is_moving = true;
    sector.target_height = low_height;
    sector.move_speed = Fixed::from_raw(DOOR_SPEED);
}
