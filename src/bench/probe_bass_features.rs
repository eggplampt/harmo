//! Facts of the score behind one inversion error, for the round 17 bass probe: what sounds
//! lowest where the analyst's label begins, where the engine's bass comes from, and the texture.

use super::probe_bass_texture::Parts;
use crate::engine::model::ChordSegment;
use crate::pitch::pitch_class;
use crate::score::slicing::Slice;
use crate::theory::label::Label;

/// Half a quarter note: how far the engine's segment may start from the label and count as with it.
const NEAR: f64 = 0.5;

/// An inversion error: the analyst's label over its slices, and the engine's segment over its own.
pub struct ErrorSite<'a> {
    pub slices: &'a [Slice],
    pub expert: (Label, (usize, usize)),
    pub engine: (Label, (usize, usize), ChordSegment),
}

/// Returns each feature of the site as (dimension, class).
pub fn features(site: &ErrorSite, parts: &Parts) -> Vec<(&'static str, String)> {
    vec![
        ("onset lowest", onset_lowest(site)),
        ("engine segment starts", segment_start(site)),
        ("engine bass lowest", engine_bass_heard(site)),
        ("engine bass register", register(site)),
        ("bass in span", bass_in_span(site)),
        ("texture", texture(site, parts)),
        ("parts sounding at onset", parts_at_onset(site, parts)),
        ("bass rule", bass_rule(&site.engine.2)),
        ("undercut", undercut(site)),
        ("lowest note's part", lowest_part_change(site, parts)),
        ("lowest part at onset", lowest_part_note(site, parts)),
    ]
}

fn pc(tpc: crate::pitch::Tpc) -> u8 {
    pitch_class(tpc)
}

/// Names a note's pitch class against the two labels: the analyst's bass, the engine's,
/// another chord tone or a non-chord tone.
fn role(site: &ErrorSite, tpc: crate::pitch::Tpc) -> &'static str {
    let (expert, engine) = (site.expert.0, site.engine.0);
    if pc(tpc) == pc(expert.bass()) {
        "expert bass"
    } else if pc(tpc) == pc(engine.bass()) {
        "engine bass"
    } else if expert.chord().member_index_enharmonic(tpc).is_some() {
        "other chord tone"
    } else {
        "non-chord tone"
    }
}

fn span_slices<'a>(site: &ErrorSite<'a>) -> &'a [Slice] {
    let (first, end) = site.expert.1;
    &site.slices[first..end]
}

fn onset_lowest(site: &ErrorSite) -> String {
    match span_slices(site).first().and_then(|s| s.bass()) {
        None => "rest".into(),
        Some(note) => {
            format!("{}, {}", role(site, note.tpc), if note.attacked { "attacked" } else { "held" })
        }
    }
}

fn segment_start(site: &ErrorSite) -> String {
    let gap = site.slices[site.expert.1.0].start - site.slices[site.engine.1.0].start;
    let side = if gap > NEAR {
        "before the label"
    } else if gap < -NEAR {
        "after the label"
    } else {
        "with the label"
    };
    side.into()
}

/// Where the engine's bass pitch class is first the lowest note: inside the analyst's span,
/// only earlier or later in the engine's segment, or nowhere.
fn engine_bass_heard(site: &ErrorSite) -> String {
    let bass = pc(site.engine.0.bass());
    let is_lowest = |s: &Slice| s.bass().is_some_and(|n| pc(n.tpc) == bass);
    let ((first, end), (seg_first, seg_end)) = (site.expert.1, site.engine.1);
    let place = if site.slices[first..end].iter().any(is_lowest) {
        "inside the span"
    } else if site.slices[seg_first..first.max(seg_first)].iter().any(is_lowest) {
        "only before the span"
    } else if site.slices[end.min(seg_end)..seg_end].iter().any(is_lowest) {
        "only after the span"
    } else {
        "never the lowest note"
    };
    place.into()
}

/// The engine's bass note against the lowest sounding note of the analyst's bass pitch class in the span.
fn register(site: &ErrorSite) -> String {
    let bass = pc(site.expert.0.bass());
    let notes = span_slices(site).iter().flat_map(|s| &s.notes);
    let expert_low = notes.filter(|n| pc(n.tpc) == bass).map(|n| n.midi).min();
    let (Some(expert_low), Some((engine, _))) = (expert_low, site.engine.2.bass.note) else {
        return "expert bass absent from span".into();
    };
    let class = match expert_low - engine {
        12.. => "engine an octave or more lower",
        1..=11 => "engine lower, within an octave",
        _ => "engine higher",
    };
    class.into()
}

/// How the analyst's bass behaves among the lowest notes of the span.
fn bass_in_span(site: &ErrorSite) -> String {
    let span = span_slices(site);
    let bass = pc(site.expert.0.bass());
    let is_expert = |s: &Slice| s.bass().is_some_and(|n| pc(n.tpc) == bass);
    let Some(first_expert) = span.iter().position(is_expert) else {
        let sounds = span.iter().flat_map(|s| &s.notes).any(|n| pc(n.tpc) == bass);
        return if sounds { "expert bass never lowest, sounds above" } else { "expert bass absent" }.into();
    };
    if first_expert > 0 {
        return match span[0].bass() {
            None => "rests at onset, expert bass enters later".into(),
            Some(n) => format!("{} at onset, expert bass later", role(site, n.tpc)),
        };
    }
    let floor = span[0].bass().map_or(i32::MAX, |n| n.midi);
    let chord = site.expert.0.chord();
    let undercuts = |s: &Slice| {
        s.bass().is_some_and(|n| {
            n.midi < floor && pc(n.tpc) != bass && chord.member_index_enharmonic(n.tpc).is_some()
        })
    };
    if span.iter().any(undercuts) {
        "struck, then undercut by a chord tone"
    } else {
        "lowest at onset, not undercut"
    }
    .into()
}

