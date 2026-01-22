//! Player Movement Processor
//!
//! Port of P_MovePlayer, P_CalcHeight, P_PlayerThink.
//! Handles player movement, view bobbing, and weapon state.

use crate::fixed::{Fixed, Angle};
use crate::records::{WorldRecord, InputState, PlayerState, MobjFlags};

/// Maximum movement speed (MAXMOVE in Doom).
const MAXMOVE: i32 = 30 * Fixed::FRACUNIT;

/// Process player intent from input and update movement.
pub fn process_player_movement(world: &mut WorldRecord) {
    for player in &mut world.players {
        if player.player_state != PlayerState::Live {
            continue;
        }
        
        let input = &world.input[player.id as usize];
        let mobj_id = match player.mobj {
            Some(id) => id,
            None => continue,
        };
        
        // Find the player's mobj
        let mobj = match world.mobjs.iter_mut().find(|m| m.id == mobj_id) {
            Some(m) => m,
            None => continue,
        };
        
        // Apply turning
        mobj.angle = mobj.angle + Angle((input.turn as i32 * 65536) as u32);
        
        // Calculate thrust direction
        let angle_int = (mobj.angle.0 >> 19) as usize;
        let forward = input.forward;
        let side = input.side;
        
        if forward != 0 || side != 0 {
            // Approximate sin/cos using lookup (to be implemented)
            // For now, simple approximation
            let angle_rad = (mobj.angle.0 as f64 / u32::MAX as f64) * std::f64::consts::TAU;
            let cos_a = (angle_rad.cos() * Fixed::FRACUNIT as f64) as i32;
            let sin_a = (angle_rad.sin() * Fixed::FRACUNIT as f64) as i32;
            
            // Apply forward thrust
            let mut momx = ((forward as i64 * cos_a as i64) >> 16) as i32;
            let mut momy = ((forward as i64 * sin_a as i64) >> 16) as i32;
            
            // Apply side thrust (strafe)
            momx += ((side as i64 * sin_a as i64) >> 16) as i32;
            momy -= ((side as i64 * cos_a as i64) >> 16) as i32;
            
            // Clamp to max speed
            momx = momx.clamp(-MAXMOVE, MAXMOVE);
            momy = momy.clamp(-MAXMOVE, MAXMOVE);
            
            mobj.momx = Fixed::from_raw(mobj.momx.raw() + momx);
            mobj.momy = Fixed::from_raw(mobj.momy.raw() + momy);
        }
        
        // Apply friction
        if mobj.z.raw() <= mobj.floor_z.raw() {
            // On ground - apply friction
            mobj.momx = Fixed::from_raw((mobj.momx.raw() as i64 * 0xD000 / 0x10000) as i32);
            mobj.momy = Fixed::from_raw((mobj.momy.raw() as i64 * 0xD000 / 0x10000) as i32);
        }
    }
}

/// Calculate view height and bobbing.
pub fn calc_player_height(world: &mut WorldRecord) {
    for player in &mut world.players {
        if player.player_state != PlayerState::Live {
            continue;
        }
        
        let mobj_id = match player.mobj {
            Some(id) => id,
            None => continue,
        };
        
        let mobj = match world.mobjs.iter().find(|m| m.id == mobj_id) {
            Some(m) => m,
            None => continue,
        };
        
        // Calculate bob based on player speed
        let speed_sq = (mobj.momx.raw() as i64 * mobj.momx.raw() as i64
                      + mobj.momy.raw() as i64 * mobj.momy.raw() as i64) >> 16;
        
        // Bob is sinusoidal based on tic count
        let bob_angle = ((world.time.tic as i32 * 16) & 0x1FFF) as f64 / 8192.0 * std::f64::consts::TAU;
        let bob = ((speed_sq as f64).sqrt() * bob_angle.sin() * 0.5) as i32;
        
        player.bob = Fixed::from_raw(bob.clamp(-16 * Fixed::FRACUNIT, 16 * Fixed::FRACUNIT));
        player.viewz = Fixed::from_raw(mobj.z.raw() + player.viewheight.raw() + player.bob.raw());
    }
}
