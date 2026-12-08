# Practical measures: how right the analysis is

This is a proposal with a working prototype. It adds a report to `bench` and to [RESULTS.md](../../RESULTS.md) and changes nothing else: the engine, the existing figures and the checks that decide whether a change is kept are as they were. The figures below are those of this branch (`practical-measures`, from main at 93c368c); RESULTS.md has the current ones under [How right the analysis is in practice](../../RESULTS.md#how-right-the-analysis-is-in-practice-proposed).

Three terms are used throughout. An **expert** is the analyst whose labels a piece comes with; some pieces come with two. The **final reading** is the engine's analysis once it has heard the whole piece. The **reading at the time** is what the engine holds about a moment shortly after hearing it, before the music that follows. A **frame** is a thirty-second note, the unit in which labels are compared.

## Summary

- **The headline today is exact match, and it understates the engine.** The final reading gives the expert's exact label on 59.9% of `tune`. Earlier inspections found that most of the rest is not error, but no figure says how much.
- **The proposed headline puts every labelled frame in one of four categories,** decided by the experts' labels, the notes and cited rules of labelling, never by the engine's own scores:

  | set | right | written differently | defensible | unexplained |
  |---|---:|---:|---:|---:|
  | test | 58.0 [54.7, 61.7] | 14.7 [13.0, 16.5] | 17.4 [15.0, 19.7] | 9.9 [8.4, 11.6] |
  | tune | 61.1 [59.9, 62.3] | 13.9 [13.3, 14.5] | 16.9 [16.1, 17.7] | 8.1 [7.6, 8.6] |
  | pieces with two experts, in tune | 73.6 [72.1, 75.1] | 11.7 [10.7, 12.6] | 9.5 [8.8, 10.2] | 5.2 [4.5, 5.9] |

  Percentages of the labelled frames, with 95% intervals from resampling the pieces.
- **The fourth category is named "unexplained", not "wrong", because that is what the rules can show.** It holds the differences that no rule accounts for. It is a ceiling on what is wrong: in the judged sample, judges called 11% of its places wrong (4% to 26%) and the rest tenable. On places from earlier surveys, which were judged more strictly, 9 of 22 were wrong.
- **The first three categories hold up when judged.** Places the rules call defensible were judged not wrong in 92% of cases (80% to 97%), and places called written differently were judged a difference of writing in 81% (57% to 93%).
- **By the judges, about 3% of the music is wrong** (0.9% to 5.4%), spread over the three categories other than right. The judges were milder about the bass than the earlier surveys, whose standard would put it nearer 6%. The automatic categories do not find which 3%: what is wrong is mostly a matter of what sounds at the moment, which the rules here see only in part.
- **Two experts differ in "unexplained" ways too.** Put through the same rules, the second expert's labels are unexplained against the main expert's on 2.9% of the music they share, where the engine's are on 6.5%.
- **For a listener, the fair comparison is the reading at the time.** As the moment sounds, 14.4% of `tune` is unexplained; two quarter notes later 11.3%; eight later 8.9%; with the whole piece heard 8.1%.
- **For teaching, what matters is also whether the expert's reading is among those offered.** It is on 47% of the unexplained music, and on 59% where the piece has two experts.
- **Proposed use:** report the four shares as the headline; add one check, that the unexplained share on `tune` does not rise; keep exact match on `test` for comparison with published systems; repeat the judged sample at the end of a round. The questions for the user are at [the end](#open-questions).

## Why a new headline

The engine is scored against one expert's labels, frame by frame, and a frame counts only if key, degree, quality and inversion all match. This is the figure that published systems report, and it stays. But it treats every difference alike. Three earlier studies read differences one at a time, as a musician would:

- [inspection.md](inspection.md): of 20 random moments where the engine differs from the expert, 3 were wrong, 6 defensible and 11 a difference of labelling practice.
- [chord-survey.md](chord-survey.md): of 24 random moments where the chord differs, 6 were wrong, 8 defensible, 8 practice and 2 a questionable expert label.
- [defensible-readings.md](defensible-readings.md): judges accept most of the engine's departures, at a rate between that of experts' readings and that of misplaced labels.

Full eq ([measures.md](../measures.md#full-eq)) already credits the differences of writing that can be proved from the labels. It stops there, so everything it does not credit still reads as error. The proposal carries the same idea one step further, to the differences that the sources call open, and reports what is left over.

## The four categories

Each frame that an expert labels gets one verdict. Where a piece has two experts the label is judged against each, and the better verdict counts.

| category | the engine's label | decided by |
|---|---|---|
| **Right** | is exactly an expert's label: key and Roman numeral | the labels |
| **Written differently** | names what an expert's label names, written another way | the labels, by the equivalences of full eq, or the expert's chord in the expert's key under another numeral |
| **Defensible** | differs from every expert's in a way that the sources leave open | the labels and the notes, by the rules below |
| **Unexplained** | differs in none of these ways | nothing: it is what is left |

### Written differently

These are the equivalences of full eq, each with its conditions and sources in [measures.md](../measures.md#full-eq): a seventh or an inversion that the expert writes on one side of a chord and the engine on the other, an applied chord against the same chord in the key it is applied to, a tonicization against a short modulation, a change of key placed at another shared chord, V7 against viio over the same bass, a cadential six-four, and the rest. One relation is added: the expert's chord in the expert's key under another numeral, such as II against V/V.

### Defensible

The key and the chord are judged apart. A frame is defensible when each is either the expert's or differs in one of these ways:

| | relation | when it holds | source |
|---|---|---|---|
| key | a change of key placed elsewhere | the expert is in the engine's key within eight quarter notes of the moment, before or after | Kostka, Payne and Almén (2023, pp. 302–304): finding the point of modulation is "open to differing interpretations" |
| key | tonicization against modulation | within eight quarter notes, the expert applies a chord to the tonic of the engine's key, or the engine to the tonic of the expert's | Kostka, Payne and Almén (2023, pp. 298, 312); Temperley (2007, pp. 90–93): the line between the two is one of degree |
| key | the other mode of the same tonic | C major against C minor | Kostka, Payne and Almén (2023, p. 298) do not count a change of mode as a change of key |
| chord | the lowest note sounding as the bass | the expert's chord in another inversion, whose bass is the lowest note sounding at the moment or where the engine's chord begins | Kostka, Payne and Almén (2023, p. 134): the bass of an arpeggiated chord is decided by "metric placement, duration, and register" |
| chord | with or without the seventh | a seventh the engine adds sounds somewhere under its label; one it leaves out is silent at the moment | Kostka, Payne and Almén (2023, pp. 219, 247) accept either label where the seventh takes part of the chord |
| chord | V against vii | the dominant against the leading-tone chord of the same tonic | Kostka, Payne and Almén (2023, p. 102): the two share the dominant function |
| chord | another chord that fits the notes as well | over the span that the two labels share, the engine's chord fits the sounding notes at least as well as the expert's, and its bass is the lowest note sounding or the expert's bass | a count of the notes inside and outside each chord, in the manner of Pardo and Birmingham (2002) |

Eight quarter notes is the reach that full eq already uses for a change of key placed elsewhere. The last chord rule is the widest and the least like a rule of labelling: it says only that the notes do not decide between the two chords. It uses the notes of the score and not the engine's own preference for a chord.

### Unexplained

What is left differs in key, in chord or in both in none of these ways. The name says what the rules know. A label lands here when it is wrong, and also when the two readings differ in a way that no rule above covers. The judges' reasons show what those ways are: a relative key in modal music, an enharmonic spelling of the same key (C-flat against B), a chord cut more finely or more coarsely than the expert cuts it, and a label that is right a beat earlier or later.

## Where the music falls

On `tune`, by how each verdict was decided, with how often an expert's reading or an equivalent of it is among the readings the engine offers there:

| category | decided by | share of the music | expert's reading offered |
|---|---|---:|---:|
| right | the main expert's label | 59.9 | 99.0 |
| right | another expert's label | 1.1 | 99.2 |
| written differently | an equivalent of the main expert's label | 13.1 | 96.1 |
| written differently | an equivalent of another expert's label | 0.3 | 98.5 |
| written differently | same key and chord, another numeral | 0.4 | 56.3 |
| defensible | key: a change of key placed elsewhere | 2.9 | 65.0 |
| defensible | key: tonicization against modulation | 2.4 | 51.9 |
| defensible | key: the other mode of the same tonic | 0.9 | 37.1 |
| defensible | chord: the lowest note sounding as the bass | 1.7 | 50.6 |
| defensible | chord: with or without the seventh | 1.2 | 60.2 |
| defensible | chord: V against vii | 0.7 | 47.9 |
| defensible | chord: another chord that fits the notes as well | 4.9 | 46.2 |
| defensible | key and chord, each defensible | 2.2 | 29.2 |
| unexplained | key | 2.2 | 35.5 |
| unexplained | chord | 5.7 | 52.7 |
| unexplained | key and chord | 0.3 | 25.7 |

**The offered column is the figure for a teaching tool.** A student who is shown the few readings the engine offers sees the expert's on about half of the music where the final reading differs in a defensible or unexplained way. Over all the unexplained music it is 47.2%, and 59.5% on the pieces with two experts.

### The reading at the time

The engine models a listener, who cannot use what has not yet sounded. Some of an expert's labels can: 15 of the 96 judged places had a judge say that choosing the expert's label over the engine's depends on later music. The fair comparison for a listener is therefore the reading at the time, taken a stated time after the moment. On `tune`:

| reading | right | written differently | defensible | unexplained |
|---|---:|---:|---:|---:|
| as it sounds | 51.2 | 13.3 | 21.1 | 14.4 |
| 1 quarter note later | 54.9 | 14.7 | 17.9 | 12.5 |
| 2 quarter notes later | 56.7 | 15.1 | 16.9 | 11.3 |
| 4 quarter notes later | 58.8 | 14.7 | 16.5 | 10.0 |
| 8 quarter notes later | 60.1 | 14.2 | 16.7 | 8.9 |
| final reading | 61.1 | 13.9 | 16.9 | 8.1 |

Most of what later listening adds comes within four quarter notes. The other figures at the time in RESULTS.md use two.

### Two experts under the same rules

On the pieces with two experts, the second expert's labels are put through the rules as if they were a reading, against the main expert's. The engine's final reading is judged against the main expert alone beside them, so that the two are measured alike:

| pieces | judged against the main expert | right | written differently | defensible | unexplained |
|---|---|---:|---:|---:|---:|
| two experts, in tune | the second expert | 82.7 | 8.4 | 6.0 | 2.9 |
| two experts, in tune | the final reading | 68.1 | 13.5 | 11.9 | 6.5 |
| TAVERN, in tune | the second expert | 87.0 | 7.2 | 3.4 | 2.4 |
| TAVERN, in tune | the final reading | 62.8 | 17.3 | 14.2 | 5.8 |

Neither expert is wrong in the sense meant here, yet 2.4% to 2.9% of their labels are unexplained against each other. That is expert data on how far the category overstates error, and it agrees with the judges below: an unexplained share near 3% would be that of a second expert.

## The judged sample

The rules are checked against judgement, on a sample that anyone can draw again.

**The sample.** `harmo practical-sample --set tune --count 16 --seed 1` draws 16 moments from each of six groups of the final reading's verdicts: written differently; defensible in key, in chord, and in both; unexplained in key and in chord. A moment is a frame, so long chords are drawn in proportion to their length, as the shares count them. No piece gives more than one moment to a group. The draw depends only on the seed, the piece and the frame, so it is the same on every run until the engine's labels change. The 96 places are in [tools/practical/sample.json](../../tools/practical/sample.json).

**The judges.** Each place was judged twice, by two panels of language-model judges (Fable) that could not see each other's verdicts, as an experienced musician and theory teacher would. A judge saw the piece, the measure, the expert's label and the engine's, a screenshot of the viewer with the expert's lanes (`harmo view --expert`), and the notes on each beat as text. The viewer's marks for equivalent and differing labels were hidden, the places came in an order unrelated to their group, and nothing a judge was given named the automatic verdict. The verdicts are those of the earlier surveys: **practice** (the same hearing written another way), **defensible**, **wrong**, and **expert questionable**. The instructions are in [tools/practical/judging.txt](../../tools/practical/judging.txt) and the verdicts, with a reason for each, in [tools/practical/verdicts/](../../tools/practical/verdicts/).

**The result.** A place judged by two judges counts half for each verdict.

| automatic verdict | places | practice | defensible | wrong | expert questionable | judged wrong |
|---|---:|---:|---:|---:|---:|---:|
| written differently | 16 | 13 | 1 | 1 | 1 | 6% [1, 28] |
| defensible: key | 16 | 14.5 | 1.5 | 0 | 0 | 0% [0, 19] |
| defensible: chord | 16 | 9.5 | 5.5 | 1 | 0 | 6% [1, 28] |
| defensible: key and chord | 16 | 6.5 | 6.5 | 3 | 0 | 19% [7, 43] |
| unexplained: key | 16 | 6.5 | 7.5 | 1 | 1 | 6% [1, 28] |
| unexplained: chord | 16 | 6 | 7 | 2.5 | 0.5 | 16% [5, 40] |

| automatic category | agrees when judged | places | agreement |
|---|---|---:|---:|
| written differently | practice | 16 | 81% [57, 93] |
| defensible | not wrong | 48 | 92% [80, 97] |
| unexplained | wrong | 32 | 11% [4, 26] |

The intervals are 95% Wilson intervals. The two judges of a place gave the same verdict on 84 of the 96 places, and agreed on whether it was wrong on 95.

**What it shows.**

- **Written differently and defensible mean what they say.** The defensible key rules were never judged wrong, and nearly always judged a difference of writing. The chord rules are looser, as expected of the rule that compares fit.
- **Unexplained does not mean wrong.** Of its 32 places, the judges called 12.5 a difference of writing, 14.5 defensible and 3.5 wrong. The unexplained key places are mostly a relative key in Monteverdi's modal madrigals, or a change of key written a chord away with a chord in between that the two keys do not share.
- **The weakest group is "key and chord, each defensible":** 3 of its 16 places were judged wrong. Two defensible differences at once can add up to a different piece of music.
- **The wrong places have one thing in common:** the label names a chord for music that has ended or not yet begun, or leaves out a note that plainly sounds at the moment. A dominant held under a line that has moved to the tonic (written differently, by the equivalence for a chord the expert relabels), a tonic kept while a complete applied dominant sounds, a minor dominant read from a neighbour note. The rules here compare labels over spans and count notes over spans, so they see this only in part.

**The share of the music that judges would call wrong.** Weighting each group's judged rates by its share of `tune`:

| judged | share of the music | 95% interval |
|---|---:|---:|
| the expert's own label (not judged) | 61.1 | |
| practice | 26.0 | [22.2, 29.3] |
| defensible | 8.9 | [6.1, 12.1] |
| wrong | 2.9 | [0.9, 5.4] |
| expert questionable | 1.2 | [0.2, 2.5] |

About a third of the wrong share comes from each of the three categories. The earlier inspection estimated 6% wrong from 20 places (2% to 14%), on an earlier engine; the two agree within their intervals.

### The same judges on places judged before

The earlier surveys judged 75 moments by the same four verdicts. At 67 of them the engine's label is still the one that was judged, and one panel of the same judges judged these again, without the earlier verdicts ([tools/practical/controls.json](../../tools/practical/controls.json)). They show how this round's judges compare with the earlier judgement. Part of these places were chosen and not drawn, so their rates say nothing about the music as a whole.

| earlier verdict | places | practice | defensible | wrong | expert questionable |
|---|---:|---:|---:|---:|---:|
| practice | 23 | 22 | 1 | 0 | 0 |
| defensible | 20 | 6 | 12 | 0 | 2 |
| wrong | 17 | 5 | 3 | 8 | 1 |
| expert questionable | 7 | 1 | 1 | 0 | 5 |

- **The judges never called wrong what the earlier surveys accepted** (0 of 50), and gave the same verdict on 47 of the 67 places.
- **They confirmed about half of what the earlier surveys called wrong** (8 of 17). Most of the rest are about the bass: a root position against a six-four or a first inversion of the same chord, which the earlier surveys called wrong where the named bass does not sound and these judges called a difference of writing. Their instructions list "which note of an arpeggiated bass is named" as practice, which leans that way.
- **So the 3% above is the low end.** By the earlier surveys' stricter reading of the bass, the wrong share would be nearer twice that, which is the earlier inspection's 6%.

The same places by automatic category, under each judgement:

| automatic category | places | wrong by the earlier surveys | wrong by this round's judges |
|---|---:|---:|---:|
| written differently | 10 | 1 | 1 |
| defensible | 35 | 7 | 2 |
| unexplained | 22 | 9 | 5 |

Under either judgement, unexplained places are wrong about twice as often as defensible ones or more, and most unexplained places are still not wrong.

### Limits

- **The judges are language models,** of the same family as the agent that develops the engine. [defensible-readings.md](defensible-readings.md#a-language-model-judge-in-place-of-a-teacher) sets out what that allows: their verdicts measure how tenable a label looks, they may share blind spots with the developer, and they must never decide whether a change is kept. The sample and its sheets are plain files, so a musician's verdicts can replace theirs.
- **The sample is small.** With 16 places a group, a rate of 0 of 16 still allows 19%. Only large differences between groups, or between rounds, mean anything.
- **Three places from Monteverdi's madrigals had a fault in what the judges were shown:** the score could not be drawn, and the notes in the text were listed under other measure numbers than the labels, though at the right times. The judges had the labels and the notes by time. A fourth place had the measure number off by one.
- **The rules were not adjusted after the judging.** What the judges' reasons suggest is listed under the open questions, to be tried on a fresh seed.

## Using the measures

**As the headline.** RESULTS.md gains the four shares for `test`, `tune` and the pieces with two experts, above the tables of exact match. "Right" and "written differently" together are close to full eq against either expert, so the headline restates known figures and adds the split of the rest.

**As a check.** One check is proposed, to stand beside those of [Keeping a change](../measures.md#keeping-a-change):

- **Nothing made unexplained:** the unexplained share of the final reading on `tune` does not rise. As with the other checks, it counts as risen only when the 95% interval of its change lies entirely above zero. `bench --compare` prints the change in each share with its interval, on the line `practical verdict, 95% vs previous`.

The check asks less than the present accuracy check and guards something it does not: a change that gains exact matches in one place while pushing labels elsewhere out of every defensible relation. Two further uses are worth trying before they are made rules. A change that moves music from unexplained to defensible without gaining exact matches improves the analysis in a way no present check sees. And a change kept for its gain in "right" should not lose as much in "written differently", which is the present "not a convention" check in other words.

The shares at the time could carry the same check for changes aimed at the listener. That is left open until the delay is chosen.

**What stays for comparison with published systems.** AugmentedNet and its successors report exact match on their test split: key, degree, quality, inversion, root, and all together as Roman numeral accuracy. These are the columns of [Accuracy against one expert](../../RESULTS.md#accuracy-against-one-expert) on `test`, and they stay as they are. No published system reports defensible alternatives, so the four shares compare the engine with experts and with itself over time, not with those systems.

**As a judged sample each round.** At the end of a round, draw the sample again with the same seed, judge the places whose engine label changed, and report the table above beside the controls. It is read for large shifts only.

## Reproducing this

```sh
cargo build --release
export HARMO=$PWD/target/release/harmo HARMO_DATA=data

# The figures: the tables of RESULTS.md, and the same in bench output.
target/release/harmo results
target/release/harmo bench --set tune --compare runs/BASELINE.json

# The sample, the list a judge sees, and what a judge reads for each place.
target/release/harmo practical-sample --set tune --count 16 --seed 1 > tools/practical/sample.json
uv run tools/practical/places.py tools/practical/sample.json runs/practical/places.json
uv run tools/chord_survey/pages.py runs/practical/places.json runs/practical/pages
uv run tools/practical/texts.py runs/practical/places.json runs/practical/work runs/practical/text
(cd viewer && node e2e/blindShots.mjs ../runs/practical/places.json ../runs/practical/pages ../runs/practical/shots)

# The judges' verdicts against the automatic ones.
uv run tools/practical/score.py tools/practical/sample.json tools/practical/verdicts/[AB]*.json

# The places judged in earlier surveys.
uv run tools/practical/controls.py tools/practical/controls.json
uv run tools/practical/score.py tools/practical/controls.json tools/practical/verdicts/C*.json
```

The screenshots need a browser (`HARMO_BROWSER`) and a copy of Verovio in the pages directory, as [commands.md](../commands.md#view) describes. `blindShots.mjs` hides the viewer's marks for equivalent and differing labels. Each judge is given `tools/practical/judging.txt`, a part of the list of places, and the text and screenshots of those places, and writes a list of verdicts.

The code is in `src/bench/practical*.rs`, with the rules in `practical_key.rs` and `practical_chord.rs` and a test for each, and the report in `src/results/markdown_practical.rs`.

## Open questions

1. **The name of the fourth category.** The brief asked for "wrong". The rules can show only "unexplained", and the judges call about one such place in eight wrong. The proposal reports the unexplained share as a ceiling and the judged share (about 3%) as the estimate. Is that the headline wanted, or should the fourth column wait until rules can find what is wrong?
2. **A musician's verdicts.** The calibration rests on language-model judges. Would the user, or a musician they name, judge the 96 places, or a part of them? The sheets are ready.
3. **Narrower or wider rules.** The judging suggests three changes, none made here: count "key and chord, each defensible" as unexplained (3 of 16 judged wrong); add a relative key in which the chords are the same, and an enharmonic spelling of a key, to the defensible key relations; and ask of every defensible chord that its notes sound at the moment itself, which is where the wrong places fail. Each would be tried against a fresh seed.
4. **The delay for the listener's figure.** Two quarter notes matches the other figures at the time; four is where the curve flattens. Which should the headline carry, if any?
5. **Frames or chords.** The shares count thirty-second notes, so a long chord weighs more than a short one. That matches the other figures; a count by the expert's chords would weigh a fast harmonic rhythm more.
6. **The check.** Should "nothing made unexplained" be adopted now, tried for a round beside the present checks, or held until a musician has judged the sample?

## Sources

- Kostka, S., Payne, D. and Almén, B. (2023). *Tonal Harmony*, 9th ed. McGraw-Hill.
- Pardo, B. and Birmingham, W. P. (2002). Algorithms for chordal analysis. *Computer Music Journal* 26(2), 27–49.
- Temperley, D. (2007). *Music and Probability*. MIT Press.
- Nápoles López, N., Gotham, M. and Fujinaga, I. (2021). AugmentedNet: a Roman numeral analysis network with synthetic training examples and additional tonal tasks. *Proceedings of ISMIR*, 404–411.
