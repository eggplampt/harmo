# harmo

harmo is a tool for performing harmonic analysis on MusicXML files.

It is entirely *rules-based*--our working assumption is that harmonic analysis is deterministic *up to a certain point*. Those parts of a given harmonic analysis which are up to interpretation will be *explicitly marked* as such. A catalog of rules collected from reputable academic sources serves as our analysis engine's starting point. But rather than providing a single analysis of a given piece of music, we provide *multiple interpretations* acceptable within the bounds of the hard rules.

The core algorithm aims to model how a listener's understanding of musical structure develops and changes as a piece unfolds, with different readings of chords, keys, and so on shifting and competing from moment to moment. For each reading produced, we provide a trace of the rules on which it was based, complete with citations pointing to our sources. The analysis output will be able to be used in tools for music theory education, e.g. to make rich visualizations for chord analysis of arbitrary MusicXML pieces, including detailed traces of how the engine arrived at a given chord reading, details on how it compares with any competing chord readings in the same place, and even a trace of how a particular reading moved up or down in the analysis's ranking of favored readings.

## What it does

Harmonic analysis names the chords of a piece and the role each plays in its key. The usual notation is the Roman numeral: in C major, a G major chord is `V`, the chord on the fifth degree of the scale, called the dominant. The same G major chord is `I`, the tonic or home chord, in G major. A full label also says which chord note is in the bass (the inversion, as in `V6`) and whether the chord borrows its role from another key: `V/V` in C major is a D major chord acting as the dominant of G.

Experts often disagree. A passage can be heard as a brief excursion toward another key or as a real change of key, and a chord can be heard as a chord in its own right or as part of the one around it. harmo is built around that: rather than give one reading, it offers the readings that fit the music about equally well, marks the places open to interpretation, and shows for every reading the rules that support it, each citing a music theory textbook or study.


## Terms

- **Reading:** how one stretch of music is heard: a chord, the key it is heard in, and its role there, such as V⁷ in G. At each moment the engine offers several readings.
- **Interpretation so far:** a sequence of readings covering all the music heard up to a moment, with the changes of key and the cadences that follow from them. The engine holds several at once. Where a passage has just said "so far", it may say simply "interpretation".
- **Whole-piece interpretation:** an interpretation so far once the whole piece has been heard. Reports that use hindsight, such as the reading ranked first at the end, come from these.
- **Hypothesis:** the form an interpretation so far takes inside the engine's search. The word is used in the docs on how the engine works.

## How it works

The engine models a listener hearing the piece once, from beginning to end. At each moment it holds several competing **interpretations so far**, each an interpretation of all it has heard up to that moment, and as the music goes on, some gain ground and others drop away. Inside the engine, each interpretation so far is called a **hypothesis**. It divides the music heard so far into **segments**, one per chord, and gives each segment a **reading**: a chord, the key it is heard in, and its role there. So a reading always covers one stretch of music, and an interpretation so far is a whole sequence of readings.

The engine steps through the score one **slice** at a time. A slice is a stretch of music in which no note starts or stops. At each slice, the engine extends every hypothesis it holds: either the current chord goes on, or a new chord begins. **Rules** give each choice a score, for example how well the notes fit the chord, or how natural it is to move from one chord to the next. A hypothesis's score is the sum of its rules' scores. Since every hypothesis can branch at every slice, there are soon far too many to follow them all. So rather than score every possible interpretation so far, the engine searches among them step by step: after each slice, it keeps only a fixed number of the best-scoring hypotheses, called the **beam**, and drops the rest. Like a listener, a rule can't look far ahead: two quarter notes at most.

The scores put the readings in an order, but the order is not a verdict. For each moment the engine offers the readings that come close to one another, and the one that its scores happen to rank first is only one of them. Because the engine keeps several hypotheses at once, music heard later can still overturn an earlier reading, just as a listener may rehear a chord once they know where it led. So the engine reports each moment twice: the readings it offered two quarter notes after the moment, as the music was heard, and the reading ranked first once the whole piece is heard, taken from the best-scoring **whole-piece interpretation**, the interpretation so far as it stands at the end of the piece.

The engine itself makes no musical judgments. Every judgment is made by a rule, so that it shows in the reading's **trace** (the list of rules that scored it) and carries a citation. Rules work in two **layers**, following Temperley's model (2001, pp. 188–189): the **chord layer** decides where chords change and what each chord is, without knowing the key, and the **key layer** decides which key each chord is heard in and its role there.

[docs/search.md](docs/search.md) describes this search in detail.

## Quick start

