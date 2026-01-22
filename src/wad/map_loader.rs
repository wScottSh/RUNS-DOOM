//! Map Loader
//!
//! Converts WAD map lumps into Records.

use crate::fixed::Fixed;
use crate::records::*;
use super::{Wad, read_i16, read_u16};

/// Load a map from a WAD file.
pub fn load_map(wad: &Wad, map_name: &str, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    // Find the map marker lump
    let map_idx = wad.get_lump_index(map_name)
        .ok_or(MapLoadError::MapNotFound)?;
    
    // Map lumps follow the marker in this order:
    // THINGS, LINEDEFS, SIDEDEFS, VERTEXES, SEGS, SSECTORS, NODES, SECTORS, REJECT, BLOCKMAP
    
    load_vertices(wad, map_idx + 4, world)?;
    load_sectors(wad, map_idx + 8, world)?;
    load_sidedefs(wad, map_idx + 3, world)?;
    load_linedefs(wad, map_idx + 2, world)?;
    load_things(wad, map_idx + 1, world)?;
    load_nodes(wad, map_idx + 7, world)?;
    load_segs(wad, map_idx + 5, world)?;
    load_subsectors(wad, map_idx + 6, world)?;
    load_blockmap(wad, map_idx + 10, world)?;
    
    Ok(())
}

fn load_vertices(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    let count = data.len() / 4;
    
    world.vertices.clear();
    world.vertices.reserve(count);
    
    for i in 0..count {
        let offset = i * 4;
        let x = read_i16(data, offset);
        let y = read_i16(data, offset + 2);
        
        world.vertices.push(Vertex {
            x: Fixed::from_int(x as i32),
            y: Fixed::from_int(y as i32),
        });
    }
    
    Ok(())
}

fn load_sectors(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    let count = data.len() / 26;
    
    world.sectors.clear();
    world.sectors.reserve(count);
    
    for i in 0..count {
        let offset = i * 26;
        
        world.sectors.push(SectorRecord {
            id: i as u16,
            floor_height: Fixed::from_int(read_i16(data, offset) as i32),
            ceiling_height: Fixed::from_int(read_i16(data, offset + 2) as i32),
            floor_pic: 0,     // TODO: Parse texture names
            ceiling_pic: 0,
            light_level: read_i16(data, offset + 20),
            special: SectorSpecial::None, // TODO: Parse from data
            tag: read_i16(data, offset + 24),
            ..Default::default()
        });
    }
    
    Ok(())
}

fn load_sidedefs(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    let count = data.len() / 30;
    
    world.sidedefs.clear();
    world.sidedefs.reserve(count);
    
    for i in 0..count {
        let offset = i * 30;
        
        world.sidedefs.push(SidedefRecord {
            x_offset: read_i16(data, offset),
            y_offset: read_i16(data, offset + 2),
            top_texture: 0,    // TODO: Parse texture names
            bottom_texture: 0,
            mid_texture: 0,
            sector: read_u16(data, offset + 28),
        });
    }
    
    Ok(())
}

fn load_linedefs(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    let count = data.len() / 14;
    
    world.linedefs.clear();
    world.linedefs.reserve(count);
    
    for i in 0..count {
        let offset = i * 14;
        
        let v1 = read_u16(data, offset);
        let v2 = read_u16(data, offset + 2);
        
        // Calculate dx, dy for collision
        let v1_pos = &world.vertices[v1 as usize];
        let v2_pos = &world.vertices[v2 as usize];
        let dx = v2_pos.x - v1_pos.x;
        let dy = v2_pos.y - v1_pos.y;
        
        world.linedefs.push(LinedefRecord {
            id: i as u16,
            v1,
            v2,
            flags: LineFlags(read_u16(data, offset + 4)),
            special: LineSpecial(read_u16(data, offset + 6)),
            tag: read_i16(data, offset + 8),
            front_sidedef: read_i16(data, offset + 10),
            back_sidedef: read_i16(data, offset + 12),
            dx,
            dy,
            bbox: [Fixed::default(); 4], // TODO: Calculate
            ..Default::default()
        });
    }
    
    Ok(())
}

