//! Frame-level accuracy and expert-agreement counts.

use super::equivalence::{Credit, EQUIVALENCES};
use super::layer_coverage::{LayerCoverage, LayerSummary};
use super::peer_agreement::{PeerCounts, PeerSummary};
use super::practice_explained::{PracticeExplained, PracticeSummary};
use crate::theory::label::Label;
use serde::{Deserialize, Serialize};

/// The reported features. The first six are AugmentedNet's, in its order,
/// and "full" requires the five before it.
/// "chord" requires quality, inversion and root, whatever the key.
/// "numeral|key" is the rn accuracy over only the frames whose key is correct.
/// "offered" is the share of frames whose full Roman numeral is among the readings the engine offers.
/// "key now" and "full now" score the reading held at the moment rather than the one traced back
/// from the end of the piece.
/// "full eq" and "full eq now" are rn and full now with notational equivalents counted
/// as matches (see `equivalence`), and "key eq" is key with the keys of the frames that full eq credits,
/// and of a tonicization against a short modulation, counted as matches.
pub const FEATURES: [&str; 14] = [
    "key",
    "degree",
    "quality",
    "inversion",
    "root",
    "full",
    "chord",
    "numeral|key",
    "offered",
    "key now",
    "full now",
    "full eq",
    "full eq now",
    "key eq",
];

/// The number of leading features that AugmentedNet reports.
pub const AUGMENTEDNET_FEATURES: usize = 6;

/// The number of leading features that are compared frame by frame.
/// Of the remaining features, "numeral|key" is derived from the counts for "full" and "key",
/// "offered" is counted against the offered readings,
/// and "key now" and "full now" against the in-the-moment reading.
pub const MATCHED_FEATURES: usize = 7;

const KEY: usize = 0;
const FULL: usize = 5;

/// The features compared between a pair of analysts: the matched features, then "full eq".
pub const AGREEMENT_FEATURES: usize = MATCHED_FEATURES + 1;

pub type FeatureCounts = [u64; MATCHED_FEATURES];

type FeatureFlags = [bool; MATCHED_FEATURES];

pub type AgreementCounts = [u64; AGREEMENT_FEATURES];

type AgreementFlags = [bool; AGREEMENT_FEATURES];

pub fn feature_matches(a: &Label, b: &Label) -> FeatureFlags {
    let key = a.key == b.key;
    let degree = a.degree == b.degree && a.secondary == b.secondary;
    let quality = a.quality == b.quality;
    let inversion = a.inversion == b.inversion;
    let root = a.root == b.root;
    let chord = quality && inversion && root;
    [key, degree, quality, inversion, root, key && degree && chord, chord]
}

/// Reports whether two labels agree on the full Roman numeral, the benchmark's "full" feature.
pub fn is_rn_match(a: &Label, b: &Label) -> bool {
    feature_matches(a, b)[FULL]
}

fn add_where<const N: usize>(counts: &mut [u64; N], flags: [bool; N]) {
    for (count, flag) in counts.iter_mut().zip(flags) {
        *count += flag as u64;
    }
}

/// Accuracy of the reading ranked first against one analyst,
/// how often that analyst's reading is among the readings offered,
/// and how often the in-the-moment reading matches it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Accuracy {
    pub frames: u64,
    pub correct: FeatureCounts,
    /// Frames whose full Roman numeral is among the offered readings.
    pub offered: u64,
    /// Sum over frames of the number of distinct full readings offered.
    pub offered_readings: u64,
    /// Frames whose in-the-moment reading has the right key.
    pub now_key: u64,
    /// Frames whose in-the-moment reading has the right full Roman numeral.
    pub now_rn: u64,
    /// Frames whose first-ranked reading matches under the equivalents measure.
    pub equivalent: u64,
    /// Frames whose in-the-moment reading matches under the equivalents measure.
    pub now_equivalent: u64,
    /// Frames whose first-ranked reading's key counts as the expert's under the equivalents measure.
    pub key_equivalent: u64,
    /// Frames that the equivalents measure credits but the exact one does not,
    /// for each of `EQUIVALENCES`.
    pub credits: [u64; EQUIVALENCES.len()],
}

