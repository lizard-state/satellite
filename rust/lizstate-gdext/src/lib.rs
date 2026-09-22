//! Types exposed to Godot.
//!
//! Purely glue code. Does *not* attempt to map perfectly onto Godot concepts.

#![warn(clippy::pedantic)]
#![warn(clippy::allow_attributes_without_reason)]
#![warn(
    clippy::unwrap_used,
    reason = "its ok to panic, but i'd prefer if theres a message"
)]
#![allow(
    clippy::needless_pass_by_value,
    reason = "Passing a Gd<T> to a function exposed to Godot"
)]
#![allow(dead_code, reason = "growing pains")]

use godot::prelude::*;

pub(crate) mod creature;

pub(crate) mod dungeon;

pub(crate) mod action;

struct LizardStateExtension;

#[gdextension]
unsafe impl ExtensionLibrary for LizardStateExtension {
    fn on_stage_init(stage: InitStage) {
        if matches!(stage, InitStage::MainLoop) {
            godot_print!("Hello from Lizard State Extension!");
        }
    }
}