fn load_things(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    let count = data.len() / 10;
    
    world.mobjs.clear();
    
    for i in 0..count {
        let offset = i * 10;
        
        let x = read_i16(data, offset);
        let y = read_i16(data, offset + 2);
        let angle = read_u16(data, offset + 4);
        let thing_type = read_u16(data, offset + 6);
        let flags = read_u16(data, offset + 8);
        
        // Convert thing type to mobj type
        let mobj_type = thing_type_to_mobj_type(thing_type);
        
        // Check skill flags
        let skill_mask = match world.skill {
            Skill::Baby | Skill::Easy => 0x0001,
            Skill::Medium => 0x0002,
            Skill::Hard | Skill::Nightmare => 0x0004,
        };
        
        if flags & skill_mask == 0 && flags & 0x0010 == 0 {
            continue; // Not present on this skill level
        }
        
        let mobj = MobjRecord {
            id: world.next_mobj_id,
            mobj_type,
            x: Fixed::from_int(x as i32),
            y: Fixed::from_int(y as i32),
            z: Fixed::default(), // Will be set to floor height
            angle: crate::fixed::Angle::from_degrees(angle as f64),
            ..Default::default()
        };
        
        world.next_mobj_id += 1;
        
        // Check if this is a player start
        if thing_type >= 1 && thing_type <= 4 {
            let player_id = (thing_type - 1) as u8;
            if (player_id as usize) < world.players.len() {
                world.players[player_id as usize].mobj = Some(mobj.id);
            }
        }
        
        world.mobjs.push(mobj);
    }
    
    Ok(())
}

fn load_nodes(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    let count = data.len() / 28;
    
    world.nodes.clear();
    world.nodes.reserve(count);
    
    for i in 0..count {
        let offset = i * 28;
        
        world.nodes.push(BspNode {
            x: read_i16(data, offset),
            y: read_i16(data, offset + 2),
            dx: read_i16(data, offset + 4),
            dy: read_i16(data, offset + 6),
            bbox: [
                [
                    read_i16(data, offset + 8),
                    read_i16(data, offset + 10),
                    read_i16(data, offset + 12),
                    read_i16(data, offset + 14),
                ],
                [
                    read_i16(data, offset + 16),
                    read_i16(data, offset + 18),
                    read_i16(data, offset + 20),
                    read_i16(data, offset + 22),
                ],
            ],
            children: [
                read_u16(data, offset + 24),
                read_u16(data, offset + 26),
            ],
        });
    }
    
    Ok(())
}

fn load_segs(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    let count = data.len() / 12;
    
    world.segs.clear();
    world.segs.reserve(count);
    
    for i in 0..count {
        let offset = i * 12;
        
        world.segs.push(Seg {
            v1: read_u16(data, offset),
            v2: read_u16(data, offset + 2),
            angle: read_i16(data, offset + 4),
            linedef: read_u16(data, offset + 6),
            side: if read_i16(data, offset + 8) != 0 { 1 } else { 0 },
            offset: read_i16(data, offset + 10),
        });
    }
    
    Ok(())
}

fn load_subsectors(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    let count = data.len() / 4;
    
    world.subsectors.clear();
    world.subsectors.reserve(count);
    
    for i in 0..count {
        let offset = i * 4;
        
        world.subsectors.push(Subsector {
            sector: 0, // TODO: Determine from seg/linedef/sidedef
            first_seg: read_u16(data, offset + 2),
            num_segs: read_u16(data, offset),
        });
    }
    
    Ok(())
}

fn load_blockmap(wad: &Wad, idx: usize, world: &mut WorldRecord) -> Result<(), MapLoadError> {
    let data = wad.get_lump_by_index(idx).ok_or(MapLoadError::MissingLump)?;
    
    if data.len() < 8 {
        return Err(MapLoadError::MissingLump);
    }
    
    let origin_x = read_i16(data, 0);
    let origin_y = read_i16(data, 2);
    let width = read_u16(data, 4) as i16;
    let height = read_u16(data, 6) as i16;
    
    world.blockmap = Blockmap {
        origin_x,
        origin_y,
        width,
        height,
        blocks: Vec::new(), // TODO: Parse block lists
    };
    
    Ok(())
}

/// Convert thing type number to MobjType.
fn thing_type_to_mobj_type(thing_type: u16) -> MobjType {
    match thing_type {
        1..=4 => MobjType::Player,
        3004 => MobjType::Possessed,  // Zombieman
        9 => MobjType::Shotguy,
        3001 => MobjType::Troop,      // Imp
        3002 => MobjType::Sergeant,   // Demon
        58 => MobjType::Shadows,      // Spectre
        3005 => MobjType::Head,       // Cacodemon
        3006 => MobjType::Skull,      // Lost Soul
        69 => MobjType::Knight,       // Hell Knight
        3003 => MobjType::Bruiser,    // Baron
        7 => MobjType::Spider,        // Mastermind
        68 => MobjType::Baby,         // Arachnotron
        16 => MobjType::Cyborg,       // Cyberdemon
        _ => MobjType::Unknown,
    }
}

#[derive(Debug)]
pub enum MapLoadError {
    MapNotFound,
    MissingLump,
}
