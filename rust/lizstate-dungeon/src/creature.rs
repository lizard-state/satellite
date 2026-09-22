use crate::action::Action;
use crate::action::universal::StepAction;
use crate::action::universal::WaitAction;
use crate::spatial::Absolute;

#[derive(Debug, Clone)]
#[must_use]
pub struct Creature {
    pub pos: Absolute,
}

impl Creature {
    pub fn new_junk_value() -> Self {
        Self {
            pos: Absolute(0, 0),
        }
    }

    pub fn get_actions(&self) -> CreatureActions {
        // if the state overrides actions,
        if !std::ptr::eq(self, self) {
            // get that override from the state.
        }

        // otherwise the usual.
        CreatureActions {
            wait: Action::from_confirm(WaitAction),
            step: Some(Action::from_step(StepAction)),
            a: None,
            q: None,
            w: None,
            e: None,
            r: None,
            yea: Vec::new(),
        }
    }
}

/// Intended to be given to a user.
///
/// Do not use for storage.
#[must_use]
pub struct CreatureActions {
    /// Always present.
    pub wait: Action,
    pub step: Option<Action>,
    /// Auto attack.
    pub a: Option<Action>,
    /// Four abilities.
    pub q: Option<Action>,
    pub w: Option<Action>,
    pub e: Option<Action>,
    pub r: Option<Action>,
    /// Misc actions.
    pub yea: Vec<Action>,
}