```sh
uv run tools/prepare_corpus.py            # once: fetch the scores and expert analyses into data/ (about 5 minutes)
cargo build --release

./target/release/harmo analyze score.mxl          # readings, with "?" marking spans open to interpretation
./target/release/harmo analyze score.mxl --json   # full document: offered readings, traces, rank histories
./target/release/harmo view score.mxl --out page.html   # a page showing the score with its analysis, for a browser
./target/release/harmo bench --set tune --label my-change   # score the engine against expert analyses
./target/release/harmo rules                      # the rule catalog, with parameters and citations
```

## Documentation

- [docs/engine.md](docs/engine.md): how rules plug into the engine, what the engine represents, how rules are written, and where the code lives.
- [docs/search.md](docs/search.md): the search step by step, the readings it reports, and its settings with where each value came from.
- [docs/commands.md](docs/commands.md): every command, the `analyze --json` document, the page `view` writes, and what `bench` and `diagnose` print.
- [docs/measures.md](docs/measures.md): which pieces the engine is measured on, what the four verdicts on its readings mean, and the checklist by which a change is kept.
  - A few expert analyses are corrected where their labels contradict the score; the corrections are listed in `tools/prepare_corpus.py` (`KEY_CORRECTIONS`, `MEASURE_SHIFTS` and `EXCLUDED_SPANS`), and [check-changes.md](docs/check-changes.md) records changes to them.
- [docs/workflow.md](docs/workflow.md): how the engine is improved.
- **[RESULTS.md](RESULTS.md)**: how good the analysis is and where it is weak, generated by `harmo results`. Regenerate it rather than editing it by hand; `harmo bench` and `harmo diagnose` give the detailed figures.

Design records explain past decisions and the measurements behind them:
- [layered-listener.md](docs/design/layered-listener.md), [layered-search.md](docs/design/layered-search.md), [layers.md](docs/design/layers.md) and [layers-in-the-engine.md](docs/design/layers-in-the-engine.md): the layered model of the listener and how the engine builds it.
- [tonicization.md](docs/design/tonicization.md): whether a passage is heard briefly in another key without leaving the main key (tonicization) or really changes key (modulation), an ambiguity the engine reports rather than resolves.
- [cadence-layer.md](docs/design/cadence-layer.md): a layer for cadences (the chord progressions that close a phrase) that was designed and not built.
- [missed-chords.md](docs/design/missed-chords.md): why the engine misses brief chords that experts hear, and what was tested about it.
- [practical-measures.md](docs/design/practical-measures.md): the headline that sorts the music into right, written differently, defensible and unexplained by cited rules, for the reading ranked first and for the readings offered, with the judged samples that check the categories.
- [defensible-readings.md](docs/design/defensible-readings.md): how to tell a reading that a competent teacher would accept from an error where the engine differs from the expert, what the second analyses and a blind review show, and what was tested about the two-expert target.
- [ranked-low.md](docs/design/ranked-low.md): which rules keep expert readings that the search holds out of the readings offered, and why loosening them does not help (round 36); and where the offer margin's cut says nothing about a reading, so that a reading of the same chord in a key that one reading tonicizes and the other modulates to is offered whatever its gap (round 38).
- [cognitive-review.md](docs/design/cognitive-review.md): how the engine's architecture compares with what is known about how listeners hear harmony, and which changes of architecture that comparison suggests.
- [listener-memory.md](docs/design/listener-memory.md): a design for keeping what the listener remembers of the music heard so far in one place, so that rules can use it and explanations can cite it, with a plan for building it (not built yet).

## Not yet checked by people

Some figures rest on judgements made by AI models, not by musicians. RESULTS.md's estimate of how much of the music is wrong comes from a sample of places judged by AI models acting as theory teachers, and so do the checks of whether the alternatives the engine offers are any good ([practical-measures.md](docs/design/practical-measures.md#the-judged-samples)). Two such judges usually agree with each other, but nobody has yet compared their verdicts with a musician's. If a musician or theory teacher can judge some of the same places, about 15 to 20 is enough for a first comparison: the places, the instructions the models followed ([tools/practical/judging.txt](tools/practical/judging.txt)) and their verdicts are all in `tools/practical/`.

## Development

- `cargo test` runs the unit tests and an end-to-end test on `tests/fixtures/cadence.musicxml`.
- To check formatting, lints and tests on every commit, run `git config core.hooksPath .githooks`.
- CI (`.github/workflows/ci.yml`) runs the same checks, plus ruff on `tools/`.
- The page that `harmo view` writes is built from `viewer/` (TypeScript). `npm run check` there runs its lint, type check and unit tests and rebuilds the bundle in `viewer/dist/`, which is committed; see [docs/commands.md](docs/commands.md#view).
