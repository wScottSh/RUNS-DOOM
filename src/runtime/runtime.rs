//! Runtime
//!
//! WASM entry points and browser bindings for running the game.

use wasm_bindgen::prelude::*;
use wasm_bindgen::Clamped;
use web_sys::{CanvasRenderingContext2d, ImageData};

use crate::records::{WorldRecord, PlayerRecord, InputState};
use crate::processors::render::{Framebuffer, SCREEN_WIDTH, SCREEN_HEIGHT};
use crate::network::run_tic;
use crate::wad::{Wad, load_map};

/// The Doom palette (256 colors, RGB).
/// This is a simplified version - full palette would be loaded from WAD.
static PALETTE: [[u8; 3]; 256] = {
    let mut pal = [[0u8; 3]; 256];
    // Initialize with a gradient for now
    // TODO: Load from PLAYPAL lump
    let mut i = 0;
    while i < 256 {
        pal[i] = [(i as u8).wrapping_mul(17), (i as u8).wrapping_mul(13), (i as u8).wrapping_mul(19)];
        i += 1;
    }
    // Some specific colors
    pal[0] = [0, 0, 0];       // Black
    pal[4] = [255, 0, 0];     // Red (crosshair)
    pal[64] = [0, 0, 128];    // Dark blue (sky)
    pal[96] = [64, 64, 64];   // Gray (floor)
    pal
};

/// Game state wrapper for WASM.
#[wasm_bindgen]
pub struct DoomGame {
    world: WorldRecord,
    framebuffer: Framebuffer,
    rgba_buffer: Vec<u8>,
    running: bool,
}

#[wasm_bindgen]
impl DoomGame {
    /// Create a new game instance.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let mut world = WorldRecord::new();
        
        // Initialize a single player
        world.players.push(PlayerRecord::default());
        world.num_players = 1;
        
        Self {
            world,
            framebuffer: Framebuffer::default(),
            rgba_buffer: vec![0; SCREEN_WIDTH * SCREEN_HEIGHT * 4],
            running: false,
        }
    }
    
    /// Load a WAD file and start the game.
    #[wasm_bindgen]
    pub fn load_wad(&mut self, data: &[u8]) -> Result<(), JsValue> {
        let wad = Wad::parse(data.to_vec())
            .map_err(|e| JsValue::from_str(&format!("WAD parse error: {:?}", e)))?;
        
        web_sys::console::log_1(&format!(
            "Loaded WAD: {} lumps, maps: {:?}",
            wad.lumps.len(),
            wad.find_maps()
        ).into());
        
        // Find first map
        let maps = wad.find_maps();
        let map_name = maps.first()
            .ok_or_else(|| JsValue::from_str("No maps found in WAD"))?;
        
        // Load the map
        load_map(&wad, map_name, &mut self.world)
            .map_err(|e| JsValue::from_str(&format!("Map load error: {:?}", e)))?;
        
        web_sys::console::log_1(&format!(
            "Loaded map {}: {} things, {} sectors, {} linedefs",
            map_name,
            self.world.mobjs.len(),
            self.world.sectors.len(),
            self.world.linedefs.len()
        ).into());
        
        self.running = true;
        
        Ok(())
    }
    
    /// Set input state for the current frame.
    #[wasm_bindgen]
    pub fn set_input(&mut self, forward: i32, side: i32, turn: i16, buttons: u32) {
        if !self.world.players.is_empty() {
            let input = &mut self.world.input[0];
            input.forward = forward;
            input.side = side;
            input.turn = turn;
            input.buttons = buttons;
        }
    }
    
    /// Run one game tic (35 Hz).
    #[wasm_bindgen]
    pub fn run_tic(&mut self) {
        if !self.running {
            return;
        }
        
        run_tic(&mut self.world, &mut self.framebuffer);
    }
    
    /// Get the framebuffer as RGBA data for canvas rendering.
    #[wasm_bindgen]
    pub fn get_rgba_buffer(&mut self) -> Vec<u8> {
        // Convert indexed palette to RGBA
        for (i, &palette_index) in self.framebuffer.pixels.iter().enumerate() {
            let [r, g, b] = PALETTE[palette_index as usize];
            let rgba_offset = i * 4;
            self.rgba_buffer[rgba_offset] = r;
            self.rgba_buffer[rgba_offset + 1] = g;
            self.rgba_buffer[rgba_offset + 2] = b;
            self.rgba_buffer[rgba_offset + 3] = 255; // Full opacity
        }
        
        self.rgba_buffer.clone()
    }
    
    /// Render to a canvas context.
    #[wasm_bindgen]
    pub fn render_to_canvas(&mut self, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        let rgba = self.get_rgba_buffer();
        
        let image_data = ImageData::new_with_u8_clamped_array_and_sh(
            Clamped(&rgba),
            SCREEN_WIDTH as u32,
            SCREEN_HEIGHT as u32,
        )?;
        
        ctx.put_image_data(&image_data, 0.0, 0.0)?;
        
        Ok(())
    }
    
    /// Get screen dimensions.
    #[wasm_bindgen]
    pub fn screen_width(&self) -> usize {
        SCREEN_WIDTH
    }
    
    #[wasm_bindgen]
    pub fn screen_height(&self) -> usize {
        SCREEN_HEIGHT
    }
    
    /// Get current tic count.
    #[wasm_bindgen]
    pub fn get_tic(&self) -> u32 {
        self.world.time.tic
    }
}

impl Default for DoomGame {
    fn default() -> Self {
        Self::new()
    }
}
