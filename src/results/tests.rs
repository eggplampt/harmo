//! Tests the text of RESULTS.md and the checks on the sentences whose wording depends on the figures.

use super::figures::Figures;
use super::markdown_text::document;

fn figures() -> Figures {
    Figures {
        rows: [[61.1, 13.9, 14.6, 10.4], [56.7, 15.1, 14.4, 13.7], [66.5, 13.2, 12.6, 7.7]],
        early_offered: 3.05,
        settled_offered: 1.45,
        tune_pieces: 975,
        test_pieces: 60,
        test_right: 58.0,
        test_unexplained: 12.6,
        judged_places: 96,
        judged_wrong: 2.94,
        judged_stricter: 6.2,
        agreement_pieces: 150,
        experts_agree: 82.2,
        engine_matches_expert: 67.8,
        cadences_mps: 63.9,
        cadences_bps: 53.1,
        test_exact: 57.1,
        comparison: vec![("WiR".into(), 61.2, Some(56.4)), ("MPS".into(), 65.6, None)],
        published: 1,
        higher_than_published: 1,
        largest_group: "key".into(),
        key_related: 80.0,
        alternatives_unexplained: 53.1,
        tune_chord: 75.0,
    }
}

fn fails(change: impl FnOnce(&mut Figures)) -> bool {
    let mut f = figures();
    change(&mut f);
    f.check().is_err()
}

#[test]
fn fills_the_text_with_whole_percentages() {
    let text = document(&figures());
    assert!(text.contains("| Its main answer, after hearing the whole piece | 61% | 14% | 15% | 10% |"));
    assert!(text.contains("the main answer is 58% right and 13% unexplained"));
    assert!(text.contains("About 3% of the music was judged wrong, or about 6%"));
    assert!(text.contains("(57% right against 61%)"));
}

#[test]
fn names_the_mean_numbers_offered() {
    let text = document(&figures());
    assert!(text.contains("it offers about three readings of it; two bars later, 1.4 on average"));
    assert!(
        text.contains("| The best of the readings it still offers two bars later | 66% | 13% | 13% | 8% |")
    );
}

#[test]
fn refuses_alternatives_kept_as_long_as_offered() {
    assert!(fails(|f| f.settled_offered = 2.9));
}

#[test]
fn sets_each_collection_beside_augmentednet() {
    let text = document(&figures());
    assert!(text.contains("| WiR | 61% | 56% |"));
    assert!(text.contains("| MPS | 66% | – |"));
    assert!(text.contains("higher than AugmentedNet on 1 of the 1 collections"));
}

#[test]
fn has_only_the_sections_of_the_page() {
    let text = document(&figures());
    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with('#')).collect();
    assert_eq!(
        headings,
        [
            "# Results",
            "## How often it is right",
            "## Where it is weak",
            "## Compared with other systems",
            "## How these figures are made"
        ]
    );
}

#[test]
fn accepts_figures_that_support_every_sentence() {
    assert_eq!(figures().check(), Ok(()));
}

#[test]
fn refuses_to_say_keys_cause_most_differences_when_they_do_not() {
    assert!(fails(|f| f.largest_group = "root".into()));
}

#[test]
fn refuses_to_say_key_differences_are_mostly_related_keys_when_they_are_not() {
    assert!(fails(|f| f.key_related = 40.0));
}

#[test]
fn refuses_to_call_the_alternatives_often_poor_when_few_are_unexplained() {
    assert!(fails(|f| f.alternatives_unexplained = 20.0));
    assert!(
        document(&figures())
            .contains("Of the extra readings it still offers two bars later, 53% are unexplained")
    );
}

#[test]
fn refuses_to_say_the_reading_at_the_time_is_less_accurate_when_it_is_not() {
    assert!(fails(|f| f.rows[1][0] = 62.0));
}

#[test]
fn refuses_to_say_the_experts_agree_more_when_they_do_not() {
    assert!(fails(|f| f.engine_matches_expert = 83.0));
}

#[test]
fn refuses_to_say_cadences_are_harder_when_they_are_not() {
    assert!(fails(|f| f.cadences_mps = 80.0));
}

#[test]
fn refuses_a_mean_offered_it_cannot_name() {
    assert!(fails(|f| f.early_offered = 1.2));
}
