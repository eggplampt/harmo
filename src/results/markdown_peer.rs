//! Renders the engine's agreement with each of two analysts beside their agreement with each other,
//! and the kinds of its departures beside theirs.

use super::markdown_agreement::set_title;
use super::markdown_blocks::{details, named, subsection};
use super::markdown_table::{percent, table};
use crate::bench::peer_agreement::{PEER_MEASURES, PeerRates, PeerSummary};
use crate::bench::report::SetRecord;

/// The sets shown, the first with its departures by kind in full view.
const SETS: [&str; 7] =
    ["agreement", "agreement-tune", "tune", "tune-early_choral", "tune-mps", "tune-tavern", "anet-test"];

const INTRODUCTION: &str = "The figures above ask whether the engine gives the experts' reading. These ask whether it reads as one of them would. Two experts who analyse the same piece agree with each other at some rate, and that rate is what a further expert of the same standing would be expected to reach with either of them, without assuming that one ideal analysis exists. The engine's final reading is therefore compared with each expert in turn, the main expert and the second, and its rate set beside theirs. Only the final reading is compared, since each expert too gives a single reading. In every figure, labels written differently count as matching, and each figure is a percentage of the frames that both experts label. [The engine as a third expert](docs/measures.md#the-engine-as-a-third-expert) defines the figures, and [docs/design/defensible-readings.md](docs/design/defensible-readings.md) records what they can and cannot say about whether a reading is defensible.

- **The gap** is how many points less often the engine agrees with one of the experts (on average over the two) than the two experts agree with each other. At zero, the engine would differ from an expert no more often than another expert does.
- **Final reading matches either expert** is how often the final reading is one that an expert gives for the piece. It is the share of the music where the reading is known to be acceptable, since an expert wrote it.
";

const CHECK_INTRODUCTION: &str = "The target for the frames where two experts agree, the rate at which a third expert would give the label they agree on, assumes that each expert matches one ideal analysis independently of the others, and that two experts agree only through it. With three readers, the engine being the third, that assumption makes a prediction that the data can contradict: the three pairwise rates fix each reader's rate of matching the ideal, and all three readers should then agree at the product of those rates, which is the square root of the product of the pairwise rates. The check is made with labels compared exactly and with labels written differently counted as the same.
";

const DEPARTURES_INTRODUCTION: &str = "A **departure** is a frame where one reading differs from an expert's label in more than how it is written. Each departure is sorted by its kind as the errors are under [Where the errors are](#where-the-errors-are): by the key first, then the root, whether the chord is applied, the quality and the inversion. The kinds are named for what the departing reading does. Each frame is compared with each of its two experts, so the rates are percentages of twice the frames.

- **Engine's rate** and **experts' rate** give how often the final reading departs from an expert in that way, and how often one expert departs from the other.
- **Ratio** is the first divided by the second. Near 1, the engine departs in that way about as often as experts do from each other.
- **95% interval** is an interval for the ratio, from resampling the set's pieces 1000 times. Where it reaches down to 1 or below, the figures cannot show that the engine departs in that way more often than experts do, and [Keeping a change](docs/measures.md#keeping-a-change) then asks a change aimed at that kind to gain against the second expert as well as the main one. The kinds on `tune` decide that check, since changes are judged on `tune`.
- **Shared with the other expert** is the percentage of the engine's departures of that kind on which it matches the piece's other expert, so that an expert is known to read the music as the engine does.
";

/// Renders the subsection for the sets with two analyses.
pub fn render_peer(sets: &[SetRecord]) -> String {
    let shown: Vec<(&SetRecord, &PeerSummary)> = named(sets, &SETS, |s| &s.name)
        .into_iter()
        .filter_map(|set| Some((set, set.agreement.as_ref()?.peer.as_ref().filter(|p| p.frames > 0)?)))
        .collect();
    let Some((_, leading)) = shown.first() else {
        return String::new();
    };
    let later: Vec<String> = shown[1..].iter().map(|(set, peer)| departures_block(set, peer)).collect();
    let body = [
        format!("{INTRODUCTION}\n{}", rates_table(&shown, 1)),
        details(
            "A check of the target's assumption",
            &format!("{CHECK_INTRODUCTION}\n{}", check_table(&shown)),
        ),
        format!("{DEPARTURES_INTRODUCTION}\nOn `{}`:\n\n{}", SETS[0], departures_table(leading)),
        departures_summary(leading),
        details("Departures by kind on the other sets", &later.join("\n")),
    ];
    // The anchor keeps the links of earlier records, which named this subsection "a third analyst".
    let anchor = "<a id=\"the-engine-as-a-third-analyst\"></a>\n\n";
    format!("{anchor}{}", subsection("The engine as a third expert", &body.join("\n")))
}

