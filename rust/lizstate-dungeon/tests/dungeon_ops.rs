use lizstate_dungeon::prelude::*;

#[test]
fn flow() {
    let mut dungeon = Dungeon::default();
    dungeon.push_creature(Creature::new_junk_value());
    dungeon.push_creature(Creature::new_junk_value());
    dungeon.push_creature(Creature::new_junk_value());
    dungeon.push_creature(Creature::new_junk_value());

    let step = dungeon.get_creature(0).unwrap().get_actions().step;
    let Some(Action::Step(step)) = step else {
        panic!()
    };

    let dungeon = dungeon.do_player_action(0, &step, Step::North);
    assert_eq!(dungeon.get_creature(0).unwrap().pos, Absolute(0, -1));

    let wait = dungeon.get_creature(0).unwrap().get_actions().wait;
    let Action::Confirm(wait) = wait else {
        panic!()
    };

    let dungeon = dungeon.do_player_action(0, &wait, ());
    assert_eq!(dungeon.get_creature(0).unwrap().pos, Absolute(0, -1))
}
