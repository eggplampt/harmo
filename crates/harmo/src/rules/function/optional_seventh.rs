//! A seventh that sounds for part of a chord, heard either as a member of the chord or as a nonchord tone.

use crate::engine::key::hooks::{KeyHook, KeyRecentContext, OptionalMembers};
use crate::engine::rule::{Citation, Hook, Rule, Topic};
use crate::rules::sources::KOSTKA_PAYNE_ALMEN_2023;
use crate::score::slicing::Slice;
use crate::theory::chord::Quality;
use std::hash::{Hash, Hasher};

pub const RULES: &[Rule] = &[Rule {
    id: "function.optional_seventh",
    location: concat!(file!(), ":", line!()),
    topic: Topic::Function,
    summary: "Hear a seventh that has sounded for part of a chord either as a member of the chord or as a \
              nonchord tone, so that a hearing that holds it and one that does not are both kept as parents.",
    citations: &[
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "pp. 219, 247 (a seventh that sounds for only part of a chord may be labelled as a chord \
                      member or as a nonchord tone)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "ch. 22, pp. 382–389 (the augmented sixth chords, whose fourth note is no seventh)",
        },
    ],
    principles: &[],
    explainers: &[],
    default_weight: 1.0,
    params: &[],
    hooks: &[Hook::Key(KeyHook::OptionalMembers(seventh_members))],
}];

/// Returns how the history hears the sevenths of the recent chords: the seventh of each seventh chord other than an
/// augmented sixth is optional, whether it has sounded, and whether it sounds plainly, in every slice of its segment
/// so far or in the segment's first slice. What a hearing kept apart must share is each segment's triad, bass, key
/// and function, and where each segment after the first begins.
fn seventh_members(context: &KeyRecentContext, _: &[f64]) -> OptionalMembers {
    let slices = context.history.slices;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let since = slices[context.now].start - context.window;
    let mut members = OptionalMembers { shared: 0, held: 0, sounded: 0, fixed: 0 };
    let mut end = context.now + 1;
    for (index, segment) in context.history.segments().take(u32::BITS as usize).enumerate() {
        let chord = segment.heard.chord;
        chord.root.hash(&mut hasher);
        let template = chord.quality.template();
        template[..template.len().min(3)].hash(&mut hasher);
        segment.heard.bass_tpc().hash(&mut hasher);
        segment.function.hash(&mut hasher);
        let start = segment.heard.start as usize;
        if template.len() == 4 && !is_augmented_sixth(chord.quality) {
            members.held |= 1 << index;
            if segment.heard.has_heard_member(3) {
                members.sounded |= 1 << index;
            }
            let seventh = crate::pitch::pitch_class(chord.root + template[3]);
            let sounds =
                |slice: &Slice| slice.notes.iter().any(|n| crate::pitch::pitch_class(n.tpc) == seventh);
            if slices[start..end].iter().all(sounds) || sounds(&slices[start]) {
                members.fixed |= 1 << index;
            }
        }
        if slices[start].start <= since {
            break;
        }
        segment.heard.start.hash(&mut hasher);
        end = start;
    }
    members.shared = hasher.finish();
    members
}

fn is_augmented_sixth(quality: Quality) -> bool {
    matches!(quality, Quality::ItalianSixth | Quality::FrenchSixth | Quality::GermanSixth)
}
