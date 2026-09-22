use crate::dungeon::Dungeon;
use crate::spatial::Step;

pub(crate) mod universal;

/// `Dungeon` operation.
///
/// The `Dungeon` will call this and can perform tasks before and after.
/// Implementors can also call each other.
pub(crate) trait ActionTrait {
    type Arg;
    fn apply_action(&self, dungeon: Dungeon, index: usize, arg: Self::Arg) -> Dungeon;
}

/// Opaque parameter for `Dungeon::do_action()`
///
/// The user should not be aware of the dyn trait.
pub struct VisitedAction<Arg>(pub(crate) Box<dyn ActionTrait<Arg = Arg>>);

/// Public enum, to be visited.
///
/// TODO: Rename soon!!
#[non_exhaustive]
pub enum Action {
    Confirm(VisitedAction<()>),
    Step(VisitedAction<Step>),
}

impl Action {
    pub(crate) fn from_confirm<T>(value: T) -> Self
    where
        T: 'static + ActionTrait<Arg = ()>,
    {
        Self::Confirm(VisitedAction(Box::new(value)))
    }

    pub(crate) fn from_step<T>(value: T) -> Self
    where
        T: 'static + ActionTrait<Arg = Step>,
    {
        Self::Step(VisitedAction(Box::new(value)))
    }
}
