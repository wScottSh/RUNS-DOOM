//! Collision Processor
//!
//! Port of P_TryMove, PIT_CheckLine, PIT_CheckThing.
//! Handles movement clipping against walls and other mobjs.

use crate::fixed::Fixed;
use crate::records::{WorldRecord, MobjRecord, MobjFlags, LinedefRecord, LineFlags};

/// Try to move a mobj by its momentum.
/// Returns true if the move was successful.
pub fn try_move_mobj(world: &mut WorldRecord, mobj_id: u32) -> bool {
    let mobj = match world.get_mobj(mobj_id) {
        Some(m) => m.clone(),
        None => return false,
    };
    
    let new_x = mobj.x + mobj.momx;
    let new_y = mobj.y + mobj.momy;
    
    // Check line collisions
    if !check_position(world, &mobj, new_x, new_y) {
        // Movement blocked - try sliding along walls
        // For now, just stop
        if let Some(m) = world.get_mobj_mut(mobj_id) {
            m.momx = Fixed::default();
            m.momy = Fixed::default();
        }
        return false;
    }
    
    // Move successful
    if let Some(m) = world.get_mobj_mut(mobj_id) {
        m.x = new_x;
        m.y = new_y;
    }
    
    true
}

/// Check if a mobj can occupy a position.
pub fn check_position(world: &WorldRecord, mobj: &MobjRecord, x: Fixed, y: Fixed) -> bool {
    // Check blockmap for nearby linedefs
    let block_x = ((x.to_int() - world.blockmap.origin_x as i32) >> 7) as i32;
    let block_y = ((y.to_int() - world.blockmap.origin_y as i32) >> 7) as i32;
    
    if block_x < 0 || block_y < 0 
        || block_x >= world.blockmap.width as i32 
        || block_y >= world.blockmap.height as i32 {
        return false; // Outside map
    }
    
    let block_idx = (block_y * world.blockmap.width as i32 + block_x) as usize;
    if block_idx >= world.blockmap.blocks.len() {
        return false;
    }
    
    // Check each linedef in the block
    for &linedef_id in &world.blockmap.blocks[block_idx] {
        let linedef = &world.linedefs[linedef_id as usize];
        
        // Check if line blocks movement
        if linedef.flags.has(LineFlags::BLOCKING) {
            if line_blocks_mobj(world, linedef, mobj, x, y) {
                return false;
            }
        }
    }
    
    // TODO: Check thing collisions
    
    true
}

/// Check if a line blocks a mobj at the given position.
fn line_blocks_mobj(
    world: &WorldRecord, 
    linedef: &LinedefRecord, 
    mobj: &MobjRecord,
    x: Fixed,
    y: Fixed,
) -> bool {
    let v1 = &world.vertices[linedef.v1 as usize];
    let v2 = &world.vertices[linedef.v2 as usize];
    
    let radius = mobj.radius.raw();
    
    // Simple bounding box check first
    let min_x = v1.x.raw().min(v2.x.raw()) - radius;
    let max_x = v1.x.raw().max(v2.x.raw()) + radius;
    let min_y = v1.y.raw().min(v2.y.raw()) - radius;
    let max_y = v1.y.raw().max(v2.y.raw()) + radius;
    
    if x.raw() < min_x || x.raw() > max_x || y.raw() < min_y || y.raw() > max_y {
        return false; // Outside bounding box
    }
    
    // TODO: Precise line-circle intersection
    // For now, use bounding box as approximation
    true
}

/// Process all mobj movement for this tic.
pub fn process_collision(world: &mut WorldRecord) {
    // Collect mobj IDs (to avoid borrow issues)
    let mobj_ids: Vec<u32> = world.mobjs.iter()
        .filter(|m| m.momx.raw() != 0 || m.momy.raw() != 0)
        .map(|m| m.id)
        .collect();
    
    for id in mobj_ids {
        try_move_mobj(world, id);
    }
}
