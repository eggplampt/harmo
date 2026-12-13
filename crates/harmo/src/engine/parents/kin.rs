//! Parents kept apart because they hear the recent music in another way than the parents already found: the
//! common form of the hearing parents (`hearing`) and the seventh parents (`seventh`).

use crate::engine::parents::{Level, Parent};
use crate::engine::search::exits::{Exits, Predecessor, best_of};
use std::ops::Range;

/// One way of telling hearings of the recent music apart.
pub struct Kin<'a> {
    /// The class of the exit at each position, or none where the exit may not be a parent of this kind.
    pub class_of: &'a dyn Fn(usize) -> Option<u32>,
    /// The classes that the parents already found hear.
    pub held: Vec<u32>,
    /// How far below the best parent's lead-in a parent of another class may fall.
    pub margin: f32,
    /// The level at which a new segment opened after the exit at each position is held, or none to pass it over.
    pub level_of: &'a dyn Fn(usize) -> Option<Level>,
}

impl Exits {
    /// Adds to the parents found among the exits at `positions`, best first, the best exit of each class that no
    /// parent holds yet, until the next falls further than the margin below the best parent's lead-in. Each costs
    /// nothing beyond its lead-in.
    pub(super) fn add_kin(
        &self,
        scored: &[Predecessor],
        positions: Range<usize>,
        found: &mut Vec<Parent>,
        kin: Kin,
    ) {
        let follows = |p: &Predecessor| self.chords[self.keys[p.exit].chord_exit].follows_bass;
        let floor = scored[found[0].position].score.total() - kin.margin;
        let mut held = kin.held;
        loop {
            let is_new = |i: &usize| (kin.class_of)(*i).is_some_and(|class| !held.contains(&class));
            let Some(parent) = best_of(scored, &mut positions.clone().filter(is_new), &follows) else {
                break;
            };
            if scored[parent].score.total() < floor {
                break;
            }
            held.extend((kin.class_of)(parent));
            let Some(level) = (kin.level_of)(parent) else { continue };
            if !found.iter().any(|p| p.position == parent) {
                found.push(Parent { position: parent, cost: 0.0, level });
            }
        }
    }
}