impl Accuracy {
    /// Adds a frame, given the reading ranked first at the end, the offered readings and the in-the-moment reading.
    pub fn add_frame(&mut self, top: Option<&Label>, offered: &[Label], now: Option<&Label>, truth: &Label) {
        self.frames += 1;
        if let Some(top) = top {
            add_where(&mut self.correct, feature_matches(top, truth));
        }
        self.offered += offered.iter().any(|o| is_rn_match(o, truth)) as u64;
        self.offered_readings += offered.len() as u64;
        let now_matches = now.map_or([false; MATCHED_FEATURES], |n| feature_matches(n, truth));
        self.now_key += now_matches[KEY] as u64;
        self.now_rn += now_matches[FULL] as u64;
    }

    /// Adds how the reading ranked first at the end and the in-the-moment reading
    /// of the frame last added match under the equivalents measure,
    /// and whether the first-ranked reading's key counts as the expert's there.
    pub fn add_equivalence(&mut self, top: Option<Credit>, now: Option<Credit>, is_key_credited: bool) {
        self.key_equivalent += is_key_credited as u64;
        self.equivalent += top.is_some() as u64;
        self.now_equivalent += now.is_some() as u64;
        if let Some(index) = top.and_then(|credit| EQUIVALENCES.iter().position(|&e| e == credit)) {
            self.credits[index] += 1;
        }
    }

    pub fn merge(&mut self, other: &Accuracy) {
        self.frames += other.frames;
        add_where_counts(&mut self.correct, &other.correct);
        add_where_counts(&mut self.credits, &other.credits);
        self.equivalent += other.equivalent;
        self.now_equivalent += other.now_equivalent;
        self.key_equivalent += other.key_equivalent;
        self.offered += other.offered;
        self.offered_readings += other.offered_readings;
        self.now_key += other.now_key;
        self.now_rn += other.now_rn;
    }

    /// Returns the rate for each of `FEATURES`.
    pub fn rates(&self) -> Vec<f64> {
        let mut rates: Vec<f64> = self.correct.iter().map(|&c| ratio(c, self.frames)).collect();
        rates.push(ratio(self.correct[FULL], self.correct[KEY]));
        rates.push(ratio(self.offered, self.frames));
        rates.push(ratio(self.now_key, self.frames));
        rates.push(ratio(self.now_rn, self.frames));
        rates.push(ratio(self.equivalent, self.frames));
        rates.push(ratio(self.now_equivalent, self.frames));
        rates.push(ratio(self.key_equivalent, self.frames));
        rates
    }

    /// Returns the mean number of distinct readings offered per frame.
    pub fn mean_offered(&self) -> f64 {
        ratio(self.offered_readings, self.frames)
    }
}

/// Counts comparing the engine with a pair of analysts, frame by frame.
///
/// Where the analysts agree, the engine's first-ranked reading should give their common reading
/// about as often as an expert would, estimated as the square root of the analysts' agreement rate.
/// How often the in-the-moment reading matches them is counted beside it,
/// and so is how often the reading ranked first at the end matches each analyst, whether or not they agree.
/// Where they disagree, the engine's offered readings should include both analysts' readings.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Agreement {
    pub frames: u64,
    pub analysts_agree: AgreementCounts,
    pub top_matches_consensus: AgreementCounts,
    /// Frames where the analysts agree and the in-the-moment reading matches them.
    pub now_matches_consensus: AgreementCounts,
    pub offered_first_analyst: AgreementCounts,
    pub offered_second_analyst: AgreementCounts,
    pub offered_both: AgreementCounts,
    pub top_matches_either: AgreementCounts,
    /// Frames where the reading ranked first at the end matches the first analyst of the pair, and the second.
    pub top_matches_each: [AgreementCounts; 2],
    /// Sum over frames of the number of distinct full readings offered.
    pub offered_readings: u64,
    /// Coverage with keys, chords and numerals offered one layer at a time.
    pub layers: LayerCoverage,
    /// How much of the analysts' disagreement bass practice, level of detail, the cadential six-four, the dominant, tonicization and pivot placement explain.
    pub practice: PracticeExplained,
    /// The engine compared with each analyst as one more analyst of the piece.
    pub peer: PeerCounts,
}

/// How the labels of one frame match under the equivalents measure, for a pair of analysts.
#[derive(Clone, Copy, Debug, Default)]
pub struct EquivalentMatches {
    pub analysts: bool,
    pub top_first: bool,
    pub top_second: bool,
    pub now_first: bool,
    pub offers_first: bool,
    pub offers_second: bool,
}

