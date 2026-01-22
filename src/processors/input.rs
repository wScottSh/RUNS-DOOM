//! Input Processor
//!
//! Converts raw platform input events into the InputState Record.
//! This is the bridge between the runtime and the game logic.

use crate::records::{WorldRecord, InputState};

/// Process raw input and update the world's input state.
pub fn process_input(
    world: &mut WorldRecord,
    player_id: u8,
    raw_forward: i32,
    raw_side: i32,
    raw_turn: i16,
    raw_buttons: u32,
) {
    if (player_id as usize) < world.input.len() {
        let input = &mut world.input[player_id as usize];
        input.forward = raw_forward;
        input.side = raw_side;
        input.turn = raw_turn;
        input.buttons = raw_buttons;
    }
}

/// Clear all input state at the start of a tic.
pub fn clear_input(world: &mut WorldRecord) {
    for input in &mut world.input {
        *input = InputState::default();
    }
}
