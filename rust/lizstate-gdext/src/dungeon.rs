use godot::prelude::*;
use lizstate_dungeon::prelude::*;

use crate::creature::CreatureSnapshot;
use crate::creature::creature_actions_to_dict;

#[derive(GodotClass)]
#[class(init)]
struct DungeonModel {
    model: Dungeon,
    #[export]
    log: VarArray,
}

#[godot_api]
impl DungeonModel {
    #[func]
    fn push_creature(&mut self, creature: Gd<CreatureSnapshot>) {
        let creature = &*creature.bind();
        self.model
            .push_creature(Creature::try_from(creature).expect("dont care"));
    }

    #[func]
    fn get_creature_actions(&self) -> Variant {
        let actions =
            creature_actions_to_dict(self.model.get_creature(0).expect("yep").get_actions());
        actions.to_godot().to_variant()
    }

    #[func]
    fn test_step_right(&mut self) {
        let step = self.model.get_creature(0).expect("bleh").get_actions().step;

        let Some(Action::Step(step)) = step else {
            panic!("oh no! anyways")
        };

        self.model = self.model.do_player_action(0, &step, Step::East);
        self.log.push("junk value");
    }

    #[func]
    fn snapshot_creature(&self, index: u32) -> Gd<CreatureSnapshot> {
        let creature = self
            .model
            .get_creature(index as usize)
            .expect("user passed an index in bounds");
        let snapshot = CreatureSnapshot::from(creature);
        Gd::from_object(snapshot)
    }
}