impl Agreement {
    /// Adds a frame, given the reading ranked first at the end and the in-the-moment reading, the offered readings,
    /// and the analysts' labels.
    pub fn add_frame(
        &mut self,
        (top, now): (Option<&Label>, Option<&Label>),
        offered: &[Label],
        (first, second): (&Label, &Label),
        equivalents: EquivalentMatches,
    ) {
        self.frames += 1;
        self.offered_readings += offered.len() as u64;
        let none = [false; MATCHED_FEATURES];
        let offers = |truth: &Label| offered.iter().fold(none, |acc, o| or(acc, feature_matches(o, truth)));
        let agree = with(feature_matches(first, second), equivalents.analysts);
        let top_first = with(top.map_or(none, |t| feature_matches(t, first)), equivalents.top_first);
        let top_second = with(top.map_or(none, |t| feature_matches(t, second)), equivalents.top_second);
        let now_first = with(now.map_or(none, |n| feature_matches(n, first)), equivalents.now_first);
        let offers_first = with(offers(first), equivalents.offers_first);
        let offers_second = with(offers(second), equivalents.offers_second);
        let disagree = agree.map(|a| !a);
        add_where(&mut self.analysts_agree, agree);
        add_where(&mut self.top_matches_consensus, and(agree, top_first));
        add_where(&mut self.now_matches_consensus, and(agree, now_first));
        add_where(&mut self.offered_first_analyst, and(disagree, offers_first));
        add_where(&mut self.offered_second_analyst, and(disagree, offers_second));
        add_where(&mut self.offered_both, and(disagree, and(offers_first, offers_second)));
        add_where(&mut self.top_matches_either, and(disagree, or(top_first, top_second)));
        add_where(&mut self.top_matches_each[0], top_first);
        add_where(&mut self.top_matches_each[1], top_second);
    }

    pub fn merge(&mut self, other: &Agreement) {
        self.frames += other.frames;
        self.offered_readings += other.offered_readings;
        self.layers.merge(&other.layers);
        self.practice.merge(&other.practice);
        self.peer.merge(&other.peer);
        let pairs = [
            (&mut self.analysts_agree, &other.analysts_agree),
            (&mut self.top_matches_consensus, &other.top_matches_consensus),
            (&mut self.now_matches_consensus, &other.now_matches_consensus),
            (&mut self.offered_first_analyst, &other.offered_first_analyst),
            (&mut self.offered_second_analyst, &other.offered_second_analyst),
            (&mut self.offered_both, &other.offered_both),
            (&mut self.top_matches_either, &other.top_matches_either),
        ];
        for (mine, theirs) in pairs {
            add_where_counts(mine, theirs);
        }
        for (mine, theirs) in self.top_matches_each.iter_mut().zip(&other.top_matches_each) {
            add_where_counts(mine, theirs);
        }
    }

    /// Frames where the analysts disagree, for each matched feature.
    pub fn disagreements(&self) -> Vec<u64> {
        self.analysts_agree.iter().map(|agree| self.frames - agree).collect()
    }

    pub fn summary(&self) -> AgreementSummary {
        let per_feature = |f: &dyn Fn(usize) -> f64| (0..AGREEMENT_FEATURES).map(f).collect();
        let disagreements = |i: usize| self.frames - self.analysts_agree[i];
        AgreementSummary {
            analyst_agreement: per_feature(&|i| ratio(self.analysts_agree[i], self.frames)),
            target_consensus_rate: per_feature(&|i| ratio(self.analysts_agree[i], self.frames).sqrt()),
            consensus_rate: per_feature(&|i| ratio(self.top_matches_consensus[i], self.analysts_agree[i])),
            now_consensus_rate: Some(per_feature(&|i| {
                ratio(self.now_matches_consensus[i], self.analysts_agree[i])
            })),
            disagreement_coverage: per_feature(&|i| ratio(self.offered_both[i], disagreements(i))),
            disagreement_top_matches_either: per_feature(&|i| {
                ratio(self.top_matches_either[i], disagreements(i))
            }),
            engine_agreement: Some(per_feature(&|i| {
                ratio(self.top_matches_each[0][i] + self.top_matches_each[1][i], 2 * self.frames)
            })),
            mean_offered: ratio(self.offered_readings, self.frames),
            layers: Some(self.layers.summary()),
            practice: Some(self.practice.summary()),
            peer: Some(self.peer.summary()),
        }
    }
}

