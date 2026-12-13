use harmo_bench::manifest::*;

fn ids(collection: &str, count: usize) -> Vec<String> {
    (0..count).map(|n| format!("{collection}-piece-{n:03}")).collect()
}

fn sampled(ids: &[String]) -> usize {
    ids.iter().filter(|id| is_in_quick_sample(id)).count()
}

#[test]
fn the_quick_sample_holds_about_a_fifth_of_the_pieces() {
    let sampled = sampled(&ids("textbooks", 1000));
    assert!((150..=250).contains(&sampled), "{sampled} of 1000 sampled");
}

#[test]
fn every_collection_keeps_part_of_its_pieces_in_the_quick_sample() {
    let collections = ["early-choral", "quartets", "piano-sonatas", "variations-and-grounds"];
    let shares: Vec<usize> = collections.iter().map(|collection| sampled(&ids(collection, 100))).collect();
    assert!(shares.iter().all(|share| (8..=35).contains(share)), "{shares:?} of 100 sampled");
}

#[test]
fn the_quick_sample_keeps_a_fixed_choice_across_versions() {
    let chosen: Vec<bool> = ["a", "b", "c", "d", "e", "f"].iter().map(|id| is_in_quick_sample(id)).collect();
    assert_eq!(chosen, [false, false, false, false, false, true]);
}
