//! Projectile Processor
//!
//! Handles projectile movement, collision, and explosion.
//! Also handles weapon firing and ammo consumption.

use crate::fixed::{Fixed, Angle};
use crate::records::{WorldRecord, MobjRecord, MobjType, MobjFlags, InputState, WeaponType, AmmoType, PlayerState};

/// Process all projectiles.
pub fn process_projectiles(world: &mut WorldRecord) {
    let projectile_ids: Vec<u32> = world.mobjs.iter()
        .filter(|m| m.flags.has(MobjFlags::MISSILE))
        .map(|m| m.id)
        .collect();
    
    for id in projectile_ids {
        process_projectile(world, id);
    }
}

/// Process a single projectile.
fn process_projectile(world: &mut WorldRecord, mobj_id: u32) {
    let mobj = match world.get_mobj(mobj_id) {
        Some(m) => m.clone(),
        None => return,
    };
    
    // Move projectile
    let new_x = mobj.x + mobj.momx;
    let new_y = mobj.y + mobj.momy;
    let new_z = mobj.z + mobj.momz;
    
    // Check for collision with walls
    // TODO: Use collision processor
    
    // Check for collision with mobjs
    for other in &world.mobjs {
        if other.id == mobj_id {
            continue;
        }
        if !other.flags.has(MobjFlags::SHOOTABLE) {
            continue;
        }
        
        // Simple distance check
        let dx = (other.x.raw() - new_x.raw()).abs();
        let dy = (other.y.raw() - new_y.raw()).abs();
        let combined_radius = mobj.radius.raw() + other.radius.raw();
        
        if dx < combined_radius && dy < combined_radius {
            // Hit something!
            explode_projectile(world, mobj_id, Some(other.id));
            return;
        }
    }
    
    // Update position
    if let Some(m) = world.get_mobj_mut(mobj_id) {
        m.x = new_x;
        m.y = new_y;
        m.z = new_z;
    }
}

/// Explode a projectile and deal damage.
fn explode_projectile(world: &mut WorldRecord, projectile_id: u32, target_id: Option<u32>) {
    let projectile = match world.get_mobj(projectile_id) {
        Some(m) => m.clone(),
        None => return,
    };
    
    // Determine damage based on projectile type
    let damage = match projectile.mobj_type {
        MobjType::Rocket => world.prng.range(8) * 8 + 8,
        MobjType::Plasma => world.prng.range(8) * 5 + 5,
        MobjType::BfgBall => 100, // BFG ball does splash damage differently
        _ => world.prng.range(8) * 3 + 3,
    };
    
    // Apply damage to target
    if let Some(target_id) = target_id {
        if let Some(target) = world.get_mobj_mut(target_id) {
            target.health -= damage;
            if target.health <= 0 {
                // TODO: Kill mobj, transition to death state
                target.flags.clear(MobjFlags::SOLID);
                target.flags.set(MobjFlags::CORPSE);
            }
        }
    }
    
    // Remove projectile
    world.remove_mobj(projectile_id);
    
    // TODO: Spawn explosion sprite
}

/// Process weapon states for all players.
pub fn process_weapons(world: &mut WorldRecord) {
    for player_idx in 0..world.players.len() {
        let input = world.input[player_idx].clone();
        process_player_weapon(world, player_idx, &input);
    }
}

/// Process weapon for a single player.
fn process_player_weapon(world: &mut WorldRecord, player_idx: usize, input: &InputState) {
    let player = &world.players[player_idx];
    
    if player.player_state != PlayerState::Live {
        return;
    }
    
    // Check for fire button
    if input.buttons & InputState::BT_ATTACK != 0 {
        fire_weapon(world, player_idx);
    }
    
    // Decrement weapon state tics
    world.players[player_idx].psprite_tics -= 1;
}

