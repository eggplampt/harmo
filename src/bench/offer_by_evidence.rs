//! Chooses the readings offered for a moment by each reading's own evidence in the music heard by the report
//! point, judging its chord and its key apart, rather than by how far its hypothesis's score falls below the best.
//!
//! A chord has evidence where its root, third and any seventh sound, its bass sounds lowest, and it fits the notes
//! nearly as well as any chord on a note sounding there (`evidence_notes`): a chord is identified by the notes that
//! sound, and without its root a chord "might be heard" as another (Kostka, Payne and Almén 2023, p. 121); its
//! inversion is "determined only by what member of the chord is in the bass" (p. 43). A key has evidence where the
//! notes heard recently lie in its scale as much as in any key's: the notes of a passage favour the keys whose
//! scales hold them (Temperley 2001, p. 188).

use super::evidence_notes::{KeyEvidence, MomentNotes};
use super::offer_pool::OfferPool;
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::pitch::Tpc;
use crate::rules::function_vocabulary::interpret;
use crate::theory::chord::Chord;
use crate::theory::label::Label;

/// The readings chosen by their evidence, each with the hypothesis that holds it.
pub struct EvidenceReadings {
    /// The readings of the hypotheses within the offer margin whose chord has evidence, in order of score, then
    /// each other key they hear, named with the chord of the first.
    pub near: Vec<(KeyHypothesisId, Label)>,
    /// The chords held further from the best score that the notes of the moment support, each once, in order of
    /// score, then those that the notes spell and no hypothesis hears.
    pub further: Vec<(KeyHypothesisId, Label)>,
}

/// Returns the readings of the moment that the music heard supports.
///
/// A hypothesis within `margin` of the best may take the evidence for its chord from all it has heard of that chord
/// since its segment began, as a seventh sounded earlier or a bass struck at its start; one further from the best
/// needs evidence at the moment itself, since the notes of a segment held only far from the best support too many
/// chords. Where a reading within the margin has no evidence for its chord, its key is still offered, with the
/// chord of the first reading chosen. A chord held further from the best is named in the first key chosen that
/// reads it, or failing that in its own key where the notes heard recently support that key.
pub fn readings_by_evidence(heard: &Heard, pool: &OfferPool, margin: f32) -> EvidenceReadings {
    let notes = MomentNotes::of(heard);
    let is_near = |h: KeyHypothesisId| pool.best - pool.score(heard, h) <= margin;
    let held = pool.hypotheses.iter().filter(|&&h| !pool.is_merged(h));
    let (near, further): (Vec<_>, Vec<_>) =
        held.filter_map(|&h| Some((h, heard.reading_at(h, heard.now())?))).partition(|&(h, _)| is_near(h));
    let mut chosen: Vec<(KeyHypothesisId, Label)> = Vec::new();
    for &(hypothesis, label) in &near {
        if !is_chosen(&chosen, &label) && notes.support_so_far(heard, hypothesis, &label) {
            chosen.push((hypothesis, label));
        }
    }
    add_keys_without_chords(&mut chosen, &near);
    let near_count = chosen.len();
    let keys: Vec<Label> = chosen.iter().map(|(_, label)| *label).collect();
    let key_evidence = KeyEvidence::of(heard);
    for &(hypothesis, label) in &further {
        if has_chord_and_bass(&chosen, &label) || !notes.support(&label) {
            continue;
        }
        let in_chosen_key = keys.iter().find_map(|key| named_in(*key, label.chord(), label.bass()));
        let named = in_chosen_key.or_else(|| key_evidence.supports(label.key).then_some(label));
        if let Some(named) = named.filter(|named| !is_chosen(&chosen, named)) {
            chosen.push((hypothesis, named));
        }
    }
    if let Some(&(first_holder, _)) = chosen.first() {
        for (chord, bass) in notes.spelled_chords(heard) {
            let is_heard = chosen.iter().any(|(_, l)| l.chord() == chord && l.bass() == bass);
            if let (false, Some(label)) = (is_heard, keys.iter().find_map(|key| named_in(*key, chord, bass)))
            {
                chosen.push((first_holder, label));
            }
        }
    }
    let further = chosen.split_off(near_count);
    EvidenceReadings { near: chosen, further }
}

/// Adds, for each key of the readings within the margin that no reading chosen is heard in, the chord of the first
/// reading chosen named in that key: the key keeps its own evidence where the chord its hypothesis hears has none.
fn add_keys_without_chords(chosen: &mut Vec<(KeyHypothesisId, Label)>, near: &[(KeyHypothesisId, Label)]) {
    let Some(&(_, first)) = chosen.first() else { return };
    for &(hypothesis, label) in near {
        let is_key_new =
            !chosen.iter().any(|(_, seen)| seen.key == label.key && seen.tonicized == label.tonicized);
        let named = named_in(label, first.chord(), first.bass()).filter(|named| !is_chosen(chosen, named));
        if let (true, Some(named)) = (is_key_new, named) {
            chosen.push((hypothesis, named));
        }
    }
}

fn is_chosen(chosen: &[(KeyHypothesisId, Label)], label: &Label) -> bool {
    chosen.iter().any(|(_, seen)| seen == label)
}

fn has_chord_and_bass(chosen: &[(KeyHypothesisId, Label)], label: &Label) -> bool {
    chosen.iter().any(|(_, seen)| seen.chord() == label.chord() && seen.inversion == label.inversion)
}

/// Names the chord in the key of a reading, as the vocabulary reads it there, diatonic before applied.
fn named_in(reading: Label, chord: Chord, bass: Tpc) -> Option<Label> {
    let function = interpret(reading.key, chord).into_iter().next()?;
    Some(Label::new(function.key, function.tonicized, chord, bass))
}