/// Agreement rates for each of the first `MATCHED_FEATURES` features and then "full eq".
/// Runs saved before "full eq" was added lack its rate.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgreementSummary {
    pub analyst_agreement: Vec<f64>,
    pub target_consensus_rate: Vec<f64>,
    pub consensus_rate: Vec<f64>,
    /// Where the analysts agree, how often the in-the-moment reading matches them. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now_consensus_rate: Option<Vec<f64>>,
    pub disagreement_coverage: Vec<f64>,
    pub disagreement_top_matches_either: Vec<f64>,
    /// How often the reading ranked first at the end matches one analyst, averaged over the two. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine_agreement: Option<Vec<f64>>,
    pub mean_offered: f64,
    /// Coverage with each layer offered on its own. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<LayerSummary>,
    /// How much of the analysts' disagreement bass practice, level of detail, the cadential six-four, the dominant, tonicization and pivot placement explain. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice: Option<PracticeSummary>,
    /// The engine compared with each analyst as one more analyst. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<PeerSummary>,
}

impl AgreementSummary {
    /// Returns, for each feature, the analysts' agreement with each other
    /// less the first-ranked reading's mean agreement with one of them.
    pub fn gap_to_analysts(&self) -> Option<Vec<f64>> {
        let engine = self.engine_agreement.as_ref()?;
        Some(self.analyst_agreement.iter().zip(engine).map(|(a, e)| a - e).collect())
    }
}

fn add_where_counts<const N: usize>(counts: &mut [u64; N], other: &[u64; N]) {
    for (count, extra) in counts.iter_mut().zip(other) {
        *count += extra;
    }
}

/// Appends the equivalents measure's flag to the matched features' flags.
fn with(flags: FeatureFlags, equivalent: bool) -> AgreementFlags {
    std::array::from_fn(|i| if i < MATCHED_FEATURES { flags[i] } else { equivalent })
}

fn and<const N: usize>(a: [bool; N], b: [bool; N]) -> [bool; N] {
    std::array::from_fn(|i| a[i] && b[i])
}

fn or<const N: usize>(a: [bool; N], b: [bool; N]) -> [bool; N] {
    std::array::from_fn(|i| a[i] || b[i])
}

