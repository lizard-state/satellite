use godot::prelude::*;
use lizstate_dungeon::prelude::*;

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
        let creature = creature.bind();
        self.model
            .push_creature(Creature::try_from(&*creature).expect("dont care"));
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

#[derive(GodotClass)]
#[class(init)]
struct CreatureSnapshot {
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
