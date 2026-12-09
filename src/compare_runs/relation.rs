//! The kind of difference between two runs' readings at a place, named by how each reading that changed differs
//! from the first reading of its list.

use crate::bench::offered_lists::Offer;
use crate::bench::probe_offers_relation::label_relation;
use crate::theory::label::Label;

/// Names how the readings that one list has and the other lacks differ, such as `key: relative`.
///
/// A reading listed after the first is compared with the first reading of its own list; a reading listed first
/// is compared with the first reading of the other list. Where both lists hold the same readings, the kind is
/// `same readings, reordered` or `same readings, other verdicts`.
pub fn kinds_of_difference(before: &[Offer], after: &[Offer]) -> Vec<String> {
    let (old, new) = (labels(before), labels(after));
    let mut kinds: Vec<String> = changed(&new, &old).chain(changed(&old, &new)).collect();
    kinds.sort();
    kinds.dedup();
    if kinds.is_empty() {
        let kind = if old == new { "same readings, other verdicts" } else { "same readings, reordered" };
        kinds.push(kind.to_string());
    }
    kinds
}

fn labels(offers: &[Offer]) -> Vec<Label> {
    offers.iter().map(|offer| offer.label).collect()
}

/// The kinds of the readings of `list` that `other` lacks.
fn changed<'a>(list: &'a [Label], other: &'a [Label]) -> impl Iterator<Item = String> + 'a {
    let is_new = |label: &&Label| !other.contains(label);
    list.iter().enumerate().filter(move |(_, label)| is_new(label)).map(move |(rank, label)| {
        let reference = if rank == 0 { other.first() } else { list.first() };
        match reference {
            Some(reference) => {
                let (layer, relation) = label_relation(label, reference);
                format!("{layer}: {relation}")
            }
            None => "offered where nothing was".to_string(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::practical::Category;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::{Key, Mode};

    fn offer(key: Key, root: i32) -> Offer {
        let label = Label::new(key, None, Chord::new(root, Quality::Major), root);
        Offer { label, verdicts: [Category::Right; 3] }
    }

    const C: Key = Key { tonic: 0, mode: Mode::Major };
    const A_MINOR: Key = Key { tonic: 3, mode: Mode::Minor };

    #[test]
    fn an_alternative_added_is_named_against_the_first_reading() {
        let kinds = kinds_of_difference(&[offer(C, 0)], &[offer(C, 0), offer(A_MINOR, 0)]);
        assert_eq!(kinds, ["key: relative"]);
    }

    #[test]
    fn a_new_first_reading_is_named_against_the_old_one() {
        assert_eq!(kinds_of_difference(&[offer(C, 0)], &[offer(C, 1)]), ["chord: another root"]);
    }

    #[test]
    fn the_same_readings_in_another_order_are_reordered() {
        let (a, b) = (offer(C, 0), offer(C, 1));
        assert_eq!(kinds_of_difference(&[a, b], &[b, a]), ["same readings, reordered"]);
    }
}