fn ratio(numerator: u64, denominator: u64) -> f64 {
    if denominator == 0 { 0.0 } else { numerator as f64 / denominator as f64 }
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

    fn index(feature: &str) -> usize {
        FEATURES.iter().position(|f| *f == feature).unwrap()
    }

    fn rate(accuracy: &Accuracy, feature: &str) -> f64 {
        accuracy.rates()[index(feature)]
    }

    /// Two frames in C: one wholly right, one with the right chord read in the wrong key.
    /// One frame in G with the right key and the wrong inversion.
    fn accuracy() -> Accuracy {
        let mut accuracy = Accuracy::default();
        accuracy.add_frame(Some(&label("C", "G", "G")), &[], None, &label("C", "G", "G"));
        accuracy.add_frame(Some(&label("G", "G", "G")), &[], None, &label("C", "G", "G"));
        accuracy.add_frame(Some(&label("G", "D", "F#")), &[], None, &label("G", "D", "D"));
        accuracy
    }

    /// One frame whose reading is offered second, one offered only in another key,
    /// and one with nothing offered: five readings in all.
    fn offers() -> Accuracy {
        let mut accuracy = Accuracy::default();
        let truth = label("C", "G", "G");
        accuracy.add_frame(None, &[label("C", "G", "B"), truth], None, &truth);
        accuracy.add_frame(
            None,
            &[label("C", "F", "F"), label("G", "G", "G"), label("C", "C", "C")],
            None,
            &truth,
        );
        accuracy.add_frame(None, &[], None, &truth);
        accuracy
    }

    #[test]
    fn chord_ignores_the_key() {
        assert!(feature_matches(&label("G", "G", "G"), &label("C", "G", "G"))[index("chord")]);
    }

    #[test]
    fn chord_requires_the_inversion() {
        assert!(!feature_matches(&label("C", "G", "B"), &label("C", "G", "G"))[index("chord")]);
    }

    #[test]
    fn chord_rate_counts_frames_with_the_wrong_key() {
        assert_eq!(rate(&accuracy(), "chord"), 2.0 / 3.0);
    }

    #[test]
    fn rn_given_key_counts_only_frames_with_the_right_key() {
        assert_eq!(rate(&accuracy(), "numeral|key"), 0.5);
    }

    #[test]
    fn rn_given_key_is_zero_without_a_right_key() {
        assert_eq!(rate(&Accuracy::default(), "numeral|key"), 0.0);
    }

    #[test]
    fn offered_counts_a_reading_offered_below_the_top() {
        assert_eq!(rate(&offers(), "offered"), 1.0 / 3.0);
    }

    #[test]
    fn offered_requires_the_key() {
        let mut accuracy = Accuracy::default();
        accuracy.add_frame(None, &[label("G", "G", "G")], None, &label("C", "G", "G"));
        assert_eq!(rate(&accuracy, "offered"), 0.0);
    }

    #[test]
    fn offered_requires_the_inversion() {
        let mut accuracy = Accuracy::default();
        accuracy.add_frame(None, &[label("C", "G", "B")], None, &label("C", "G", "G"));
        assert_eq!(rate(&accuracy, "offered"), 0.0);
    }

    #[test]
    fn offered_is_independent_of_the_top_reading() {
        let mut accuracy = Accuracy::default();
        accuracy.add_frame(Some(&label("C", "G", "G")), &[], None, &label("C", "G", "G"));
        assert_eq!(rate(&accuracy, "offered"), 0.0);
    }

    #[test]
    fn mean_offered_averages_over_frames() {
        assert_eq!(offers().mean_offered(), 5.0 / 3.0);
    }

    #[test]
    fn merge_adds_offered_counts() {
        let mut merged = offers();
        merged.merge(&offers());
        assert_eq!(rate(&merged, "offered"), 1.0 / 3.0);
    }

    /// One frame whose in-the-moment reading is wholly right but whose first-ranked reading is in another key.
    fn revised() -> Accuracy {
        let mut accuracy = Accuracy::default();
        let truth = label("C", "G", "G");
        accuracy.add_frame(Some(&label("G", "G", "G")), &[], Some(&truth), &truth);
        accuracy
    }

    #[test]
    fn rn_now_counts_the_in_the_moment_reading() {
        assert_eq!(rate(&revised(), "full now"), 1.0);
    }

    #[test]
    fn rn_ignores_the_in_the_moment_reading() {
        assert_eq!(rate(&revised(), "full"), 0.0);
    }

    #[test]
    fn key_now_counts_the_in_the_moment_key() {
        assert_eq!(rate(&revised(), "key now"), 1.0);
    }

    #[test]
    fn key_now_is_zero_without_an_in_the_moment_reading() {
        assert_eq!(rate(&accuracy(), "key now"), 0.0);
    }

    #[test]
    fn rn_now_requires_the_inversion() {
        let mut accuracy = Accuracy::default();
        accuracy.add_frame(None, &[], Some(&label("C", "G", "B")), &label("C", "G", "G"));
        assert_eq!(rate(&accuracy, "full now"), 0.0);
    }

    #[test]
    fn merge_adds_in_the_moment_counts() {
        let mut merged = revised();
        merged.merge(&accuracy());
        assert_eq!(rate(&merged, "full now"), 0.25);
    }

    /// One frame where the analysts agree, whose first-ranked reading is in another key
    /// and whose in-the-moment reading matches them.
    fn consensus() -> Agreement {
        let mut agreement = Agreement::default();
        let (truth, other) = (label("C", "G", "G"), label("G", "G", "G"));
        let equivalents = EquivalentMatches { analysts: true, now_first: true, ..Default::default() };
        agreement.add_frame((Some(&other), Some(&truth)), &[], (&truth, &truth), equivalents);
        agreement
    }

    #[test]
    fn the_in_the_moment_reading_is_scored_against_the_consensus() {
        assert_eq!(consensus().summary().now_consensus_rate.unwrap()[index("full")], 1.0);
    }

    #[test]
    fn the_top_reading_is_scored_apart_from_the_in_the_moment_reading() {
        assert_eq!(consensus().summary().consensus_rate[index("full")], 0.0);
    }

    #[test]
    fn the_in_the_moment_consensus_counts_equivalents() {
        assert_eq!(consensus().now_matches_consensus[AGREEMENT_FEATURES - 1], 1);
    }

    #[test]
    fn rates_cover_every_feature() {
        assert_eq!(accuracy().rates().len(), FEATURES.len());
    }
}
