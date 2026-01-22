//! AI Processor
//!
//! Port of A_* action functions for monster behavior.
//! Handles monster state machines, pathfinding, and attacks.

use crate::records::{WorldRecord, MobjRecord, MobjType, MobjFlags};

/// Process AI for all monsters.
pub fn process_ai(world: &mut WorldRecord) {
    // Collect monster IDs
    let monster_ids: Vec<u32> = world.mobjs.iter()
        .filter(|m| is_monster(m.mobj_type) && m.health > 0)
        .map(|m| m.id)
        .collect();
    
    for id in monster_ids {
        process_monster_ai(world, id);
    }
}

/// Check if a mobj type is a monster.
fn is_monster(mobj_type: MobjType) -> bool {
    matches!(mobj_type,
        MobjType::Possessed | MobjType::Shotguy | MobjType::Troop |
        MobjType::Sergeant | MobjType::Shadows | MobjType::Head |
        MobjType::Skull | MobjType::Knight | MobjType::Bruiser |
        MobjType::Spider | MobjType::Baby | MobjType::Cyborg |
        MobjType::Pain | MobjType::Fatso | MobjType::Chainguy |
        MobjType::Undead | MobjType::Vile
    )
}

/// Process AI for a single monster.
fn process_monster_ai(world: &mut WorldRecord, mobj_id: u32) {
    let mobj = match world.get_mobj(mobj_id) {
        Some(m) => m.clone(),
        None => return,
    };
    
    // Decrement state tics
    if let Some(m) = world.get_mobj_mut(mobj_id) {
        m.tics -= 1;
        if m.tics <= 0 {
            // State transition would happen here
            // TODO: Implement state machine
        }
    }
    
    // If monster has a target, process chase/attack behavior
    if mobj.target.is_some() {
        a_chase(world, mobj_id);
    } else {
        a_look(world, mobj_id);
    }
}

/// A_Look - Monster looks for a player to attack.
fn a_look(world: &mut WorldRecord, mobj_id: u32) {
    // Find nearest visible player
    let mobj = match world.get_mobj(mobj_id) {
        Some(m) => m,
        None => return,
    };
    
    // Simple implementation: target first player if within sight range
    for player in &world.players {
        if let Some(player_mobj_id) = player.mobj {
            if check_sight(world, mobj_id, player_mobj_id) {
                // Found target
                if let Some(m) = world.get_mobj_mut(mobj_id) {
                    m.target = Some(player_mobj_id);
                    // TODO: Play see sound, transition to chase state
                }
                return;
            }
        }
    }
}

/// A_Chase - Monster pursues and attacks its target.
fn a_chase(world: &mut WorldRecord, mobj_id: u32) {
    let mobj = match world.get_mobj(mobj_id) {
        Some(m) => m.clone(),
        None => return,
    };
    
    let target_id = match mobj.target {
        Some(id) => id,
        None => {
            // Lost target, go back to looking
            a_look(world, mobj_id);
            return;
        }
    };
    
    // Check if target is still valid
    let target = match world.get_mobj(target_id) {
        Some(t) => t,
        None => {
            if let Some(m) = world.get_mobj_mut(mobj_id) {
                m.target = None;
            }
            return;
        }
    };
    
    if target.health <= 0 {
        if let Some(m) = world.get_mobj_mut(mobj_id) {
            m.target = None;
        }
        return;
    }
    
    // TODO: Check melee range, check missile range
    // TODO: Move towards target
    // TODO: Face target
    
    // Decrement move counter
    if let Some(m) = world.get_mobj_mut(mobj_id) {
        m.move_count -= 1;
        if m.move_count < 0 {
            // Choose new move direction
            // TODO: Implement pathfinding
            m.move_count = world.prng.range(15) + 1;
        }
    }
}

/// Check if there is a clear line of sight between two mobjs.
fn check_sight(world: &WorldRecord, from_id: u32, to_id: u32) -> bool {
    let from = match world.get_mobj(from_id) {
        Some(m) => m,
        None => return false,
    };
    
    let to = match world.get_mobj(to_id) {
        Some(m) => m,
        None => return false,
    };
    
    // Simple distance check for now
    let dx = (to.x.raw() - from.x.raw()).abs();
    let dy = (to.y.raw() - from.y.raw()).abs();
    let dist_sq = (dx as i64).pow(2) + (dy as i64).pow(2);
    
    // Within ~1024 units
    dist_sq < (1024i64 * 65536).pow(2)
    
    // TODO: Proper reject table and BSP line-of-sight check
}
