//! # RUNS Doom
//!
//! A faithful port of Doom (1993) to the RUNS Standard architecture.
//!
//! This crate implements the classic Doom engine as a set of stateless Processors
//! operating on Records, following the RUNS protocol for data-flow game engines.
//!
//! ## Architecture
//!
//! - **Records**: Pure data containers (mobjs, sectors, players, world state)
//! - **Processors**: Stateless functions (movement, AI, rendering, collision)
//! - **Network**: Directed graph scheduling processors each tic
//! - **Runtime**: 35 Hz fixed-timestep scheduler with WASM/browser bindings

use wasm_bindgen::prelude::*;

pub mod fixed;
pub mod records;
pub mod processors;
pub mod wad;
pub mod network;
pub mod runtime;

/// Initialize the RUNS Doom engine.
/// Called once when the WASM module loads.
#[wasm_bindgen(start)]
pub fn init() {
    // Set up panic hook for better error messages in browser console
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
    
    web_sys::console::log_1(&"RUNS Doom initialized".into());
}

/// Main entry point - starts the game with the provided WAD data.
#[wasm_bindgen]
pub fn start_game(wad_data: &[u8]) -> Result<(), JsValue> {
    web_sys::console::log_1(&format!("Loading WAD ({} bytes)", wad_data.len()).into());
    
    // TODO: Parse WAD, create initial Records, start Network execution
    Ok(())
}
