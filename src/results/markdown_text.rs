//! The text of RESULTS.md, in one place so that it can be revised as a whole. Every number comes from
//! `Figures`; every sentence whose wording depends on the numbers is checked by `Figures::check` first.

use super::figures::{Figures, whole};

/// Renders RESULTS.md from figures that have passed their checks.
pub fn document(f: &Figures) -> String {
    let [main, now, best] = &f.rows;
    let row = |name: &str, r: &[f64; 4]| {
        format!("| {name} | {}% | {}% | {}% | {}% |", whole(r[0]), whole(r[1]), whole(r[2]), whole(r[3]))
    };
    let comparison: Vec<String> = f
        .comparison
        .iter()
        .map(|(name, engine, published)| {
            let published = published.map_or("–".to_string(), |p| format!("{}%", whole(p)));
            format!("| {name} | {}% | {published} |", whole(*engine))
        })
        .collect();
    format!(
        "# Results

harmo reads a score from beginning to end, the way a listener hears it, and labels the harmony: the key at each point, and each chord as a Roman numeral in that key. Where more than one reading fits, it offers a few alternatives beside its main answer.

We check its labels against analyses written by music experts. Every figure below is a share of the music's length.

## How often it is right

We sort the engine's labels into four groups:

- **Right:** the same label an expert wrote.
- **Same reading, written differently:** for example V7 where the expert wrote V for a chord whose seventh sounds only briefly.
- **A defensible alternative:** a different reading that the textbooks accept, such as placing a key change a chord earlier.
- **Unexplained:** a difference that none of our rules accounts for. Not all of these are mistakes; many are readings a musician would also accept.

| | Right | Written differently | Defensible | Unexplained |
|---|---:|---:|---:|---:|
{}
{}
{}

The last row takes, at each moment, the best of the readings the engine still offers for that moment two bars later, its main answer among them.

These are the {} pieces we develop on. On {} pieces held back for testing, the main answer is {}% right and {}% unexplained.

To estimate how much is actually wrong, we had a random sample of {} places judged against the score. About {}% of the music was judged wrong, or about {}% by a stricter standard we used earlier. This is an estimate from a small sample, judged by AI models rather than people.

## Where it is weak

- **Keys** cause the most differences from the experts, mostly by choosing a closely related key, such as the dominant or the relative minor.
- **Its alternatives are often poor.** Of the extra readings it still offers two bars later, {}% are unexplained, which matters if a student is shown them as plausible.
- **It drops most of its alternatives within two bars.** Two quarter notes after a moment, it offers about {} readings of it; two bars later, {} on average, counting its main answer.
- **It is less accurate while listening than after the piece ends** ({}% right against {}%). Some of this is expected: the experts wrote their analyses with the whole score in front of them.
- **Two experts agree with each other more than the engine agrees with either.** On the {} pieces with two analyses, the experts give the same label for {}% of the music, and the engine matches one of them for {}%.
- **Cadences are harder than chords.** Its cadences match the experts' about {}% of the time in Mozart's sonatas and {}% in Beethoven's, counting both missed cadences and false ones.

## Compared with other systems

AugmentedNet, a neural network trained for the same task, reports exact matches with one expert on the {} test pieces. On that stricter measure the engine is right for {}% of the music, and higher than AugmentedNet on {} of the {} collections it reports.

| Collection | harmo | AugmentedNet |
|---|---:|---:|
{}

A dash means AugmentedNet reports no figure for that collection.

## How these figures are made

The expert analyses come from published collections: Bach's chorales, the piano sonatas of Mozart and Beethoven, string quartets, songs, and others. We compare the engine's label with the expert's at every thirty-second note, so a chord that lasts longer counts for more. The rules that decide what counts as written differently or defensible, and the sources behind each, are in [How we measure](docs/measures.md).

All figures on this page are produced by `harmo results`; the numbers change each time it runs, and the text is not edited by hand.
",
        row("Its main answer, after hearing the whole piece", main),
        row("Its answer at the time, before hearing what follows", now),
        row("The best of the readings it still offers two bars later", best),
        f.tune_pieces,
        f.test_pieces,
        whole(f.test_right),
        whole(f.test_unexplained),
        f.judged_places,
        whole(f.judged_wrong),
        whole(f.judged_stricter),
        whole(f.alternatives_unexplained),
        f.early_offered_word(),
        f.settled_offered_text(),
        whole(now[0]),
        whole(main[0]),
        f.agreement_pieces,
        whole(f.experts_agree),
        whole(f.engine_matches_expert),
        whole(f.cadences_mps),
        whole(f.cadences_bps),
        f.test_pieces,
        whole(f.test_exact),
        f.higher_than_published,
        f.published,
        comparison.join("\n"),
    )
}