fn rates_table(shown: &[(&SetRecord, &PeerSummary)], measure: usize) -> String {
    let header = [
        "set",
        "frames",
        "experts agree with each other",
        "engine agrees with the main expert",
        "engine agrees with the second expert",
        "gap",
        "final reading matches either expert",
    ];
    let row = |(set, peer): &(&SetRecord, &PeerSummary)| {
        let rates = &peer.rates[measure];
        let mut cells = vec![set_title(&set.name), peer.frames.to_string()];
        cells.extend(
            [rates.analysts, rates.engine_first, rates.engine_second, rates.gap(), rates.engine_either]
                .map(percent),
        );
        cells
    };
    table(&header, &shown.iter().map(row).collect::<Vec<_>>())
}

fn check_table(shown: &[(&SetRecord, &PeerSummary)]) -> String {
    let header = ["set", "measure", "all three agree", "predicted if independent"];
    let row = |set: &SetRecord, measure: &str, rates: &PeerRates| {
        vec![
            set_title(&set.name),
            shown_measure(measure).to_string(),
            percent(rates.all),
            percent(rates.all_if_independent()),
        ]
    };
    let rows: Vec<Vec<String>> = shown
        .iter()
        .flat_map(|(set, peer)| PEER_MEASURES.iter().zip(&peer.rates).map(|(m, r)| row(set, m, r)))
        .collect();
    table(&header, &rows)
}

/// Names a measure of `PEER_MEASURES` as readers see it.
fn shown_measure(measure: &str) -> &str {
    match measure {
        "full" => "exact",
        "full eq" => "written differently counts",
        other => other,
    }
}

fn departures_table(peer: &PeerSummary) -> String {
    let header =
        ["kind", "engine's rate", "experts' rate", "ratio", "95% interval", "shared with the other expert"];
    let mut kinds: Vec<_> = peer.departures.iter().filter(|d| d.engine > 0.0 || d.analysts > 0.0).collect();
    kinds.sort_by(|a, b| b.engine.total_cmp(&a.engine));
    let ratio = |engine: f64, analysts: f64| {
        if analysts > 0.0 { format!("{:.1}", engine / analysts) } else { String::new() }
    };
    let shared = |part: f64, whole: f64| if whole > 0.0 { percent(part / whole) } else { String::new() };
    let mut rows: Vec<Vec<String>> = kinds
        .iter()
        .map(|d| {
            vec![
                d.kind.replace("analyst", "expert"),
                format!("{:.2}", 100.0 * d.engine),
                format!("{:.2}", 100.0 * d.analysts),
                ratio(d.engine, d.analysts),
                d.ratio_interval.map_or(String::new(), interval),
                shared(d.engine_shared, d.engine),
            ]
        })
        .collect();
    let (engine, analysts) = (peer.engine_departures(), peer.analyst_departures());
    rows.push(vec![
        "all".to_string(),
        format!("{:.2}", 100.0 * engine),
        format!("{:.2}", 100.0 * analysts),
        ratio(engine, analysts),
        String::new(),
        percent(peer.shared_share()),
    ]);
    table(&header, &rows)
}

fn interval([low, high]: [Option<f64>; 2]) -> String {
    let bound = |v: Option<f64>| v.map_or("∞".to_string(), |v| format!("{v:.1}"));
    format!("{} to {}", bound(low), bound(high))
}

fn departures_summary(peer: &PeerSummary) -> String {
    let (engine, excess) = (peer.engine_departures(), peer.excess_departures());
    format!(
        "Counting each kind up to the rate at which the experts depart from each other in the same way, {} points of the engine's {} are within the experts' own rates and {} are beyond them. A departure within those rates is not thereby a defensible reading, and one beyond them is not thereby an error: the figures compare how often, not which.\n",
        percent(engine - excess),
        percent(engine),
        percent(excess),
    )
}

fn departures_block(set: &SetRecord, peer: &PeerSummary) -> String {
    format!("On {}:\n\n{}\n{}", set_title(&set.name), departures_table(peer), departures_summary(peer))
}
