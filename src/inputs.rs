// Written with help from Anthropic Claude, tested on real hardware by a human.
// Based on opendeck-akp153 by Andrey Viktorov (GPL-3.0). Modified 2026-12-29.

use mirajazz::{error::MirajazzError, types::DeviceInput};

use crate::mappings::KEY_COUNT;

/// Keys are reported as 1..=15, row by row from the top left
pub fn process_input(input: u8, state: u8) -> Result<DeviceInput, MirajazzError> {
    if input as usize > KEY_COUNT {
        return Err(MirajazzError::BadData);
    }

    let mut states = vec![false; KEY_COUNT];
    if input > 0 {
        states[input as usize - 1] = state != 0;
    }

    Ok(DeviceInput::ButtonStateChange(states))
}

/// Images are indexed row by row too, but starting with the bottom row
pub fn opendeck_to_device(key: u8) -> u8 {
    match key {
        0..=4 => key + 10,
        10..=14 => key - 10,
        _ => key,
    }
}