/// Where a chord tone is struck lowest at the onset and a lower chord tone of another pitch class
/// follows in the span, names the two chord members, the metric level of the lower one,
/// and whether the analyst's bass is the struck one.
pub fn undercut(site: &ErrorSite) -> String {
    const MEMBERS: [&str; 4] = ["root", "third", "fifth", "seventh"];
    let (span, chord) = (span_slices(site), site.expert.0.chord());
    let member = |tpc| chord.member_index_enharmonic(tpc).map(|m| MEMBERS[m.min(3)]);
    let Some(struck) = span[0].bass().filter(|n| member(n.tpc).is_some()) else {
        return "none".into();
    };
    let lower = |s: &&Slice| {
        s.bass()
            .is_some_and(|n| n.midi < struck.midi && pc(n.tpc) != pc(struck.tpc) && member(n.tpc).is_some())
    };
    let Some(slice) = span.iter().find(lower) else { return "none".into() };
    let level = match slice.metric_level {
        4 => "downbeat",
        2 | 3 => "beat",
        _ => "off the beat",
    };
    let side =
        if pc(struck.tpc) == pc(site.expert.0.bass()) { "analyst struck" } else { "analyst not struck" };
    let lower = slice.bass().unwrap();
    let lowest_for = |p: u8| {
        span.iter().filter(|s| s.bass().is_some_and(|n| pc(n.tpc) == p)).map(|s| s.duration).sum::<f64>()
    };
    let longer = if lowest_for(pc(struck.tpc)) >= lowest_for(pc(lower.tpc)) {
        "struck longer"
    } else {
        "lower longer"
    };
    let onset = if span[0].metric_level >= 2 { "struck on a beat" } else { "struck off the beat" };
    let (struck_member, lower_member) = (member(struck.tpc).unwrap(), member(lower.tpc).unwrap());
    let reach = if struck.midi - lower.midi >= 12 { "an octave or more below" } else { "within an octave" };
    format!("{struck_member} by {lower_member}, {level}, {side}, {longer}, {onset}, {reach}")
}

fn texture(site: &ErrorSite, parts: &Parts) -> String {
    let span = span_slices(site);
    let onset = &span[0];
    if parts.is_lowest_resting(onset.start) {
        return "lowest part rests".into();
    }
    if is_broken_bass(span) {
        return "broken-chord bass".into();
    }
    if onset.notes.len() <= 1 || onset.is_single_line() { "single line".into() } else { "chordal".into() }
}

/// Whether the lowest notes move among at least two pitch classes with two or more attacks per quarter,
/// as in Alberti and other broken-chord accompaniments in eighths or faster.
fn is_broken_bass(span: &[Slice]) -> bool {
    let length: f64 = span.iter().map(|s| s.duration).sum();
    let attacks = span.iter().filter(|s| s.bass().is_some_and(|n| n.attacked)).count();
    let mut classes: Vec<u8> = span.iter().filter_map(|s| s.bass()).map(|n| pc(n.tpc)).collect();
    classes.sort_unstable();
    classes.dedup();
    length >= NEAR && attacks as f64 / length >= 2.0 && classes.len() >= 2
}

/// Whether the lowest note at the onset comes from the part that sounded lowest just before.
fn lowest_part_change(site: &ErrorSite, parts: &Parts) -> String {
    let first = site.expert.1.0;
    let Some(previous) = first.checked_sub(1).map(|i| &site.slices[i]) else { return "piece start".into() };
    match (parts.lowest_part_at(previous.start), parts.lowest_part_at(site.slices[first].start)) {
        (Some(a), Some(b)) if a == b => "same part as just before".into(),
        (Some(_), Some(_)) => "another part than just before".into(),
        _ => "a rest on either side".into(),
    }
}

/// In a score of three or more parts, what the part that lies lowest on average (a quartet's cello)
/// sounds at the onset, and whether another part sounds below it.
fn lowest_part_note(site: &ErrorSite, parts: &Parts) -> String {
    if parts.count < 3 {
        return "fewer than three parts".into();
    }
    let onset = &site.slices[site.expert.1.0];
    let Some((midi, tpc)) = parts.lowest_part_note_at(onset.start) else { return "rests".into() };
    let place = if onset.bass().is_some_and(|n| n.midi < midi) { "above another part" } else { "lowest" };
    format!("{place}, {}", role(site, tpc))
}

fn parts_at_onset(site: &ErrorSite, parts: &Parts) -> String {
    let sounding = parts.sounding_at(span_slices(site)[0].start).len();
    format!("{} of {}", sounding.min(4), parts.count.min(4))
}

fn bass_rule(segment: &ChordSegment) -> String {
    let bass = segment.bass;
    let rule = match bass.follows {
        0 if bass.note.is_none() => "no bass",
        0 if bass.note == bass.lowest => "lowest chord tone",
        0 => "offbeat fifth below accented root",
        1 => "opening rival",
        2 => "lowest rival",
        _ => "part rival",
    };
    rule.into()
}

#[cfg(test)]
#[path = "probe_bass_features_tests.rs"]
mod tests;
