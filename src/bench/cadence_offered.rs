//! Judges the cadences and phrase endings that the offered readings hear (see `offered_closure`) against a
//! piece's labels: how many labels some offered reading hears, how many of the cadences and endings offered
//! match no label, and how often a cadence that matches no label is listed ahead of one that does.

use super::cadence_labels::CadenceLabels;
use super::cadence_match::CADENCE_TOLERANCE;
use super::cadence_open::is_reinterpreted_half;
use super::offered_closure::OfferedHearing;
use crate::cadence::{Cadence, CadenceKind};
use crate::score::slicing::Slice;
use crate::theory::key::Key;
use serde::{Deserialize, Serialize};

const KINDS: usize = CadenceKind::ALL.len();

/// Labels and offered cadences, or phrase endings, of one kind, and how many of each the other accounts for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OfferedMatches {
    pub labels: u64,
    /// Labels that a cadence or ending offered within the tolerance matches.
    pub labels_offered: u64,
    /// Cadences or endings offered: each distinct cadence offered at a moment, or each moment at which an
    /// offered reading ends a phrase.
    pub offered: u64,
    /// Those offered that no label within the tolerance accounts for, nor an open question answered otherwise
    /// than a label within the tolerance (see `cadence_open`).
    pub unexplained: u64,
    /// Those offered that no label of their type within the tolerance accounts for but that answer an open
    /// question otherwise than one, so that they are defensible.
    #[serde(default)]
    pub defensible: u64,
}

/// How often the readings offered at a moment list a cadence that matches no label ahead of one that does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OfferedOrder {
    /// Moments at which some offered reading hears a cadence that matches a label.
    pub moments: u64,
    /// Those at which a reading listed ahead of it hears a cadence that matches no label.
    pub out_of_order: u64,
}

/// The cadences and phrase endings that the offered readings of a piece hear, against its labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OfferedClosure {
    /// For each type, its labels against the offered cadences of that type.
    pub by_type: [OfferedMatches; KINDS],
    /// All labels against all offered cadences, whatever their types, phrase endings included.
    pub any: OfferedMatches,
    /// Labeled phrase endings against the offered phrase endings, where the piece has them.
    pub phrases: Option<OfferedMatches>,
    pub order: OfferedOrder,
}

/// A cadence offered at a moment: when it arrives and its type.
#[derive(Clone, Copy)]
struct Offer {
    time: f64,
    kind: CadenceKind,
    key: Key,
}

/// Judges what the offered readings hear at each moment against the piece's cadence labels and labeled
/// phrase endings.
pub fn count_offered(
    hearings: &[Vec<OfferedHearing>],
    slices: &[Slice],
    labels: Option<&CadenceLabels>,
    phrase_ends: Option<&[f64]>,
) -> OfferedClosure {
    let labels = labels.map_or(&[][..], |l| &l.labels[..]);
    let near = |a: f64, b: f64| (a - b).abs() <= CADENCE_TOLERANCE + 1e-6;
    // A label without a type, a phrase ending, accounts for a cadence of any type.
    let matches = |offer: &Offer, kind: Option<CadenceKind>| {
        labels
            .iter()
            .any(|l| near(l.time, offer.time) && (kind.is_none() || l.kind.is_none_or(|k| Some(k) == kind)))
    };
    // A cadence that answers an open question otherwise than a label near it is defensible.
    let answers = |offer: &Offer| {
        let cadence = Cadence { slice: 0, kind: offer.kind, key: offer.key };
        labels.iter().any(|l| near(l.time, offer.time) && is_reinterpreted_half(&cadence, l))
    };
    let offers: Vec<Offer> = hearings
        .iter()
        .enumerate()
        .flat_map(|(at, heard)| distinct_cadences(heard).into_iter().map(move |c| (at, c)))
        .map(|(at, cadence)| Offer { time: slices[at].start, kind: cadence.kind, key: cadence.key })
        .collect();
    let mut closure = OfferedClosure::default();
    for kind in CadenceKind::ALL {
        let of_kind: Vec<&Offer> = offers.iter().filter(|o| o.kind == kind).collect();
        let typed = labels.iter().filter(|l| l.kind == Some(kind));
        closure.by_type[kind as usize] = OfferedMatches {
            labels: typed.clone().count() as u64,
            labels_offered: typed.filter(|l| of_kind.iter().any(|o| near(o.time, l.time))).count() as u64,
            offered: of_kind.len() as u64,
            unexplained: of_kind.iter().filter(|o| !matches(o, Some(kind)) && !answers(o)).count() as u64,
            defensible: of_kind.iter().filter(|o| !matches(o, Some(kind)) && answers(o)).count() as u64,
        };
    }
    closure.any = OfferedMatches {
        labels: labels.len() as u64,
        labels_offered: labels.iter().filter(|l| offers.iter().any(|o| near(o.time, l.time))).count() as u64,
        offered: offers.len() as u64,
        unexplained: offers.iter().filter(|o| !matches(o, None)).count() as u64,
        defensible: 0,
    };
    closure.phrases = phrase_ends.map(|ends| offered_endings(hearings, slices, ends));
    // Whether a cadence matches a label of its type, or else is unexplained; `None` for one that is defensible.
    let verdict = |cadence: &Cadence, at: usize| {
        let offer = Offer { time: slices[at].start, kind: cadence.kind, key: cadence.key };
        match matches(&offer, Some(cadence.kind)) {
            true => Some(true),
            false => (!answers(&offer)).then_some(false),
        }
    };
    for (at, heard) in hearings.iter().enumerate() {
        let verdicts: Vec<Option<bool>> =
            heard.iter().flat_map(OfferedHearing::cadences_now).map(|c| verdict(&c, at)).collect();
        let Some(first) = verdicts.iter().position(|&is| is == Some(true)) else { continue };
        closure.order.moments += 1;
        closure.order.out_of_order += u64::from(verdicts[..first].contains(&Some(false)));
    }
    closure
}

/// The distinct cadences that the readings offered at a moment hear arriving there, in the order offered.
pub fn distinct_cadences(heard: &[OfferedHearing]) -> Vec<Cadence> {
    let mut found: Vec<Cadence> = Vec::new();
    for cadence in heard.iter().flat_map(OfferedHearing::cadences_now) {
        if !found.contains(&cadence) {
            found.push(cadence);
        }
    }
    found
}

/// Judges the moments at which an offered reading ends a phrase against the labeled phrase endings.
fn offered_endings(hearings: &[Vec<OfferedHearing>], slices: &[Slice], ends: &[f64]) -> OfferedMatches {
    let near = |a: f64, b: f64| (a - b).abs() <= CADENCE_TOLERANCE + 1e-6;
    let times: Vec<f64> = (0..hearings.len())
        .filter(|&at| hearings[at].iter().any(|h| h.ends_phrase))
        .map(|at| slices[at].start)
        .collect();
    OfferedMatches {
        labels: ends.len() as u64,
        labels_offered: ends.iter().filter(|&&end| times.iter().any(|&t| near(t, end))).count() as u64,
        offered: times.len() as u64,
        unexplained: times.iter().filter(|&&t| !ends.iter().any(|&end| near(t, end))).count() as u64,
        defensible: 0,
    }
}

#[cfg(test)]
#[path = "cadence_offered_tests.rs"]
mod tests;
