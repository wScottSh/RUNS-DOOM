//! WAD Parser
//!
//! Parses the WAD file format (header, directory, lumps).

use std::collections::HashMap;

/// WAD file header.
#[derive(Debug)]
pub struct WadHeader {
    pub identification: [u8; 4], // "IWAD" or "PWAD"
    pub num_lumps: u32,
    pub info_table_offset: u32,
}

/// A lump in the WAD file.
#[derive(Debug, Clone)]
pub struct Lump {
    pub name: String,
    pub offset: usize,
    pub size: usize,
}

/// Parsed WAD file.
#[derive(Debug)]
pub struct Wad {
    pub is_iwad: bool,
    pub lumps: Vec<Lump>,
    pub lump_map: HashMap<String, usize>,
    pub data: Vec<u8>,
}

impl Wad {
    /// Parse a WAD file from raw bytes.
    pub fn parse(data: Vec<u8>) -> Result<Self, WadError> {
        if data.len() < 12 {
            return Err(WadError::TooSmall);
        }
        
        // Parse header
        let identification = [data[0], data[1], data[2], data[3]];
        let is_iwad = &identification == b"IWAD";
        let is_pwad = &identification == b"PWAD";
        
        if !is_iwad && !is_pwad {
            return Err(WadError::InvalidHeader);
        }
        
        let num_lumps = read_u32(&data, 4) as usize;
        let info_table_offset = read_u32(&data, 8) as usize;
        
        if info_table_offset + num_lumps * 16 > data.len() {
            return Err(WadError::TooSmall);
        }
        
        // Parse lump directory
        let mut lumps = Vec::with_capacity(num_lumps);
        let mut lump_map = HashMap::new();
        
        for i in 0..num_lumps {
            let entry_offset = info_table_offset + i * 16;
            
            let offset = read_u32(&data, entry_offset) as usize;
            let size = read_u32(&data, entry_offset + 4) as usize;
            
            // Read name (8 bytes, null-terminated)
            let name_bytes = &data[entry_offset + 8..entry_offset + 16];
            let name = String::from_utf8_lossy(name_bytes)
                .trim_end_matches('\0')
                .to_uppercase();
            
            lump_map.insert(name.clone(), lumps.len());
            lumps.push(Lump { name, offset, size });
        }
        
        Ok(Self {
            is_iwad,
            lumps,
            lump_map,
            data,
        })
    }
    
    /// Get a lump by name.
    pub fn get_lump(&self, name: &str) -> Option<&[u8]> {
        let idx = *self.lump_map.get(name)?;
        let lump = &self.lumps[idx];
        if lump.offset + lump.size <= self.data.len() {
            Some(&self.data[lump.offset..lump.offset + lump.size])
        } else {
            None
        }
    }
    
    /// Get lump index by name.
    pub fn get_lump_index(&self, name: &str) -> Option<usize> {
        self.lump_map.get(name).copied()
    }
    
    /// Get lump data by index.
    pub fn get_lump_by_index(&self, idx: usize) -> Option<&[u8]> {
        let lump = self.lumps.get(idx)?;
        if lump.offset + lump.size <= self.data.len() {
            Some(&self.data[lump.offset..lump.offset + lump.size])
        } else {
            None
        }
    }
    
    /// Find map lumps (E1M1 format or MAP01 format).
    pub fn find_maps(&self) -> Vec<String> {
        let mut maps = Vec::new();
        
        for lump in &self.lumps {
            // Episode format: E#M#
            if lump.name.len() == 4 
                && lump.name.starts_with('E') 
                && lump.name.chars().nth(2) == Some('M') 
            {
                maps.push(lump.name.clone());
            }
            // Doom 2 format: MAP##
            else if lump.name.len() == 5 && lump.name.starts_with("MAP") {
                maps.push(lump.name.clone());
            }
        }
        
        maps
    }
}

/// WAD parsing error.
#[derive(Debug)]
pub enum WadError {
    TooSmall,
    InvalidHeader,
    InvalidLump,
}

/// Read a little-endian u32 from data.
fn read_u32(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ])
}

/// Read a little-endian i16 from data.
pub fn read_i16(data: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes([data[offset], data[offset + 1]])
}

/// Read a little-endian u16 from data.
pub fn read_u16(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}
