//! Describes what each phrase rule found about a phrase ending and the phrase it closes, for traces.

use super::Finding;
use super::division::Phrasing;
use super::rules::{CADENCE, FERMATA, GAP, LENGTH, PARALLELISM, PIECE_END};
use super::score::{
    PIECE_END as PIECE_END_SCORE, cadence_score, fermata_score, gap_score, length_score, parallelism_score,
};

/// Returns the findings for the phrase that ends at candidate `to`, begun after `from`,
/// whose previous phrase ended at `before`.
pub fn findings(
    phrasing: &Phrasing,
    before: Option<Option<usize>>,
    from: Option<usize>,
    to: usize,
) -> Vec<Finding> {
    let mut found = ending_findings(phrasing, to);
    if phrasing.evidence.shape {
        found.extend(shape_findings(phrasing, before, from, to));
    }
    found
}

fn ending_findings(phrasing: &Phrasing, to: usize) -> Vec<Finding> {
    let (candidate, evidence, weights) = (&phrasing.candidates[to], phrasing.evidence, phrasing.weights);
    let mut found = Vec::new();
    if let Some(cadence) = candidate.cadence.filter(|_| evidence.cadences) {
        let score = cadence_score(candidate, evidence, weights);
        let text = format!("{} in {}", cadence.kind.abbreviation(), cadence.key.name());
        found.push(Finding { rule: CADENCE.id, found: text, score });
    }
    if evidence.fermatas && candidate.fermata_end.is_some() {
        let score = fermata_score(candidate, evidence, weights);
        let text = if score == 0.0 { "fermata over a chord inside a cadenza" } else { "fermata" };
        found.push(Finding { rule: FERMATA.id, found: text.into(), score });
    }
    if evidence.gaps {
        let text = match candidate.gap {
            Some(gap) => format!(
                "gap {:.2}: next onset {:.2} later with {:.2} of rest, against a mean of {:.2} quarter notes",
                gap.score(),
                gap.onset_interval,
                gap.rest,
                gap.mean_interval
            ),
            None => "no melody note begins here".into(),
        };
        found.push(Finding { rule: GAP.id, found: text, score: gap_score(candidate, evidence, weights) });
    }
    if to + 1 == phrasing.candidates.len() {
        found.push(Finding { rule: PIECE_END.id, found: "last note".into(), score: PIECE_END_SCORE });
    }
    found
}

fn shape_findings(
    phrasing: &Phrasing,
    before: Option<Option<usize>>,
    from: Option<usize>,
    to: usize,
) -> Vec<Finding> {
    let candidates = phrasing.candidates;
    let begins = from.map_or(0.0, |index| candidates[index].time);
    let length = candidates[to].time - begins;
    let mut found = vec![Finding {
        rule: LENGTH.id,
        found: format!("phrase of {length:.2} quarter notes"),
        score: length_score(length, phrasing.weights),
    }];
    let start = candidates.get(from.map_or(0, |index| index + 1));
    let previous = before.and_then(|before| candidates.get(before.map_or(0, |index| index + 1)));
    if let (Some(start), Some(previous)) = (start, previous) {
        found.push(Finding {
            rule: PARALLELISM.id,
            found: format!(
                "begins {:.2} quarter notes before a barline; the phrase before, {:.2}",
                start.before_barline, previous.before_barline
            ),
            score: parallelism_score(start, previous, phrasing.weights),
        });
    }
    found
}
