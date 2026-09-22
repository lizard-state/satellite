//! These objects have no point other than to be passed back.
use godot::prelude::*;
use lizstate_dungeon::prelude::*;

#[derive(GodotClass)]
#[class(no_init)]
pub(crate) struct ConfirmAction {
    pub(crate) visited: VisitedAction<()>,
}

#[derive(GodotClass)]
#[class(no_init)]
pub(crate) struct StepAction {
    pub(crate) visited: VisitedAction<Step>,
}
