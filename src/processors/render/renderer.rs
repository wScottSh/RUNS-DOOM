//! Renderer Processor
//!
//! Software raycaster producing a framebuffer for display.
//! This is a port of R_RenderPlayerView.

use crate::records::WorldRecord;

/// Screen dimensions (classic Doom resolution).
pub const SCREEN_WIDTH: usize = 320;
pub const SCREEN_HEIGHT: usize = 200;

/// Framebuffer (indexed palette, 8-bit per pixel).
pub struct Framebuffer {
    pub pixels: [u8; SCREEN_WIDTH * SCREEN_HEIGHT],
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self {
            pixels: [0; SCREEN_WIDTH * SCREEN_HEIGHT],
        }
    }
}

/// Render a frame for the given player.
pub fn render_player_view(world: &WorldRecord, player_idx: usize, fb: &mut Framebuffer) {
    let player = match world.players.get(player_idx) {
        Some(p) => p,
        None => return,
    };
    
    let mobj_id = match player.mobj {
        Some(id) => id,
        None => return,
    };
    
    let _mobj = match world.get_mobj(mobj_id) {
        Some(m) => m,
        None => return,
    };
    
    // Clear framebuffer
    fb.pixels.fill(0);
    
    // TODO: Implement BSP traversal
    // TODO: Draw walls (R_DrawColumn)
    // TODO: Draw flats (R_DrawSpan)
    // TODO: Draw sprites (R_DrawMaskedColumn)
    // TODO: Draw player weapon sprite
    
    // For now, draw a test pattern
    draw_test_pattern(fb);
}

/// Draw a test pattern to verify rendering pipeline.
fn draw_test_pattern(fb: &mut Framebuffer) {
    // Draw sky (top half)
    for y in 0..SCREEN_HEIGHT / 2 {
        for x in 0..SCREEN_WIDTH {
            fb.pixels[y * SCREEN_WIDTH + x] = 64 + (y % 32) as u8; // Blue gradient
        }
    }
    
    // Draw floor (bottom half)
    for y in SCREEN_HEIGHT / 2..SCREEN_HEIGHT {
        for x in 0..SCREEN_WIDTH {
            fb.pixels[y * SCREEN_WIDTH + x] = 96 + ((y - SCREEN_HEIGHT / 2) % 32) as u8;
        }
    }
    
    // Draw crosshair
    let cx = SCREEN_WIDTH / 2;
    let cy = SCREEN_HEIGHT / 2;
    for i in 0..5 {
        if cx + i < SCREEN_WIDTH {
            fb.pixels[cy * SCREEN_WIDTH + cx + i] = 4; // Red
        }
        if cx >= i {
            fb.pixels[cy * SCREEN_WIDTH + cx - i] = 4;
        }
        if cy + i < SCREEN_HEIGHT {
            fb.pixels[(cy + i) * SCREEN_WIDTH + cx] = 4;
        }
        if cy >= i {
            fb.pixels[(cy - i) * SCREEN_WIDTH + cx] = 4;
        }
    }
}
