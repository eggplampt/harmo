//! The places where the reading ranked first at the end and the analyst disagree about a change of chord,
//! for the round 14 succession probe.

use super::probe_succession_score::has_same_root;
use crate::theory::label::Label;

/// Two changes of root this many frames apart or closer count as one: a sixteenth note.
pub const NEAR: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SiteKind {
    /// The analyst changes root and the reading ranked first at the end holds its chord.
    Missed,
    /// The reading ranked first at the end changes root and the analyst holds its chord.
    False,
    /// Both change root at the same place, to different roots.
    Different,
}

#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub kind: SiteKind,
    /// The frame of the change, the analyst's where the analyst changes.
    pub onset: usize,
    /// The next change of root in the reading that has the extra chord, or of either for `Different`.
    pub end: usize,
    pub key_right: bool,
}

/// Returns the frames where the root changes, ignoring unlabeled frames.
pub fn root_changes(labels: &[Option<Label>]) -> Vec<usize> {
    let mut last: Option<&Label> = None;
    let mut changes = Vec::new();
    for (frame, label) in labels.iter().enumerate() {
        let Some(label) = label else { continue };
        if last.is_some_and(|l| !has_same_root(l, label)) {
            changes.push(frame);
        }
        last = Some(label);
    }
    changes
}

/// Finds every site where the analyst and the reading ranked first at the end differ about a change of root,
/// leaving out shifts in time, where the reading without the change already holds the new root.
pub fn find_sites(expert: &[Option<Label>], top: &[Option<Label>]) -> Vec<Site> {
    let (ours, theirs) = (root_changes(expert), root_changes(top));
    let mut sites = Vec::new();
    for &s in &ours {
        match nearest(&theirs, s) {
            None => sites.extend(site(SiteKind::Missed, s, next_after(&ours, s), (expert, top))),
            Some(t) => {
                let end = next_after(&ours, s).min(next_after(&theirs, t));
                sites.extend(site(SiteKind::Different, s.max(t), end, (expert, top)));
            }
        }
    }
    for &t in theirs.iter().filter(|&&t| nearest(&ours, t).is_none()) {
        sites.extend(site(SiteKind::False, t, next_after(&theirs, t), (expert, top)));
    }
    sites
}

/// Finds the analyst's changes of root that the reading ranked first at the end also makes within a sixteenth,
/// to the same root in the same key, as (analyst's change, next change of the analyst's root).
pub fn shared_changes(expert: &[Option<Label>], top: &[Option<Label>]) -> Vec<(usize, usize)> {
    let (ours, theirs) = (root_changes(expert), root_changes(top));
    let agrees = |f: usize| match (expert.get(f).copied().flatten(), top.get(f).copied().flatten()) {
        (Some(a), Some(b)) => a.key == b.key && has_same_root(&a, &b),
        _ => false,
    };
    let shared = ours.iter().filter(|&&s| nearest(&theirs, s).is_some_and(|t| agrees(s.max(t))));
    shared.map(|&s| (s, next_after(&ours, s))).collect()
}

/// Reports whether `labels` changes root within a sixteenth of `frame`.
pub fn changes_near(changes: &[usize], frame: usize) -> bool {
    nearest(changes, frame).is_some()
}

fn site(
    kind: SiteKind,
    onset: usize,
    end: usize,
    (expert, top): (&[Option<Label>], &[Option<Label>]),
) -> Option<Site> {
    let (truth, engine) = (expert.get(onset)?.as_ref()?, top.get(onset)?.as_ref()?);
    (!has_same_root(truth, engine)).then_some(Site { kind, onset, end, key_right: truth.key == engine.key })
}

fn nearest(changes: &[usize], frame: usize) -> Option<usize> {
    changes.iter().copied().filter(|&c| c.abs_diff(frame) <= NEAR).min_by_key(|&c| c.abs_diff(frame))
}

fn next_after(changes: &[usize], frame: usize) -> usize {
    changes.iter().copied().find(|&c| c > frame).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    fn chord(root: &str) -> Option<Label> {
        let tpc = tpc_from_name(root).unwrap();
        Some(Label::new(Key::parse("C", "major").unwrap(), None, Chord::new(tpc, Quality::Major), tpc))
    }

    fn kinds(expert: &[&str], top: &[&str]) -> Vec<SiteKind> {
        let frames = |roots: &[&str]| roots.iter().flat_map(|r| [chord(r); 4]).collect::<Vec<_>>();
        find_sites(&frames(expert), &frames(top)).iter().map(|s| s.kind).collect()
    }

    #[test]
    fn a_chord_the_engine_holds_through_is_missed() {
        assert_eq!(kinds(&["C", "F", "C"], &["C", "C", "C"]), vec![SiteKind::Missed]);
    }

    #[test]
    fn a_chord_the_analyst_does_not_hear_is_false() {
        assert_eq!(kinds(&["C", "C", "C"], &["C", "G", "C"]), vec![SiteKind::False]);
    }

    #[test]
    fn a_change_to_another_root_at_the_same_place_is_different() {
        assert_eq!(kinds(&["C", "F", "C"], &["C", "D", "C"]), vec![SiteKind::Different]);
    }
}
