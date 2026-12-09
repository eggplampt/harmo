# Practical measures: how right the analysis is

Exact match against one expert treats every difference alike. This document sets out a headline that sorts the differences, the rules that decide it with their sources, and the judged samples that check those rules. The figures are in [RESULTS.md](../../RESULTS.md#how-often-it-is-right), which `harmo results` generates; the ones quoted here are those of branch `practical-measures` (from main at 93c368c) and are given to explain the measure.

Four terms are used throughout. An **expert** is the analyst whose labels a piece comes with; some pieces come with two. The **final reading** is the engine's analysis once it has heard the whole piece. The **reading at the time** is what the engine holds about a moment two quarter notes after it sounds, before the music that follows. A **frame** is a thirty-second note, the unit in which labels are compared, so every share is a share of the music's duration.

## Summary

- **Every labelled frame falls into one of four categories,** decided by the experts' labels, the notes and cited rules of labelling, never by the engine's own scores: **right**, **written differently**, **defensible**, and **unexplained**. On `tune`:

  | reading | right | written differently | defensible | unexplained |
  |---|---:|---:|---:|---:|
  | the final reading | 61.1 | 13.9 | 14.6 | 10.4 |
  | the reading at the time | 56.7 | 15.1 | 14.4 | 13.7 |
  | the best of the 3.05 readings offered | 75.9 | 10.7 | 9.3 | 4.1 |

- **Unexplained is a ceiling on what is wrong, not a count of errors.** The rules can show that a difference is one the textbooks leave open. They cannot show that a label is wrong.
- **Estimated wrong: 2.9% of the final reading's labels on `tune`** (95% interval 0.9 to 5.4), from a judged sample of 96 places. The judges were AI judges reading each place in the score as a musician would, so this is an estimate and not a measurement. The same judges were milder than this project's earlier surveys, mostly about which note is the bass; by those surveys' stricter standard the estimate is about 6%.
- **The categories hold up when judged.** Places called defensible were judged not wrong in 92% of cases, and 97% under the rules as refined since; places called written differently were judged a difference of writing in 81%. Unexplained places were judged wrong in 11% to 14%, about twice as often as defensible ones or more, and mostly not wrong.
- **Three refinements of the rules were tried on a fresh sample and all three kept,** two of them on thin evidence: a label whose key and chord both differ is unexplained; the relative key and a respelled key are defensible; another chord must fit the notes at the moment itself.
- **The engine offers several readings, and the headline shows what they add.** The best of the readings offered is right or written differently on 86.6% of `tune`, against 75.0% for the final reading. About half of the alternatives offered are unexplained, and judges called most of a small sample of defensible and unexplained alternatives wrong: the list finds the expert's reading more often, and what else it holds is often poor.
- **Two experts differ in unexplained ways too.** By the same rules the second expert is unexplained against the main expert on 3.5% of the music they share, where the engine is on 8.1%.
- **One check is on trial for the next round:** the unexplained share on `tune` must not rise. Exact match on `test` stays as it is for comparison with published systems.

## Why a new headline

The engine is scored against one expert's labels, frame by frame, and a frame counts only if key, degree, quality and inversion all match. This is the figure that published systems report, and it stays. But earlier studies that read differences one at a time found most of them not to be errors:

- [inspection.md](inspection.md): of 20 random moments where the engine differs from the expert, 3 were wrong, 6 defensible and 11 a difference of labelling practice.
- [chord-survey.md](chord-survey.md): of 24 random moments where the chord differs, 6 were wrong, 8 defensible, 8 practice and 2 a questionable expert label.
- [defensible-readings.md](defensible-readings.md): judges accept most of the engine's departures, at a rate between that of experts' readings and that of misplaced labels.

Full eq ([measures.md](../measures.md#written-differently)) already credits the differences of writing that can be proved from the labels. Everything it does not credit still reads as error. The practical verdict carries the same idea one step further, to the differences that the sources call open, and reports what is left over.

## The four categories

Each frame that an expert labels gets one verdict. Where a piece has two experts the label is judged against each, and the better verdict counts.

| category | the label | decided by |
|---|---|---|
| **Right** | is exactly an expert's label: key and Roman numeral | the labels |
| **Written differently** | names what an expert's label names, written another way | the labels, by the equivalences listed in measures.md |
| **Defensible** | differs from every expert's in a way that the sources leave open | the labels and the notes, by the rules below |
| **Unexplained** | differs in none of these ways | nothing: it is what is left |

### Written differently

These are the equivalences, each with its conditions and sources in `Credit` in `src/bench/equivalence.rs` ([measures.md](../measures.md#written-differently) summarizes them): a seventh or an inversion that the expert writes on one side of a chord and the engine on the other, an applied chord against the same chord in the key it is applied to, a tonicization against a short modulation, a change of key placed at another shared chord, V7 against viio over the same bass, a cadential six-four, and the rest. One is narrowed: another inversion of the expert's chord counts only where the bass that the label names is the lowest note sounding at the moment, since a chord's inversion is "determined only by what member of the chord is in the bass" (Kostka, Payne and Almén 2023, p. 43). Until 2026-12-09 the expert's chord in the expert's key under another numeral, such as V/iv against I, also counted here; it is now defensible ([below](#defensible)). Both changes follow a judged sample ([offered-alternatives.md](offered-alternatives.md#the-alternatives-two-bars-on-judged)).

### Defensible

A label is defensible when it names the expert's chord in the expert's key under another numeral, such as V/iv against I or II against V/V: the notes are the same, but another numeral gives the chord another function, and judges called five and a half of six such labels defensible or wrong. It is also defensible when either its key or its chord is the expert's and the other differs in one of these ways:

| | relation | when it holds | source |
|---|---|---|---|
| key | a change of key placed elsewhere | the expert is in the label's key within eight quarter notes of the moment, before or after | Kostka, Payne and Almén (2023, pp. 302–304): finding the point of modulation is "open to differing interpretations" |
| key | tonicization against modulation | within eight quarter notes, the expert applies a chord to the tonic of the label's key, or the reading applies one to the tonic of the expert's | Kostka, Payne and Almén (2023, pp. 298, 312); Temperley (2007, pp. 90–93): the line between the two is one of degree |
| key | the other mode of the same tonic | C major against C minor | Kostka, Payne and Almén (2023, p. 298) do not count a change of mode as a change of key |
| key | the relative key | C major against A minor, with the expert's chord | the two keys share a signature and so their chords; Kostka, Payne and Almén (2023, p. 105) note that minor-mode music has "a decided tendency to drift" toward its relative major. They do call a move between relative keys a modulation (p. 300), so this rule rests more on the judged sample than on the textbook |
| key | the same key spelled another way | B major against C-flat major | Kostka, Payne and Almén (2023, p. 300): "no modulation has occurred because the keynote is unchanged" |
| chord | the lowest note sounding as the bass | the expert's chord in another inversion, whose bass is the lowest note sounding at the moment or where the label's chord begins | Kostka, Payne and Almén (2023, p. 134): the bass of an arpeggiated chord is decided by "metric placement, duration, and register" |
| chord | with or without the seventh | a seventh the label adds sounds somewhere under it; one it leaves out is silent at the moment | Kostka, Payne and Almén (2023, pp. 219, 247) accept either label where the seventh takes part of the chord |
| chord | V against vii | the dominant against the leading-tone chord of the same tonic | Kostka, Payne and Almén (2023, p. 102): the two share the dominant function |
| chord | another chord that fits the notes as well | the label's root and third both sound at the moment, its chord fits the sounding notes at least as well as the expert's, both over the span that the two labels share and at the moment itself, and its bass is the lowest note sounding or the expert's bass | a count of the notes inside and outside each chord, in the manner of Pardo and Birmingham (2002); a chord is known by the notes that sound, and without its root it "might be heard" as another chord (Kostka, Payne and Almén 2023, p. 121) |

Eight quarter notes is the reach that the equivalences already use for a change of key placed elsewhere. The last chord rule is the widest and the least like a rule of labelling: it says only that the notes do not decide between the two chords. It uses the notes of the score and not the engine's own preference for a chord. Since 2026-12-09 it also asks that the label's root and third sound at the moment: judges called the chords it credited wrong at about half their places, and every place a judge called wrong was a chord whose root or third was silent ([check-changes.md](../check-changes.md)).

### Unexplained

What is left: the key or the chord differs in none of these ways, or both differ at once. A label lands here when it is wrong, and also when the two readings differ in a way that no rule above covers. The judges' reasons show what those ways are: a chord cut more finely or more coarsely than the expert cuts it, a label that is right a beat earlier or later, a change of key written a chord away with a chord in between that the two keys do not share.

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
| defensible | key: the other mode of the same tonic | 0.9 | 37.0 |
| defensible | key: the relative key, or the same key spelled another way | 0.4 | 55.4 |
| defensible | chord: the lowest note sounding as the bass | 1.7 | 50.7 |
| defensible | chord: with or without the seventh | 1.2 | 60.1 |
| defensible | chord: V against vii | 0.7 | 48.1 |
| defensible | chord: another chord that fits the notes as well | 4.4 | 45.7 |
| unexplained | key | 1.8 | 30.6 |
| unexplained | chord | 6.4 | 52.1 |
| unexplained | key and chord | 2.2 | 27.9 |

### The reading at the time

The engine models a listener, who cannot use what has not yet sounded. Some of an expert's labels can: in the first judged sample, 15 of the 96 places had a judge say that choosing the expert's label over the engine's depends on later music. The fair comparison for a listener is therefore the reading at the time. The headline takes it two quarter notes after the moment, as the other figures at the time do. `bench` and RESULTS.md also give it at other delays. On `tune`:

| reading | right | written differently | defensible | unexplained |
|---|---:|---:|---:|---:|
| as it sounds | 51.2 | 13.3 | 17.5 | 18.0 |
| 1 quarter note later | 54.9 | 14.7 | 15.0 | 15.4 |
| 2 quarter notes later | 56.7 | 15.1 | 14.4 | 13.7 |
| 4 quarter notes later | 58.8 | 14.7 | 14.3 | 12.2 |
| 8 quarter notes later | 60.1 | 14.2 | 14.5 | 11.2 |
| final reading | 61.1 | 13.9 | 14.6 | 10.4 |

### The readings offered

The engine does not give one answer. At each moment it offers up to four whole readings, key and Roman numeral together, as they stand two quarter notes after the moment: the joint list that the coverage measures use. The headline has a row for them, in which each frame takes the best category among the readings offered there: right before written differently, before defensible, before unexplained.

Offering more readings can only help that row, so two things are shown beside it:

- **How many readings are offered,** as a mean per frame: 3.05 on `tune`.
- **What the alternatives are worth.** Every reading offered after the first is counted on its own, at each frame where it is offered, by its own category. A list padded with poor readings shows as a large unexplained share.

| set | readings offered per frame | alternatives per frame | right | written differently | defensible | unexplained |
|---|---:|---:|---:|---:|---:|---:|
| test | 3.13 | 2.13 | 9.6 | 15.3 | 22.4 | 52.7 |
| tune | 3.05 | 2.05 | 9.8 | 16.0 | 21.2 | 53.1 |
| pieces with two experts | 2.95 | 1.95 | 12.2 | 18.7 | 20.4 | 48.7 |

The last four columns are shares of the alternatives. So on `tune` the list lifts right from 56.7% (the reading at the time, which is the first reading offered) to 75.9%, and about half of what it adds beside the first reading is unexplained. An alternative that is right is rare by construction: where the first reading is already the expert's, the others cannot be, unless a second expert differs.

An offered reading is judged like any other. The readings offered second at each moment are read together as one reading of the piece, and likewise the third and the fourth, so that the rules that look at a label's neighbours see the labels offered beside it. A label also counts as right or written differently wherever full eq credits it on its own, as the coverage measures count it.

A further figure for a teaching tool: where the final reading is unexplained, an expert's reading is among those offered on 43.2% of the music, and on 58.8% where the piece has two experts.

### Two experts under the same rules

On the pieces with two experts, the second expert's labels are put through the rules as if they were a reading, against the main expert's. The engine's final reading is judged against the main expert alone beside them, so that the two are measured alike:

| pieces | judged against the main expert | right | written differently | defensible | unexplained |
|---|---|---:|---:|---:|---:|
| two experts, in tune | the second expert | 82.7 | 8.4 | 5.4 | 3.5 |
| two experts, in tune | the final reading | 68.1 | 13.5 | 10.3 | 8.1 |
| TAVERN, in tune | the second expert | 87.0 | 7.2 | 3.2 | 2.6 |
| TAVERN, in tune | the final reading | 62.8 | 17.3 | 12.7 | 7.3 |

Neither expert is wrong in the sense meant here, yet 2.6% to 3.5% of their labels are unexplained against each other. That is expert data on how far the category overstates error: an unexplained share near 3% would be that of a second expert.

## The judged samples

The rules are checked against judgement, on samples that anyone can draw again. There are three: a first sample of the final reading's verdicts, the same judges on places that earlier surveys had judged, and a fresh sample that tried three refinements of the rules and looked at the offered alternatives.

**The judges.** Each place was judged by language-model judges (Fable), as an experienced musician and theory teacher would. A judge saw the piece, the measure, the expert's label and the label to judge, a screenshot of the viewer with the expert's lanes (`harmo view --expert`), and the notes on each beat as text. The viewer's marks for equivalent and differing labels were hidden, the places came in an order unrelated to their group, and nothing a judge was given named the automatic verdict. The verdicts are those of the earlier surveys: **practice** (the same hearing written another way), **defensible**, **wrong**, and **expert questionable**. The instructions are in [tools/practical/judging.txt](../../tools/practical/judging.txt) and the verdicts, with a reason for each, in [tools/practical/verdicts/](../../tools/practical/verdicts/). A place judged by two judges counts half for each verdict. The intervals are 95% Wilson intervals.

### The first sample

`harmo practical-sample --set tune --count 16 --seed 1` drew 16 moments from each of six groups of the final reading's verdicts, as the rules then stood: written differently; defensible in key, in chord, and in both; unexplained in key and in chord. A moment is a frame, so long chords are drawn in proportion to their length, as the shares count them. No piece gives more than one moment to a group. The draw depends only on the seed, the piece and the frame. The 96 places are in [tools/practical/sample.json](../../tools/practical/sample.json). Each was judged twice, by two panels that could not see each other's verdicts.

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

The two judges of a place gave the same verdict on 84 of the 96 places, and agreed on whether it was wrong on 95.

- **Written differently and defensible mean what they say.** The defensible key rules were never judged wrong, and nearly always judged a difference of writing.
- **Unexplained does not mean wrong.** Of its 32 places, the judges called 12.5 a difference of writing, 14.5 defensible and 3.5 wrong.
- **The wrong places have one thing in common:** the label names a chord for music that has ended or not yet begun, or leaves out a note that plainly sounds at the moment. A dominant held under a line that has moved to the tonic, a tonic kept while a complete applied dominant sounds, a minor dominant read from a neighbour note.

**The estimate of what is wrong.** Weighting each group's judged rates by its share of `tune` at the time:

| judged | share of the music | 95% interval |
|---|---:|---:|
| the expert's own label (not judged) | 61.1 | |
| practice | 26.0 | [22.2, 29.3] |
| defensible | 8.9 | [6.1, 12.1] |
| wrong | 2.9 | [0.9, 5.4] |
| expert questionable | 1.2 | [0.2, 2.5] |

About a third of the wrong share comes from each of the three categories then in use. `tools/practical/estimate.py` writes the estimate to `tools/practical/estimate.json`, and `harmo results` reports it from there, labelled as an estimate.

### The same judges on places judged before

The earlier surveys judged 75 moments by the same four verdicts. At 67 of them the engine's label is still the one that was judged, and one panel of the same judges judged these again, without the earlier verdicts ([tools/practical/controls.json](../../tools/practical/controls.json)). They show how these judges compare with the earlier judgement. Part of these places were chosen and not drawn, so their rates say nothing about the music as a whole.

| earlier verdict | places | practice | defensible | wrong | expert questionable |
|---|---:|---:|---:|---:|---:|
| practice | 23 | 22 | 1 | 0 | 0 |
| defensible | 20 | 6 | 12 | 0 | 2 |
| wrong | 17 | 5 | 3 | 8 | 1 |
| expert questionable | 7 | 1 | 1 | 0 | 5 |

- **The judges never called wrong what the earlier surveys accepted** (0 of 50), and gave the same verdict on 47 of the 67 places.
- **They confirmed about half of what the earlier surveys called wrong** (8 of 17). Most of the rest are about the bass: a root position against a six-four or a first inversion of the same chord, which the earlier surveys called wrong where the named bass does not sound and these judges called a difference of writing. Their instructions list "which note of an arpeggiated bass is named" as practice, which leans that way.
- **So 2.9% is the low end.** Scaled by 17 over 8, the earlier surveys' standard gives about 6%, which is also the earlier inspection's own estimate.

By the rules of the first sample, the earlier surveys called wrong 9 of the 22 control places that are unexplained and 7 of the 35 that are defensible; these judges 5 and 2. Under either judgement, unexplained places are wrong about twice as often as defensible ones or more.

### Three refinements, tried on a fresh sample

The first sample suggested three changes to the rules. Rules must not be fitted to the sample that suggested them, so each was tried on a fresh draw: `harmo practical-sample --set tune --count 16 --seed 2 --trials` draws, for each refinement taken alone, 16 moments from the frames whose category it would change. The 48 places were judged twice, blind, mixed with the offered alternatives below ([tools/practical/fresh.json](../../tools/practical/fresh.json)).

**The test, fixed before the judging.** A refinement is kept if it improves the agreement of both categories it touches. Frames moved to unexplained must be judged wrong more often than unexplained places were in the first sample (11%). Frames moved to defensible must be judged wrong less often than defensible places were (8%).

| refinement | moves | share of `tune` | judged wrong | kept |
|---|---|---:|---:|---|
| a label whose key and chord both differ defensibly is unexplained | defensible to unexplained | 2.1 | 2 of 16: 12% [3, 36] | yes, narrowly |
| the relative key and a respelled key are defensible, with the expert's chord | unexplained to defensible | 0.4 | 1 of 16: 6% [1, 28] | yes, narrowly |
| another chord must fit the notes at the moment itself, not only over the span | defensible to unexplained | 0.7 | 4.5 of 16: 28% [12, 53] | yes |

- **All three pass the test, and two pass by one place.** With 16 places, the first two results are within chance of failing. The first has the first sample on its side as well, where 3 of 16 such places were judged wrong; the second rests on this sample alone. Both are kept as the test says, and both should be looked at again when a larger sample or a musician's verdicts are available.
- **The third is the clear one,** and it is the lesson of the first sample turned into a rule: what is wrong is mostly a chord named for notes that are not sounding at the moment.
- **The effect on the headline:** on `tune`, defensible goes from 16.9% to 14.6% and unexplained from 8.1% to 10.4%. Right and written differently do not change.
- **The first sample's places under the refined rules,** for what it is worth, since it suggested them: defensible places judged not wrong 97% [85, 99] of 35, unexplained places judged wrong 14% [7, 27] of 45.

The two judges of a place gave the same verdict on 58 of the 72 fresh places and agreed on whether it was wrong on 63, less than in the first sample. The switches that leave each refinement out remain in `src/bench/practical.rs`, so that the trial draw can be repeated.

### Offered alternatives, judged

The same fresh round judged a few readings offered after the first: `harmo practical-sample --set tune --count 8 --seed 2 --alternatives` draws 8 from each category of alternative other than right, as the rules stood before the refinements. The judges were told only that the label to judge is one of the readings the engine offers.

| the alternative's category | places | practice | defensible | wrong | judged wrong |
|---|---:|---:|---:|---:|---:|
| written differently | 8 | 6.5 | 1 | 0.5 | 6% [1, 40] |
| defensible | 8 | 1 | 2 | 5 | 62% [31, 86] |
| unexplained | 8 | 0.5 | 3 | 4.5 | 56% [26, 83] |

- **An alternative that is written differently is as good as the final reading's.**
- **A defensible alternative is not.** Five of the eight were judged wrong, against one in twelve for the final reading. Most were chords that fit the notes of a span as well as the expert's but not the music: a minor dominant where the leading tone sounds, a minor tonic for a bare bass line in a major key. The refinement that asks a chord to fit at the moment was adopted after this draw and would catch some of them. With eight places the interval is wide, but it does not reach the final reading's rate.
- **So the defensible share of the alternatives overstates their worth,** and the table of alternatives is best read by its first two columns: about a quarter of the alternatives on `tune` are right or written differently.

### Limits

- **The judges are language models,** of the same family as the agent that develops the engine. [defensible-readings.md](defensible-readings.md#a-language-model-judge-in-place-of-a-teacher) sets out what that allows: their verdicts measure how tenable a label looks, they may share blind spots with the developer, and they must never decide whether a change is kept. The samples and their sheets are plain files, so a musician's verdicts can replace theirs.
- **The samples are small.** With 16 places a group, a rate of 0 of 16 still allows 19%. Only large differences between groups, or between rounds, mean anything.
- **Some places from Monteverdi's madrigals had a fault in what the judges were shown:** the score could not be drawn, and the notes in the text were listed under other measure numbers than the labels, though at the right times. Three places of the first sample and two of the fresh one are affected.
- **The estimate of what is wrong was made before the refinements.** It does not depend on them: it weights the judged rates of the groups as they were drawn, whatever those groups are called now.

## Using the measures

**As the headline.** RESULTS.md gives the four shares for the final reading, the reading at the time and the best of the readings offered, with the judges' estimate of what is wrong, under [How often it is right](../../RESULTS.md#how-often-it-is-right). The exact-match figures stay beside them.

**As a check, on trial.** One check stands beside those of [Keeping a change](../measures.md#keeping-a-change) for the next round:

- **Nothing made unexplained:** the unexplained share of the final reading on `tune` does not rise. As with the other checks, it counts as risen only when the 95% interval of its change lies entirely above zero. `bench --compare` prints the change in each share with its interval, on the line `practical verdict, 95% vs previous`.

It guards something the other checks do not: a change that gains exact matches in one place while pushing labels elsewhere out of every defensible relation. During the trial a failure is recorded with the change and does not by itself reject it. [check-changes.md](../check-changes.md) records the trial.

**What stays for comparison with published systems.** AugmentedNet and its successors report exact match on their test split: key, degree, quality, inversion, root, and all together as Roman numeral accuracy. `harmo bench --set test` gives these columns, and RESULTS.md gives the full figure beside AugmentedNet's under [Compared with other systems](../../RESULTS.md#compared-with-other-systems). No published system reports defensible alternatives, so the four shares compare the engine with experts and with itself over time, not with those systems.

**As a judged sample each round.** At the end of a round the first sample is looked at again, for drift only:

1. `harmo practical-sample --set tune --at tools/practical/sample.json` gives the engine's label and its category today at each of the 96 moments.
2. The places whose label has changed, and is not now an expert's own, are judged again in the same way: blind, by two judges, from `judging.txt`. Their verdicts replace the old ones.
3. `score.py` gives the judged rates by today's categories, and `estimate.py` the estimate of what is wrong.

A large shift in what the judges call wrong, or in how often they agree with a category, is a reason to look at the rules of the categories. It never decides whether a change is kept. The moments are fixed, so music that was right when they were drawn and has since gone wrong is not among them; when the engine has changed much, a new sample should be drawn with a new seed and judged whole.

## Reproducing this

```sh
cargo build --release
export HARMO=$PWD/target/release/harmo HARMO_DATA=data

# The figures: the tables of RESULTS.md, and the same in bench output.
target/release/harmo results
target/release/harmo bench --set tune --compare runs/BASELINE.json

# What a judge reads for a list of places: the blind list, the viewer pages, the text and the screenshots.
uv run tools/practical/places.py tools/practical/fresh.json runs/practical/fresh.json
uv run tools/chord_survey/pages.py runs/practical/fresh.json runs/practical/pages
uv run tools/practical/texts.py runs/practical/fresh.json runs/practical/work runs/practical/text
(cd viewer && node e2e/blindShots.mjs ../runs/practical/fresh.json ../runs/practical/pages ../runs/practical/shots)

# The first sample: its verdicts against the categories it was drawn by, and against today's.
uv run tools/practical/score.py tools/practical/sample.json tools/practical/verdicts/[AB]*.json
target/release/harmo practical-sample --set tune --at tools/practical/sample.json > runs/practical/today.json
uv run tools/practical/score.py runs/practical/today.json tools/practical/verdicts/[AB]*.json
uv run tools/practical/estimate.py

# The places judged in earlier surveys.
uv run tools/practical/controls.py runs/practical/controls-today.json
uv run tools/practical/score.py tools/practical/controls.json tools/practical/verdicts/C*.json

# The fresh sample: the refinements tried and the offered alternatives.
target/release/harmo practical-sample --set tune --count 16 --seed 2 --trials > runs/practical/trials.json
target/release/harmo practical-sample --set tune --count 8 --seed 2 --alternatives > runs/practical/alternatives.json
uv run tools/practical/merge.py F runs/practical/merged.json runs/practical/trials.json runs/practical/alternatives.json
uv run tools/practical/score.py tools/practical/fresh.json tools/practical/verdicts/[GH]*.json
```

The first sample was drawn at commit c2afc10 and the fresh one by the same rules, before the refinements were adopted. `--trials` still starts from those rules, so it draws the same 48 places. The draw of seed 1 under today's rules is a part of the 96 places, and the draw of alternatives differs in one place of 24, so the stored files are the record of what was judged. `controls.json` holds the categories of the rules of the first sample.

The screenshots need a browser (`HARMO_BROWSER`) and a copy of Verovio in the pages directory, as [commands.md](../commands.md#view) describes. `blindShots.mjs` hides the viewer's marks for equivalent and differing labels. Each judge is given `tools/practical/judging.txt`, a part of the list of places, and the text and screenshots of those places, and writes a list of verdicts. The first sample and the controls were judged with an earlier wording of the instructions that spoke only of the final reading.

The code is in `src/bench/practical*.rs`, with the rules in `practical_key.rs` and `practical_chord.rs` and a test for each, and the report in `src/results/markdown_practical.rs`.

## Open questions

1. **A musician's verdicts.** Everything judged here rests on language-model judges, who were milder than the earlier surveys. The sheets are ready for a musician to judge, in whole or in part.
2. **Two refinements kept by one place.** The joint rule and the relative key each passed by a single place of 16. A larger draw would settle them.
3. **Defensible alternatives.** The rules hold for the final reading and seem not to for the readings offered beside it. Whether the rule of fit at the moment closes that gap needs a new draw of alternatives.
4. **The check after its trial.** At the end of the next round: keep it, apply it to the reading at the time as well, or drop it.

## Sources

- Kostka, S., Payne, D. and Almén, B. (2023). *Tonal Harmony*, 9th ed. McGraw-Hill.
- Pardo, B. and Birmingham, W. P. (2002). Algorithms for chordal analysis. *Computer Music Journal* 26(2), 27–49.
- Temperley, D. (2007). *Music and Probability*. MIT Press.
- Nápoles López, N., Gotham, M. and Fujinaga, I. (2021). AugmentedNet: a Roman numeral analysis network with synthetic training examples and additional tonal tasks. *Proceedings of ISMIR*, 404–411.
