use godot::prelude::*;
use lizstate_dungeon::prelude::*;

use crate::action::ConfirmAction;
use crate::action::StepAction;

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

/// One way conversion to Godot.
/// Eagerly converts dictionary values.
pub(crate) fn creature_actions_to_dict(actions: CreatureActions) -> Dictionary<GString, Variant> {
    let mut out = Dictionary::new();

    out.set("wait", &action_to_variant(actions.wait));
    out.set("step", &option_to_variant(actions.step));

    out
}

fn action_to_variant(action: Action) -> Variant {
    match action {
        Action::Confirm(visited) => Gd::from_object(ConfirmAction { visited }).to_variant(),
        Action::Step(visited) => Gd::from_object(StepAction { visited }).to_variant(),
        _ => panic!("Unhandled Action type"),
    }
}

fn option_to_variant(opt: Option<Action>) -> Variant {
    opt.map_or(Variant::nil(), action_to_variant)
}
