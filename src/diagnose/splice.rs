//! Asks whether the rules or the search lose a missed chord (see `missed_chord`):
//! puts the analyst's chord into the first-ranked reading's path over the chord's span,
//! scores the spliced path with every rule, and compares it with the first-ranked reading's path.
//!
//! The spliced path keeps the first-ranked reading's key. After the analyst's chord it resumes what the
//! first-ranked reading holds at the analyst's next change of root, opened as a new segment there.

use crate::engine::bass::Bass;
use crate::engine::model::{ChordSegment, Function};
use crate::engine::path_score::{PathSegment, path_layers, rule_scores};
use crate::engine::ruleset::RuleSet;
use crate::engine::segment_extension::extend_segment;
use crate::score::slicing::Slice;
use crate::theory::chord::Chord;
use std::collections::BTreeMap;

/// The first-ranked reading's path and the analyst's chord to splice into it over the slices `span`.
pub struct SpliceSite<'a> {
    pub slices: &'a [Slice],
    pub top: &'a [PathSegment],
    /// Index of the slice where the analyst's chord begins, and one past its last.
    pub span: (usize, usize),
    pub chord: Chord,
    /// What the first-ranked reading's segment covering the span's first slice had heard by the slice before,
    /// where that segment begins earlier.
    pub truncated: Option<ChordSegment>,
}

/// The spliced path scored against the first-ranked reading's.
#[derive(Clone, Debug, PartialEq)]
pub struct Splice {
    /// The spliced path's score less the first-ranked reading's.
    pub delta: f32,
    /// Each rule's weighted score along the first-ranked reading's path less that along the spliced path:
    /// positive where the rule favours the reading ranked first at the end.
    pub shares: BTreeMap<&'static str, f32>,
    /// Whether the reading ranked first at the end opens a segment inside the span.
    pub top_changes_inside: bool,
}

/// Splices the analyst's chord in each function that the rules allow it in the first-ranked reading's key,
/// and returns the best-scoring splice, or `None` if the rules allow it in no function there.
pub fn best_splice(site: &SpliceSite, rules: &RuleSet) -> Option<Splice> {
    let first = covering(site.top, site.span.0);
    let key = site.top[first].function.key;
    let functions = rules.key.interpreters.iter().flat_map(|interpret| interpret(key, site.chord));
    let splices = functions.map(|function| splice(site, function, rules));
    splices.max_by(|a, b| a.delta.total_cmp(&b.delta))
}

/// Scores the spliced path with the analyst's chord in one function against the first-ranked reading's path.
fn splice(site: &SpliceSite, function: Function, rules: &RuleSet) -> Splice {
    let spliced = spliced_path(site, function, rules);
    let top_layers = path_layers(site.top);
    let spliced_layers = path_layers(&spliced.path);
    let top = rule_scores((&top_layers, site.slices), rules, site.top, (spliced.from, spliced.top_until));
    let other =
        rule_scores((&spliced_layers, site.slices), rules, &spliced.path, (spliced.from, spliced.until));
    let mut shares = top.clone();
    other.iter().for_each(|(rule, score)| *shares.entry(rule).or_insert(0.0) -= score);
    let delta = -shares.values().sum::<f32>();
    let top_changes_inside = covering(site.top, site.span.1 - 1) != covering(site.top, site.span.0);
    Splice { delta, shares, top_changes_inside }
}

/// A spliced path, with the segments it changes:
/// from index `from` up to `until`, in place of the first-ranked reading's from `from` up to `top_until`.
#[derive(Debug)]
pub struct SplicedPath {
    pub path: Vec<PathSegment>,
    pub from: usize,
    pub until: usize,
    pub top_until: usize,
}

/// Builds the first-ranked reading's path with the analyst's chord in `function` over the span.
pub fn spliced_path(site: &SpliceSite, function: Function, rules: &RuleSet) -> SplicedPath {
    let (top, (first, end)) = (site.top, site.span);
    let from = covering(top, first);
    let mut path = top[..from].to_vec();
    if let Some(heard) = site.truncated.filter(|_| top[from].slices.0 < first) {
        path.push(PathSegment { slices: (top[from].slices.0, first), heard, ..top[from] });
    }
    path.push(segment_over(site.chord, function, (site.slices, (first, end)), rules));
    let top_until = match (end < site.slices.len()).then(|| covering(top, end)) {
        None => top.len(),
        Some(resumed) if top[resumed].slices.0 == end => resumed,
        Some(resumed) => {
            let span = (end, top[resumed].slices.1);
            let heard = top[resumed].heard.chord;
            path.push(segment_over(heard, top[resumed].function, (site.slices, span), rules));
            resumed + 1
        }
    };
    let until = path.len();
    path.extend_from_slice(&top[top_until..]);
    SplicedPath { path, from, until, top_until }
}

/// Returns a segment holding `chord` in `function` over the slices `span`, as the chord layer hears it,
/// following the bass that the bass rules decide.
fn segment_over(
    chord: Chord,
    function: Function,
    (slices, span): (&[Slice], (usize, usize)),
    rules: &RuleSet,
) -> PathSegment {
    let empty = ChordSegment {
        chord,
        start: span.0 as u32,
        duration: 0.0,
        members_heard: 0,
        bass: Bass::default(),
        held_bass: None,
    };
    let heard =
        slices[span.0..span.1].iter().fold(empty, |segment, slice| extend_segment(segment, slice, rules));
    PathSegment { slices: span, heard, function }
}

/// Returns the index of the path's segment that covers slice `at`.
pub fn covering(path: &[PathSegment], at: usize) -> usize {
    path.partition_point(|s| s.slices.1 <= at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::Category;
    use crate::engine::path_score::path_of;
    use crate::engine::search::{Config, analyze};
    use crate::engine::test_layers::i_v_i;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::Quality;

    /// Splices a chord on F over the given slices of I–V–I's first-ranked reading and returns the spliced path's spans.
    fn spliced_spans(span: (usize, usize)) -> Vec<(usize, usize)> {
        let (slices, rules) =
            (i_v_i(), RuleSet::new(crate::rules::default_rules(), &Default::default()).unwrap());
        let analysis = analyze(&slices, &rules, &Config::default());
        let top = path_of(&analysis, &slices, analysis.settled[0].0);
        let chord = Chord::new(tpc_from_name("F").unwrap(), Quality::Major);
        let site = SpliceSite { slices: &slices, top: &top, span, chord, truncated: None };
        let function = Function { category: Category::Diatonic, ..top[0].function };
        spliced_path(&site, function, &rules).path.iter().map(|s| s.slices).collect()
    }

    #[test]
    fn a_chord_spliced_over_a_whole_segment_takes_its_place() {
        assert_eq!(spliced_spans((1, 2)), [(0, 1), (1, 2), (2, 3)]);
    }

    #[test]
    fn the_segment_after_a_spliced_chord_reopens_where_the_chord_ends() {
        assert_eq!(spliced_spans((0, 1))[1], (1, 2));
    }
}
