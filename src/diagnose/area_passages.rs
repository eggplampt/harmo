//! Passages where the main analyst departs from the surrounding key to another key and leaves it again:
//! short key areas (modulations) and runs of chords applied to one key (tonicizations).

use super::key_areas::KeyArea;
use crate::bench::frames::{FRAME, label_runs};
use crate::theory::chord::Quality;
use crate::theory::key::Key;
use crate::theory::label::Label;
use serde::Serialize;

/// The longest key area, in quarter notes, that counts as a short modulation.
pub const SHORT_AREA: f64 = 32.0;
/// The shortest run of applied chords, in quarter notes, that counts as a tonicization.
pub const SHORTEST_TONICIZATION: f64 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub enum PassageKind {
    Modulation,
    Tonicization,
}

/// Where the analyst's local key goes when the passage ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub enum Leaving {
    Back,
    Third,
    End,
}

/// A departure from key `from` to key `to` over frames `start..end`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Departure {
    pub kind: PassageKind,
    pub start: usize,
    pub end: usize,
    pub from: Key,
    pub to: Key,
    pub leaving: Leaving,
}

/// Finds the short key areas that follow another area.
pub fn modulations(areas: &[KeyArea]) -> Vec<Departure> {
    let is_short = |a: &KeyArea| (a.end - a.start) as f64 * FRAME <= SHORT_AREA;
    let leaving = |i: usize, from: Key| match areas.get(i + 1) {
        Some(next) if next.key == from => Leaving::Back,
        Some(_) => Leaving::Third,
        None => Leaving::End,
    };
    (1..areas.len())
        .filter(|&i| is_short(&areas[i]))
        .map(|i| Departure {
            kind: PassageKind::Modulation,
            start: areas[i].start,
            end: areas[i].end,
            from: areas[i - 1].key,
            to: areas[i].key,
            leaving: leaving(i, areas[i - 1].key),
        })
        .collect()
}

/// Finds the runs of chords applied to one key within a key area, with the chords on that key's tonic
/// and the chords diatonic to it that lie between them, and the tonic chord that resolves the last.
/// A run that leads into an area in the applied key is the start of a modulation, so it is left out.
pub fn tonicizations(frames: &[Option<Label>], areas: &[KeyArea]) -> Vec<Departure> {
    let chords: Vec<(usize, usize, Label)> =
        label_runs(frames).into_iter().filter_map(|(s, e)| Some((s, e, frames[s]?))).collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chords.len() {
        let Some(target) = applied_key(&chords[i].2) else {
            i += 1;
            continue;
        };
        let last = run_end(&chords, i, target);
        let departure = departure(&chords[i..=last], areas, target);
        found.extend(departure);
        i = last + 1;
    }
    found
}

fn applied_key(label: &Label) -> Option<Key> {
    label.tonicized.filter(|t| t.tonic != label.key.tonic)
}

/// Returns the index of the run's last chord.
fn run_end(chords: &[(usize, usize, Label)], first: usize, target: Key) -> usize {
    let local = chords[first].2.key;
    let mut last_applied = first;
    let mut j = first + 1;
    while j < chords.len() && j <= last_applied + 2 {
        let label = chords[j].2;
        if label.key != local {
            break;
        }
        if applied_key(&label) == Some(target) {
            last_applied = j;
        } else if !is_diatonic(&label, target) || is_tonic(&label, local) {
            break;
        }
        j += 1;
    }
    let resolves = chords.get(last_applied + 1).is_some_and(|c| c.2.key == local && is_tonic(&c.2, target));
    last_applied + resolves as usize
}

fn departure(run: &[(usize, usize, Label)], areas: &[KeyArea], target: Key) -> Option<Departure> {
    let (start, end, from) = (run[0].0, run.last()?.1, run[0].2.key);
    if ((end - start) as f64 * FRAME) < SHORTEST_TONICIZATION {
        return None;
    }
    let area = areas.iter().position(|a| (a.start..a.end).contains(&start))?;
    let next = (end >= areas[area].end).then(|| areas.get(area + 1).map(|a| a.key));
    let leaving = match next {
        None => Leaving::Back,
        Some(Some(key)) if key == target => return None,
        Some(Some(_)) => Leaving::Third,
        Some(None) => Leaving::End,
    };
    Some(Departure { kind: PassageKind::Tonicization, start, end, from, to: target, leaving })
}

/// Reports whether the label is the tonic triad of `key`, in either mode, in any inversion.
pub fn is_tonic(label: &Label, key: Key) -> bool {
    label.root == key.tonic && matches!(label.quality, Quality::Major | Quality::Minor)
}

/// Reports whether every member of the label's chord belongs to `key`'s scale.
pub fn is_diatonic(label: &Label, key: Key) -> bool {
    label.chord().members().all(|m| key.is_scale_tone(m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnose::key_areas::key_areas;
    use crate::theory::chord::Chord;

    fn key(name: &str) -> Key {
        Key::parse(name, "major").expect("a key")
    }

    fn label(local: &str, applied: Option<&str>, root: &str, quality: Quality) -> Option<Label> {
        let root = key(root).tonic;
        Some(Label::new(key(local), applied.map(key), Chord::new(root, quality), root))
    }

    /// C: I, V7/V, V, I over two quarters (16 frames) each.
    fn applied_to_g() -> Vec<Option<Label>> {
        let chords = [
            label("C", None, "C", Quality::Major),
            label("C", Some("G"), "D", Quality::DominantSeventh),
            label("C", None, "G", Quality::Major),
            label("C", None, "C", Quality::Major),
        ];
        chords.iter().flat_map(|c| std::iter::repeat_n(*c, 16)).collect()
    }

    #[test]
    fn a_short_area_between_two_is_a_modulation_that_returns() {
        let frames: Vec<_> = applied_to_g().iter().map(|l| l.map(|l| Label { key: key("G"), ..l })).collect();
        let mut all = applied_to_g();
        all.extend(frames);
        all.extend(applied_to_g());
        assert_eq!(modulations(&key_areas(&all))[0].leaving, Leaving::Back);
    }

    #[test]
    fn an_applied_dominant_runs_on_to_its_resolution() {
        let frames = applied_to_g();
        let found = tonicizations(&frames, &key_areas(&frames));
        assert_eq!((found[0].start, found[0].end), (16, 48));
    }
}
