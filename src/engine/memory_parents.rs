//! Parents kept apart by what they remember (see `Config::memory_parent_margin`).

use super::exits::{Exits, KeyExit, Predecessor, best_of};
use super::moment::Moment;
use super::parents::Parent;
use super::proposals::Opening;
use super::search::Config;
use crate::memory::key_memory::KeyMemory;
use std::hash::{Hash, Hasher};
use std::ops::Range;

/// For one new reading, the signature of what its new segment would remember after each exit,
/// and how far below the best parent's lead-in a parent with another memory may fall.
pub struct MemoryParents<'a> {
    exits: &'a Exits,
    signatures: Vec<u64>,
    margin: f32,
}

impl<'a> MemoryParents<'a> {
    /// Returns the signatures for a new reading, or none when `Config::memory_parent_margin` is off.
    pub fn of(exits: &'a Exits, opening: &Opening, moment: &Moment, config: &Config) -> MemoryParents<'a> {
        let margin = config.memory_parent_margin;
        let (key, start) = (opening.reading.function.key, moment.index as u32);
        let signature = |memory: &KeyMemory| signature(&memory.entering(key, start));
        let signatures =
            if margin > 0.0 { exits.memories.iter().map(signature).collect() } else { Vec::new() };
        MemoryParents { exits, signatures, margin }
    }

    /// Adds to the parents among the exits at `positions` the best hypothesis of each memory signature
    /// that no parent found has, while its lead-in falls within the margin of the best parent's.
    /// Each is held at the best parent's level and costs nothing beyond its lead-in.
    pub fn add(&self, scored: &[Predecessor], positions: Range<usize>, found: &mut Vec<Parent>) {
        if self.signatures.is_empty() || found.is_empty() {
            return;
        }
        let exits = self.exits;
        let follows = |p: &Predecessor| exits.chords[exits.keys[p.exit].chord_exit].follows_bass;
        let signature_of = |i: usize| self.signatures[scored[i].exit];
        let mut signatures: Vec<u64> = found.iter().map(|p| signature_of(p.position)).collect();
        let (level, floor) = (found[0].level, scored[found[0].position].score.total() - self.margin);
        loop {
            let is_new = |i: &usize| !signatures.contains(&signature_of(*i));
            let Some(parent) = best_of(scored, &mut positions.clone().filter(is_new), &follows) else {
                break;
            };
            if scored[parent].score.total() < floor {
                break;
            }
            signatures.push(signature_of(parent));
            found.push(Parent { position: parent, cost: 0.0, level });
        }
    }
}

/// Returns what each exit's hypothesis remembers once its last segment closes on the moment's slice.
/// The exit from the start of the piece remembers nothing: it is the only exit there.
pub fn closed_memories(exits: &Exits, moment: &Moment) -> Vec<KeyMemory> {
    let closed = |exit: &KeyExit| {
        let segment = exit.segment.as_ref()?;
        Some(moment.layers.key_memory.get(exit.hypothesis).after(segment, moment.slices))
    };
    exits.keys.iter().map_while(closed).collect()
}

/// Returns a hash of the parts of a memory that some rule's score reads, or that later memories
/// formed from it carry into such parts. Left out are the key held, the same for every parent
/// of a reading; how long the area has lasted, which its first slice decides on one slice;
/// the home key, which no rule reads; and the slices where open items and cadences began,
/// which rules read only as present or absent.
fn signature(memory: &KeyMemory) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let (held, open) = (memory.held, memory.open);
    held.start.hash(&mut hasher);
    held.tonic_heard.hash(&mut hasher);
    held.cadence.map(|arrival| arrival.level).hash(&mut hasher);
    held.six_four.is_some().hash(&mut hasher);
    held.opens_piece.hash(&mut hasher);
    held.before.hash(&mut hasher);
    open.dominant.is_some().hash(&mut hasher);
    open.six_four.is_some().hash(&mut hasher);
    open.goal.map(|goal| (goal.key, goal.heard_in, goal.applied)).hash(&mut hasher);
    hasher.finish()
}
