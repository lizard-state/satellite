use godot::prelude::*;
use lizstate_dungeon::prelude::*;

/// A `Creature` as a Godot `RefCounted`.
///
/// "Snapshot" because its copied when received from Rust.
///
/// Can fallibly used to construct a `Creature`.
#[derive(GodotClass)]
#[class(init)]
pub(crate) struct CreatureSnapshot {
    #[export]
    position: Vector2i,
}

impl From<&Creature> for CreatureSnapshot {
    fn from(value: &Creature) -> Self {
        Self {
            position: Vector2i::new(value.pos.0.into(), value.pos.1.into()),
        }
    }
}

impl TryFrom<&CreatureSnapshot> for Creature {
    type Error = ();

    fn try_from(value: &CreatureSnapshot) -> Result<Self, Self::Error> {
        #[allow(clippy::cast_possible_truncation, reason = "lazy")]
        Ok(Creature {
            pos: Absolute(value.position.x as i16, value.position.y as i16),
        })
    }
}

impl CreatureSnapshot {}
