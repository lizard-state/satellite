use crate::action::ActionTrait;
use crate::dungeon::Dungeon;
use crate::spatial::Step;

pub(crate) struct WaitAction;

impl ActionTrait for WaitAction {
    type Arg = ();

    fn apply_action(&self, dungeon: Dungeon, _index: usize, _arg: Self::Arg) -> Dungeon {
        dungeon
    }
}

pub(crate) struct StepAction;

impl ActionTrait for StepAction {
    type Arg = Step;
    fn apply_action(&self, mut dungeon: Dungeon, index: usize, step: Step) -> Dungeon {
        dungeon.mut_creature(index).pos += *step;
        dungeon
    }
}
