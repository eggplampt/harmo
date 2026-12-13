//! Parents kept apart because they hold or leave out members of the recent chords that a hearing may do either
//! with, as the rule with the `KeyHook::OptionalMembers` hook says (see `Config::seventh_parent_margin`).

use crate::engine::chord::hooks::RivalKind;
use crate::engine::key::contexts::KeyHistory;
use crate::engine::key::hooks::{KeyRecentContext, OptionalMembers};
use crate::engine::moment::Moment;
use crate::engine::parents::Parent;
use crate::engine::parents::kin::Kin;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::Config;
use crate::engine::search::exits::{Exits, KeyExit, Predecessor};
use std::ops::Range;

/// Returns how each exit's hypothesis hears the optional members of the chords of the last `window` quarter notes,
/// or nothing where no rule says. The exit from the start of the piece has heard nothing: it is the only exit there,
/// and none is returned.
pub fn optional_members(
    exits: &Exits,
    moment: &Moment,
    (rules, window): (&RuleSet, f64),
) -> Vec<OptionalMembers> {
    let members = |exit: &KeyExit| {
        exit.segment.as_ref()?;
        let history = KeyHistory::new(moment.layers, moment.slices, exit.hypothesis);
        rules.key.optional_members(&KeyRecentContext { history, now: moment.index, window })
    };
    exits.keys.iter().map_while(members).collect()
}

impl Exits {
    /// Adds to the parents among the exits at `positions`, for each other way of holding the optional members of
    /// the recent chords, the best hypothesis that shares what the best parent hears and differs from it only by
    /// holding optional members that have sounded, while its lead-in falls within `Config::seventh_parent_margin`
    /// of the best parent's. Its new segment is held as `Config::seventh_parent_kind` gives.
    pub(super) fn add_optional_parents(
        &self,
        scored: &[Predecessor],
        positions: Range<usize>,
        found: &mut Vec<Parent>,
        config: &Config,
    ) {
        let margin = config.seventh_parent_margin;
        let level =
            crate::engine::parents::rival_level(config.seventh_parent_kind, found[0].level, &config.detail);
        let (Some(level), true) = (level, margin > 0.0) else { return };
        let members_of = |i: usize| self.optional_members.get(scored[i].exit);
        let Some(best) = members_of(found[0].position).copied() else { return };
        let omits = config.seventh_parent_omits > 0;
        let class_of =
            |i: usize| members_of(i).filter(|m| m.differs_only_in_sounded(&best, omits)).map(|m| m.held);
        let shares = |m: &&OptionalMembers| m.shared == best.shared;
        let held = found.iter().filter_map(|p| members_of(p.position)).filter(shares).map(|m| m.held);
        let best_level = found[0].level;
        let level_of = |i: usize| {
            let leaves_out = members_of(i).is_some_and(|m| best.held & !m.held != 0);
            match (leaves_out, config.seventh_parent_omits) {
                (true, 2) => {
                    crate::engine::parents::rival_level(RivalKind::Detail, best_level, &config.detail)
                }
                _ => Some(level),
            }
        };
        let kin = Kin { class_of: &class_of, held: held.collect(), margin, level_of: &level_of };
        self.add_kin(scored, positions, found, kin);
    }
}
