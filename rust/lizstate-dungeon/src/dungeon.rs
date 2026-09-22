use std::collections::HashMap;
use std::rc::Rc;

use crate::action::VisitedAction;
use crate::creature::Creature;
use crate::spatial::Absolute;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub(crate) enum FloorTile {
    Floor,
    Puddle,
    Roots,
}

/// The state of a Dungeon between turns. (And in the middle of turns).
///
/// Every turn, usually one `Creature` mutates.
/// Very rarely, the map mutates.
#[must_use]
#[derive(Debug, Clone)]
pub struct Dungeon {
    tiles: Rc<HashMap<Absolute, FloorTile>>,
    creatures: [Option<Rc<Creature>>; 64],
}

impl Dungeon {
    /// Inserts a creature in the next empty slot.
    ///
    /// Creatures will never be removed!
    /// Overwrites are possible, but don't rely on that.
    ///
    /// # Panics
    /// Out of space for creatures.
    pub fn push_creature(&mut self, creature: Creature) -> usize {
        let (index, slot) = self
            .creatures
            .iter_mut()
            .enumerate()
            .find(|x| x.1.is_none())
            .expect("there arent more than 64 creatures in normal gameplay");

        *slot = Some(Rc::new(creature));

        index
    }

    /// # Panics
    /// User error.
    pub fn get_creature(&self, index: usize) -> Option<&Creature> {
        let optrc = self
            .creatures
            .get(index)
            .expect("user passed index in bounds");

        optrc.as_ref().map(Rc::as_ref)
    }

    pub(super) fn mut_creature(&mut self, index: usize) -> &mut Creature {
        Rc::make_mut(
            self.creatures[index]
                .as_mut()
                .expect("user passed index in use"),
        )
    }

    /// Specifically adds floors only.
    /// Never removes them.
    pub(super) fn set_floor(&mut self, pos: Absolute) -> &mut FloorTile {
        Rc::make_mut(&mut self.tiles)
            .entry(pos)
            .or_insert(FloorTile::Floor)
    }

    /// Safe to enumerate.
    pub(super) fn iter_creatures(&self) -> impl Iterator<Item = &Creature> {
        self.creatures.iter().filter_map(|x| x.as_deref())
    }

    pub(super) fn iter_floor_tiles(&self) -> impl Iterator<Item = (Absolute, FloorTile)> {
        self.tiles.iter().map(|(a, b)| (*a, *b))
    }

    fn do_action<Arg>(&self, index: usize, action: &VisitedAction<Arg>, arg: Arg) -> Dungeon {
        let out = action.0.apply_action(self.clone(), index, arg);
        // perform tasks between turns.
        out
    }

    pub fn do_player_action<Arg>(
        &self,
        index: usize,
        action: &VisitedAction<Arg>,
        arg: Arg,
    ) -> Dungeon {
        // check turn ordering ok
        self.do_action::<Arg>(index, action, arg)
    }
}

impl Default for Dungeon {
    fn default() -> Self {
        Self {
            tiles: Rc::new(HashMap::default()),
            creatures: [const { None }; 64],
        }
    }
}