/// Fire the currently equipped weapon.
fn fire_weapon(world: &mut WorldRecord, player_idx: usize) {
    let player = &world.players[player_idx];
    let weapon = player.ready_weapon;
    
    // Check ammo
    let ammo_type = weapon_ammo(weapon);
    if ammo_type != AmmoType::NoAmmo {
        let ammo = player.ammo[ammo_type as usize];
        if ammo <= 0 {
            // No ammo - click
            // TODO: Play empty sound, auto-switch weapon
            return;
        }
    }
    
    let mobj_id = match player.mobj {
        Some(id) => id,
        None => return,
    };
    
    // Get player position and angle
    let mobj = match world.get_mobj(mobj_id) {
        Some(m) => m.clone(),
        None => return,
    };
    
    // Spawn projectile based on weapon
    match weapon {
        WeaponType::Pistol | WeaponType::Chaingun => {
            // Hitscan weapon
            // TODO: Fire hitscan
        }
        WeaponType::Shotgun | WeaponType::SuperShotgun => {
            // Multiple hitscan pellets
            // TODO: Fire pellets
        }
        WeaponType::RocketLauncher => {
            spawn_projectile(world, mobj_id, MobjType::Rocket);
        }
        WeaponType::PlasmaRifle => {
            spawn_projectile(world, mobj_id, MobjType::Plasma);
        }
        WeaponType::Bfg9000 => {
            spawn_projectile(world, mobj_id, MobjType::BfgBall);
        }
        WeaponType::Fist | WeaponType::Chainsaw => {
            // Melee attack
            // TODO: P_LineAttack with melee range
        }
    }
    
    // Consume ammo
    if ammo_type != AmmoType::NoAmmo {
        let ammo_use = match weapon {
            WeaponType::SuperShotgun => 2,
            WeaponType::Bfg9000 => 40,
            _ => 1,
        };
        world.players[player_idx].ammo[ammo_type as usize] -= ammo_use;
    }
    
    // Increment refire counter
    world.players[player_idx].refire += 1;
}

/// Get the ammo type for a weapon.
fn weapon_ammo(weapon: WeaponType) -> AmmoType {
    match weapon {
        WeaponType::Fist | WeaponType::Chainsaw => AmmoType::NoAmmo,
        WeaponType::Pistol | WeaponType::Chaingun => AmmoType::Clip,
        WeaponType::Shotgun | WeaponType::SuperShotgun => AmmoType::Shell,
        WeaponType::RocketLauncher => AmmoType::Rocket,
        WeaponType::PlasmaRifle | WeaponType::Bfg9000 => AmmoType::Cell,
    }
}

/// Spawn a projectile from a shooter.
fn spawn_projectile(world: &mut WorldRecord, shooter_id: u32, proj_type: MobjType) {
    let shooter = match world.get_mobj(shooter_id) {
        Some(m) => m.clone(),
        None => return,
    };
    
    // Calculate projectile velocity
    let speed = Fixed::from_int(match proj_type {
        MobjType::Rocket => 20,
        MobjType::Plasma => 25,
        MobjType::BfgBall => 25,
        _ => 20,
    });
    
    // Calculate direction from shooter angle
    let angle_rad = (shooter.angle.0 as f64 / u32::MAX as f64) * std::f64::consts::TAU;
    let momx = Fixed::from_raw((speed.raw() as f64 * angle_rad.cos()) as i32);
    let momy = Fixed::from_raw((speed.raw() as f64 * angle_rad.sin()) as i32);
    
    // Create projectile mobj
    let projectile = MobjRecord {
        id: 0, // Will be assigned by spawn
        mobj_type: proj_type,
        x: shooter.x + momx, // Spawn slightly ahead
        y: shooter.y + momy,
        z: shooter.z + Fixed::from_int(32), // Eye height
        angle: shooter.angle,
        momx,
        momy,
        momz: Fixed::default(), // TODO: Calculate from aim slope
        radius: Fixed::from_int(11),
        height: Fixed::from_int(8),
        flags: MobjFlags(MobjFlags::MISSILE | MobjFlags::DROPOFF | MobjFlags::NOGRAVITY),
        target: shooter.target,
        ..Default::default()
    };
    
    world.spawn_mobj(projectile);
}
