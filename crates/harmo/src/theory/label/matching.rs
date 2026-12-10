//! Exact matches of labels.

use crate::theory::label::Label;

/// Reports which parts of two labels are the same, in this order: the key, the Roman numeral's degree (with the key
/// it is applied to), the chord's quality, its inversion, its root, all of these, and the chord (quality, inversion
/// and root) whatever the key.
pub fn feature_matches(a: &Label, b: &Label) -> [bool; 7] {
    let key = a.key == b.key;
    let degree = a.degree == b.degree && a.secondary == b.secondary;
    let quality = a.quality == b.quality;
    let inversion = a.inversion == b.inversion;
    let root = a.root == b.root;
    let chord = quality && inversion && root;
    [key, degree, quality, inversion, root, key && degree && chord, chord]
}

/// Reports whether a label is exactly another: the same key, Roman numeral, chord and inversion.
/// Against an expert's label, this is the verdict right.
pub fn is_exact_match(a: &Label, b: &Label) -> bool {
    feature_matches(a, b)[5]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    fn label(key: &str, root: &str, bass: &str) -> Label {
        let key = Key::parse(key, "major").unwrap();
        let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
        Label::new(key, None, chord, tpc_from_name(bass).unwrap())
    }

    #[test]
    fn the_same_label_matches_exactly() {
        assert!(is_exact_match(&label("C", "G", "G"), &label("C", "G", "G")));
    }

    #[test]
    fn an_exact_match_requires_the_key() {
        assert!(!is_exact_match(&label("G", "G", "G"), &label("C", "G", "G")));
    }

    #[test]
    fn an_exact_match_requires_the_inversion() {
        assert!(!is_exact_match(&label("C", "G", "B"), &label("C", "G", "G")));
    }
}
