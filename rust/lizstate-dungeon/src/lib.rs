//! Oh, you know.

#![warn(clippy::pedantic)]
#![warn(clippy::allow_attributes_without_reason)]
#![warn(clippy::unwrap_used)]
#![allow(dead_code, reason = "growing pains")]

pub mod prelude;

/// Vector ops.
pub(crate) mod spatial;

/// The player and other things.
pub(crate) mod creature;

/// Collections of `Creature`s.
pub(crate) mod dungeon;

/// Operations on `Dungeon`s
pub(crate) mod action;
