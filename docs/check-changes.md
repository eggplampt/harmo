# Changes to the checks and to the reference labels

Each entry records a change to the acceptance checks of [measures.md](measures.md#keeping-a-change) or to the labels that a measure scores against: when, in which round, the wording or labels before and after, the reason, and the evidence. Figures before and after a label change are given apart from any engine change.

## Order judged moment by moment (2026-12-09, approved by the user)

- **Before:** the order check compared the share of the music where an unexplained reading is listed ahead of an acceptable one (right, written differently or defensible) in the run with the change and in the run without it.
- **After:** the order is compared moment by moment with the run named by `--compare`. A moment counts against the change where the earlier run offered an acceptable reading and the new run lists an unexplained reading ahead of an acceptable one: an acceptable reading pushed behind an unexplained one, an unexplained reading inserted ahead of it, or a new first reading that is unexplained. It counts for the change in the same way with the runs swapped. A moment where only the new run offers anything acceptable does not count against the change, and a moment where neither run does counts neither way. `bench` prints the two shares and the change with its 95% interval, from the same paired resampling of pieces as the other figures. The unpaired share stays in `bench --detail`. Each run now records, for each piece, whether each moment offers an acceptable reading and whether one is listed behind an unexplained reading; against an older run without this record `bench` gives the unpaired share, with a note.
- **Reason:** round 35 ([layered-search.md](design/layered-search.md)) found that most of the rise in the unpaired share under a change is a gain. With near-copies and a beam of 120 on `tune`, 1.33% of the music became misordered because an acceptable reading was now offered behind an unexplained first reading that had been offered alone, 0.78% because an unexplained reading was listed between the first and an acceptable one, and 0.18% because the first reading changed, while 0.46% was put in order. Where nothing acceptable was offered before, an acceptable reading offered behind a poor one is better, and figure 1 counts it so; the old check counted it as worse.
- **Evidence:** the same change (`--near-copies 1 --beam 120 --chord-hypotheses 60`) against the default engine on `tune`: the unpaired share rises by +1.8 [+1.7, +2.0] points, the paired figure by +0.6 [+0.5, +0.7]. Of the music that becomes misordered, 1.34% is acceptable readings gained where none were offered, which no longer counts; 0.37% is an acceptable reading pushed behind an unexplained one already offered, 0.39% an unexplained reading not offered before inserted ahead of an acceptable one, and 0.19% a new first reading. 0.33% is put in order with an acceptable reading still offered, and 0.13% leaves the misordered list by losing every acceptable reading, which counts neither way. These agree with round 35's split. The default engine's figures are unchanged, and the default engine against itself gives 0.0 [0.0, 0.0].

## Extra readings earned two to one, key changes dropped, chord fit narrowed (2026-12-09, approved by the user)

Three changes, made together.

**1. A change may offer more readings if it earns them.**

- **Before:** figure 2 of [Keeping a change](measures.md#keeping-a-change) asked for no more readings offered on average than before, and figure 4 called a layer worse whenever its unexplained alternatives per moment rose.
- **After:** a change may offer more readings, or more alternatives in one layer, if per moment the acceptable alternatives it adds (right, written differently or defensible) are at least twice the unexplained ones it adds. `bench --compare` prints one figure each for whole readings, the key alone and the chord alone: the change in acceptable alternatives per moment less twice the change in unexplained alternatives per moment, with its 95% interval from the same paired resampling of pieces as the other figures. The rule is met when that interval does not lie entirely below zero. A change that offers fewer readings, or as many, is judged by figures 2 and 4 as before. The order check is unchanged.
- **Reason:** keeping several genuine readings alive is what the engine is for, and the old wording rejected every change that did so, however good the readings it added. Round 34 ([layered-search.md](design/layered-search.md)) was rejected this way. Two to one asks that most of what is added be acceptable, while allowing some unexplained readings to come with them.

**2. Key changes per bar leave the checklist.**

- **Before:** "Must not get worse" asked that the settled key change about as often per bar as the experts' key.
- **After:** the figure is no longer a check, and `bench` prints it only with `--detail`.
- **Reason:** it is measured on the reading ranked first, and the checks judge the set of readings offered. A figure of one reading taken on its own decides nothing elsewhere in the checklist.

**3. Chord fit is narrowed.**

- **Before:** another chord was defensible when it fitted the sounding notes at least as well as the expert's, over the span the two labels share and at the moment itself, over a bass that is the lowest note sounding or the expert's.
- **After:** it is defensible only where the label's root and third both sound at the moment as well. Elsewhere the other rules decide, so the label is usually unexplained. The rule applies to every reading judged, whatever its rank.
- **Reason:** a chord is known by the notes that sound; Kostka, Payne and Almén note that when an incomplete chord leaves out its root, "the resulting sonority might be heard not as an inverted triad but as a root-position triad" (2023, p. 121). Over two judged draws of alternatives offered two bars on ([offered-alternatives.md](design/offered-alternatives.md#chord-fit-and-the-relative-key-drawn-again)), chord fit was judged wrong at 8.5 of 18 places, 47% [27, 69]. Every place a judge called wrong was a chord whose root or third was silent, and the narrower form keeps only the two places where both sound.
- **Evidence:** `bench --set tune --set agreement-tune` before and after, on the same engine. Only the defensible and unexplained groups move. On `tune`, in percent of the music:

| figure | defensible | unexplained |
|---|---|---|
| best offered | 13.5 → 11.5 | 8.0 → 10.0 |
| alternatives, share of all alternatives | 27.6 → 23.9 | 39.7 → 43.4 |
| best offered, chord alone | 9.7 → 7.2 | 5.3 → 7.8 |
| alternatives per moment, chord alone | 0.070 → 0.046 | 0.105 → 0.130 |
| the reading ranked first, two bars on | 15.5 → 13.4 | 11.5 → 13.5 |
| the reading after the whole piece | 15.5 → 13.3 | 10.6 → 12.8 |
| the reading at the time | 15.4 → 13.4 | 14.2 → 16.1 |
| the second expert, judged against the first | 5.5 → 4.6 | 3.2 → 4.1 |

  Right, written differently, both views offered, the number of readings offered and every figure of the key alone are unchanged. On `agreement-tune` the best offered moves 1.4 points from defensible to unexplained, and the alternatives 4.0 points. The order check moves −0.1 [−0.1, 0.0] on `tune` and 0.0 [−0.1, +0.1] on `agreement-tune`. The new figure of change 1 moves −0.045 [−0.050, −0.040] for whole readings and −0.074 [−0.082, −0.065] for the chord alone on `tune`, as it should when alternatives move from acceptable to unexplained.

## Another inversion and another numeral judged more strictly (2026-12-09, approved by the user)

- **Before:** in the practical verdicts, another inversion of the expert's chord counted as written differently wherever the inversion equivalence credited it, and so did the expert's chord in the expert's key under another numeral, such as V/iv against I.
- **After:** another inversion counts as written differently only where the bass that the label names is the lowest note sounding at the moment; elsewhere the other rules decide, so the label may still be defensible or unexplained. The expert's chord in the expert's key under another numeral is defensible. Both rules apply to every reading judged, the reading ranked first included. Full or written differently (`full eq`) and the agreement figures are unchanged.
- **Reason:** a judged sample of the alternatives offered two bars on ([offered-alternatives.md](design/offered-alternatives.md#the-alternatives-two-bars-on-judged)) found these two the most lenient rules of the group written differently, each judged wrong at 2.5 of 6 places. Another inversion was judged wrong where the bass it names does not sound, as root-position I where the bass holds the third; a chord's inversion is "determined only by what member of the chord is in the bass" (Kostka, Payne and Almén 2023, p. 43). The same chord under another numeral was judged practice at half a place of 6: another numeral names another function.
- **Evidence:** `bench --set tune --set agreement-tune` before and after, on the same engine. On `tune`, in percent of the music:

| figure | written differently | defensible | unexplained |
|---|---|---|---|
| best offered | 13.2 → 12.0 | 12.7 → 13.5 | 7.6 → 8.0 |
| alternatives, share of all alternatives | 18.3 → 16.2 | 26.6 → 27.6 | 38.7 → 39.7 |
| alternatives per moment | 0.072 → 0.064 | 0.105 → 0.109 | 0.153 → 0.157 |
| the reading ranked first, two bars on | 14.2 → 12.8 | 14.6 → 15.5 | 11.0 → 11.5 |
| the reading after the whole piece | 13.8 → 12.6 | 14.7 → 15.5 | 10.2 → 10.6 |
| the reading at the time | 15.1 → 13.6 | 14.5 → 15.4 | 13.6 → 14.2 |
| the second expert, judged against the first | 7.8 → 6.7 | 4.4 → 5.5 | 3.1 → 3.2 |

  Right does not move, nor does any figure of the key alone. The order check moves +0.1 [+0.1, +0.2] on `tune` and +0.1 [0.0, +0.2] on `agreement-tune`, since some readings listed first are now unexplained where a reading listed after them is still right, written differently or defensible. On `agreement-tune` the best offered moves −1.0, +0.5 and +0.5 points.

## Key-alone and chord-alone alternatives counted per moment (2026-12-09, round 31)

- **Before:** figure 4 of [Keeping a change](measures.md#keeping-a-change) judged the alternatives of the key alone and of the chord alone by their shares: right, written differently, defensible and unexplained, as shares of all alternatives.
- **After:** those alternatives are judged by the number of unexplained alternatives per moment. A layer is worse when that number rises with its interval above zero. The shares are still printed, and the whole-reading alternatives of figure 2 are still judged as shares. In the collections check, the same figures are judged per moment, with about 0.01 unexplained alternatives per moment in place of one point.
- **Reason:** a change that leaves out whole readings changes the shares of the alternatives that remain even where no layer gets worse. Offer filter form 5 leaves out readings whose key is right and whose chord is wrong. The key-alone share of right among the alternatives then falls and the unexplained share rises, though no alternative with a wrong key is added. Against round 31 with the filter off (`runs/round31/rescore/f5.txt` and `base0.txt`), the key-alone shares moved right −4.2 [−4.7, −3.7] and unexplained +1.0 [+0.8, +1.2], and the Textbooks collection lost 21 points of right. Yet readings offered fell from 1.45 to 1.40 per moment, and the key-alone unexplained alternatives per moment stayed about the same: 0.45 alternatives per moment × 8.9% before, 0.40 × 9.9% after, about 0.040 both times. The shares measured what was left out, not what was added. The decision was taken by the round's coordinator under the user's permission to loosen a check where it makes sense.
- **Evidence:** `bench` prints the alternatives per moment under each layer's shares. For form 5 against the filter off, on `tune`, the key-alone unexplained alternatives per moment move +0.0002 [−0.0006, +0.0010]; on `agreement-tune` they move +0.0017 [+0.0007, +0.0030], so form 5 still fails there ([offered-alternatives.md](design/offered-alternatives.md#under-the-new-checks)).

## The checks judge the readings offered (2026-12-09, approved by the user)

The checks that decide whether a change is kept were replaced. Before, a change had to raise the final reading's exact agreement with one expert ("full" on `tune`), with coverage, mechanism, second-expert, convention and stability checks beside it. Now a change is judged on the set of readings the engine offers, by the four groups of the practical measures: whether a good reading is offered, how good the alternatives are, whether both experts' views are offered where they disagree, and the same for the key alone and the chord alone. The order of the list, the collections, the rate of key changes and the cause of a gain must not get worse. The final reading's exact agreement with one expert, the answer at the time and the first choice on its own no longer decide anything; `bench --detail` still prints them.

Why: the engine offers several readings, and the project holds that more than one reading can be right. A check that rewards matching one expert with one answer tunes the engine toward one expert's taste, and it cannot see a change that only improves the alternatives.

The readings offered are judged two bars after each moment instead of two quarter notes. By then the engine has mostly settled: it offers 1.45 readings on average on `tune` instead of 3.05, and the best of them is right for 66.5% of the music instead of 75.9%. The fall is the engine settling, not a change to it: the alternatives it offers briefly are dropped within two bars. The trial check "Nothing made unexplained" is retired; its figure is part of the new checks.

## Wording only: "full eq" becomes "full or written differently" (2026-12-08, after round 29)

- **Before:** the checks of [Keeping a change](measures.md#keeping-a-change) named the measure that counts notational equivalents as right "full eq", and the key measure with the same allowance "key eq".
- **After:** the checks call them "full or written differently" and "key or written differently", the terms RESULTS.md uses for these labels. `bench` output and the run's JSON keep the names `full eq` and `key eq`, and the checks name them in brackets where they read them.
- **Reason:** RESULTS.md was restructured around the four categories (right, written differently, defensible, unexplained), and the old names were left undefined for a reader who has not used `bench`.
- **Evidence:** none needed. No check, threshold or measured figure changes.

## A trial check: nothing made unexplained (2026-12-08, after round 30)

- **Before:** no check looked at how a label that differs from the expert's stands against the expert's.
- **After:** one check is added to [Keeping a change](measures.md#keeping-a-change), on trial for the next round, beside the others: the unexplained share of the final reading on `tune` must not rise, that is, the 95% interval of its change must not lie entirely above zero. During the trial a failure is recorded with the change and does not by itself reject it. At the end of the round the check is kept, changed or dropped on what it caught.
- **Reason:** the practical verdicts ([measures.md](measures.md#practical-verdicts)) sort the labels that differ from the expert's into those written differently, those defensible by a cited rule, and those that no rule accounts for. A change can gain exact matches in one place while pushing labels elsewhere out of every defensible relation, and no other check sees that.
- **Evidence:** on `tune` the unexplained share is 8.1% (95% interval 7.6 to 8.6). Judges called unexplained places wrong about twice as often as defensible ones or more, on a judged sample and on places from earlier surveys, though most unexplained places are not wrong. [practical-measures.md](design/practical-measures.md) gives the rules, the samples and their limits.

## The chords offered by layer, and their margin (2026-12-08, round 30)

The checks themselves are unchanged. What the coverage check counts as a chord offered changed, and so did the margin that decides how many chords are offered.
- **Before:** the chords offered at a moment were those of the hypotheses within 2.5 of the best, at most four.
- **After:** they also include the figure heard at the beat inside the leading hypothesis's harmony: the same root and quality, with the lowest chord tone at the beat's onset as its bass and a seventh if one sounds in the beat. The margin is 2.0.
- **Reason:** where the experts hear the same harmony with another bass or seventh, the beam rarely holds the second figure, so both experts' chords were offered on only 24.7% of such frames. The margin was narrowed so that the mean number of chords offered stays where it was, as the coverage check compares at an equal mean offered. The 2.5 had been calibrated so that a chord beyond it is an expert's less than one time in fifty; at 2.0 the offers are tighter than that calibration asked.
- **Evidence:** on `agreement-tune`, chords both offered 33.2% at 3.018 chords per frame before, 38.0% at 3.031 after: +4.86 (+3.82 to +6.30). Widening the margin with no figure added reaches 3.249 chords per frame for +1.22 (+0.81 to +1.68). The final reading, keys offered and the joint list are unchanged. [figures.md](design/figures.md#offering-the-figure-heard-at-the-beat) gives the rest.

## Cadences and phrase endings heard at the moment (2026-12-08, after round 28)

Two readers that report what the listener hears at each moment used music not yet heard. The prefix-invariance test ([engine.md](engine.md#keeping-the-readers-after-the-search-causal)) found the second; the first was reported from round 28. Both are fixed on branch `causal-guard`, and only the "now" figures of cadence detection and phrase endings move.

- **Cadences heard at the moment.**
  - **Before:** `cadence.goal_of_passage` was applied to the whole list of cadences heard at each moment, so a cadence that a stronger one replaced within two bars dropped out, although the listener had heard it as a cadence until the later one sounded.
  - **After:** a cadence counts if `cadence.goal_of_passage` keeps it when it is heard, from the cadences heard by then. A cadence later replaced therefore still counts, and so does the one that replaces it.
- **Phrase endings heard at the moment and held after each slice.**
  - **Before:** a fermata counted toward an ending as soon as the ending was judged, two quarter notes after its onset, even when the note or rest under the fermata went on longer, by up to 18 quarter notes in the lieder. Where two fermatas followed one melody note, the later one replaced the earlier. The end of the piece counted toward the last ending before the music had ended.
  - **After:** a fermata counts once it has ended, the first of two fermatas is kept, and the end of the piece counts once the music has ended. An ending heard at the moment is judged two quarter notes after its onset and, if it was not heard then, again once its fermata or the piece has ended.
- **Evidence:** against round 28's head (ce63d09) on `tune`, every accuracy and offer figure is unchanged, and so are the final reading's cadences and phrase endings. The figures of the reading at the time, before and after, with the change and its 95% interval:

| corpus | measure | before | after | change [95%] |
| --- | --- | --- | --- | --- |
| MPS | now cadences, any type | P 63.2, R 58.5, F1 60.8 (901 found) | P 62.8, R 58.8, F1 60.8 (911) | F1 −0.00 [−0.40, +0.36]; P −0.36 [−1.18, +0.07]; R +0.31 [+0.00, +0.77] |
| MPS | now IAC | F1 24.0 (196 found) | F1 25.4 (206) | F1 +1.34 [−1.03, +4.59]; R +4.84 [+0.00, +14.52] |
| MPS | now phrase endings | F1 53.2 | F1 52.9 | F1 −0.26 [−0.55, −0.05]; P −0.43 [−0.95, −0.08] |
| BPS | now cadences, any type | F1 48.6 (219 found) | F1 48.4 (221) | F1 −0.20 [−0.68, +0.00]; P −0.48 [−1.88, +0.00] |
| BPS | now DC | F1 28.6 (4 found) | F1 22.2 (6) | F1 −6.35 [−26.67, +0.00] |
| Bach chorales | now cadences, any type | P 78.6, R 52.0, F1 62.6 (1,431 found) | P 75.7, R 52.3, F1 61.9 (1,495) | F1 −0.71 [−1.04, −0.41]; P −2.90 [−3.71, −2.19]; R +0.32 [+0.09, +0.60] |
| Bach chorales | now phrase endings | P 84.0, F1 91.0 (2,554 found) | P 82.2, F1 89.9 (2,610) | F1 −1.07 [−1.33, −0.82]; P −1.80 [−2.25, −1.39] |
| Bach chorales | now phrase endings, fermatas not weighed | | | F1 −0.79 [−1.09, −0.49]; P −2.46 [−3.14, −1.86]; R +0.23 [+0.00, +0.51] |
| TAVERN | now cadences, any type | F1 47.3 (968 found) | F1 47.3 (974) | F1 −0.04 [−0.22, +0.19] |
| TAVERN | now phrase endings | F1 46.5 | F1 46.5 | F1 +0.06 [−0.13, +0.29]; R +0.21 [+0.00, +0.54] |

The cadences added are those that a stronger cadence replaces within two bars, which the labels mostly do not mark, so precision falls and recall rises a little. The phrase endings follow the cadences they are given, so their change mixes both fixes. The cost is accepted: a reading held at a moment may not depend on what follows it.

## Cadence and phrase-ending labels (2026-12-08, round 28)

The cadence survey ([cadence-survey.md](design/cadence-survey.md)) reported 46 of 1,141 typed cadence labels in MPS and BPS on a chord that cannot end the cadence, and 48 false detections on the last chord of a Bach chorale, where the corpus had no phrase ending. Each was traced to the source data or to how `tools/prepare_corpus_cadences.py` reads it, on `tune` only.

### What the survey's count measured

The survey compared each label with the chord of the piece's benchmark analysis. In BPS that analysis is not the one that carries the labels: the labels come from DCML's table and the chords from the BPS functional-harmony analysis, which often reads the same chord in another key (an HC on A: V that BPS calls E: I) or places it half a beat away. Against the labels' own numerals, 42 of 1,216 typed labels on `tune` do not fit their type. Twenty-eight of those are a cadence in a tonicized key on the right chord (a PAC on I/V, an HC on V/vi or on the I of a local key that is the home key's dominant). Of the other 14, twelve lie in K. 310/ii and K. 570/iii and two in Beethoven's Op. 2 No. 2/i. Reading those two Mozart movements whole found three more labels on the wrong chord (an EC on a six-four, a PAC on I6, an HC on V6).

### Labels in first and second endings (reading)

- **Before:** a DCML label was placed by measure number and onset alone. DCML numbers both endings of a repeat with the same measure number, so a label of the second ending landed on the first ending's harmony, and the second ending lost its label.
- **After:** a label in an ending (DCML's `volta` column) goes to the analysis's bar of that ending (`m12a`, `m12b`) where the analysis has one. In the Rust loaders, a label that lands twice at one time counts once: BPS scores write some repeated endings only once, so both endings fall on one bar.
- **Evidence:** the change adds 11 PACs and 10 phrase endings of second endings in MPS (K. 283/ii, K. 310/iii, K. 331/i, ii and iii, K. 333/ii, K. 533/iii, K. 570/ii) and 2 of each in BPS (Op. 2 No. 3/i, Op. 10 No. 2/i), each on the tonic that ends its ending. No other label moves, and on the published data the change in the Rust loaders alone leaves every figure as it was.

### Chorale phrase endings at the last chord and at repeat signs (reading)

- **Before:** a chorale phrase ended only where the analysis writes `||` after a chord.
- **After:** in an analysis that marks its phrases, the chord before a repeat sign `:||` and the last chord also end phrases.
- **Reason:** the chorales' phrase endings are their fermatas (Burstein 2014, p. 122; Schultz et al. 2018, p. 69, take a phrase ending wherever all voices reach a fermata). All 368 `tune` chorales end under a fermata; 274 analyses mark that chord with `||` and 94 leave it unmarked. Where a fermata closes a repeated section, the analysts write `:||` in place of `||`: of the 192 fermatas at a repeat's end, 3 carried a label exactly and 178 had none within four quarter notes.
- **Evidence:** compared with the soprano's fermatas in the scores, labels at a fermata rise from 1,890 to 2,103 of 2,331, fermatas with no label within four quarter notes fall from 305 to 89 (none at the last chord), and no new label falls away from a fermata (two labels, as before, lie more than two quarter notes from one). The second analysis of the chorales (BCMH), which marks no phrases, stays without labels.
- **Left alone:** 57 fermatas at a repeat's end that the analysis marks neither way, and 108 labels one or two quarter notes before their fermata, where the analysis writes one harmony for the whole bar and the fermata chord repeats it. These need a judgment per place.

### Labels on the wrong chord (corrections in `CADENCE_CORRECTIONS`)

In K. 310/ii and K. 570/iii, DCML's annotators write the cadence label on a chord of the cadential progression, in 14 of 15 cases exactly one bar before the arrival, while their own phrase ending (`}`) sits on the arrival. The music confirms the arrival in each case. Caplin defines the arrival of an authentic cadence as its final tonic in root position (2024, pp. 13, 56, 60), of a half cadence as the root-position dominant at the moment of arrival, which a cadential six-four may embellish (pp. 23, 56), of a deceptive cadence as the harmony replacing that tonic (p. 23), and places an evaded cadence on the initiating harmony, most often I6, that stands in place of the tonic (pp. 169–170). A half cadence is moved to the dominant after its six-four, as the same annotators place it in K. 310/ii mm. 4 and 14.

| Piece | Before | After | The music |
| --- | --- | --- | --- |
| K. 310/ii | m34 EC on V(64) | m35 on I6 | V7 → I6 over E in the bass, then the cadence restarts |
| K. 310/ii | m36 PAC on ii6 | m37 on i | ii6–V(64)–V7 → C in the bass and C5 in the melody |
| K. 310/ii | m42 HC on Ger6 | m43 on V | the German sixth resolves to A–C♯ over A |
| K. 310/ii | m50 HC on I | m51 beat 1½ on V | V(64) over C, then C–E–G |
| K. 310/ii | m56 HC on ii7 | m57 beat 2 on V | as above |
| K. 310/ii | m60 PAC on I6 | m61 on I | I6–IV–V(64)–V → F in the bass |
| K. 310/ii | m66 HC on ii6 | m67 beat 2 on V | as above |
| K. 310/ii | m83 PAC on viio7/V | m84 on I | V7 → F–A–F |
| K. 570/iii | m47 PAC on II | m48 beat 3 on I | V with 4–3 → B♭ in both hands |
| K. 570/iii | m51 HC on E♭: I | m52 on V | the bass falls chromatically to B♭ under viio7/V–V |
| K. 570/iii | m55 PAC on II | m56 beat 3 on I | as m48, in E♭ |
| K. 570/iii | m65 HC on V6 | m66 beat 4 on V | ii6–V(64)–V; mm. 68–70 restate mm. 64–66 and close with the PAC of m70 |
| K. 570/iii | m69 PAC on ii6 | m70 beat 3 on I | V(64)–V7 → I |
| K. 570/iii | m77 DC on I64 | m78 beat 4 on vi | V–viio7/vi → G minor |
| K. 570/iii | m84 PAC on V7 | m85 on I | V7 → B♭ in the bass |
| Op. 2 No. 2/i | m113 PAC of the first ending, on I6 | removed | the BPS score has no first ending, and When in Rome merges it into m113; the second ending's PAC (m114) stays |

### Labels left alone

- **K. 310/ii m52 HC** (on V, within the standing on the dominant), **m76 and m79 EC** (on a I over a rising bass and on I6; Caplin allows either as the initiating harmony, pp. 170, 173), and **K. 570/iii m42 PAC** (a beat after the arrival with suspensions): each sits on a chord that can carry its type. The phrase endings at K. 310/ii mm. 77 and 80, which close the repetitions after those evaded cadences, have no cadence label; adding one would be a new judgment, not a correction.
- **Op. 2 No. 2/i mm. 75 and 294, HC on viio65:** the dominant arrives as a diminished seventh over F♯ that is held for nine bars; no root-position V follows except a passing one before I6. By Caplin's definition this is not a half cadence (p. 23), but the label sits where the same annotators end the phrase, so it records their reading of a dominant arrival, not a slip. It is left as published.
- **Cadences in a tonicized key** (27 on `tune`), such as a PAC on I/V or an HC on the I of the local key that is the home key's dominant (K. 281/i m16, K. 281/ii mm. 21 and 23): the chord is right for the cadence in the key it confirms.

### Figures before and after

Round 28's head (ec42ee1) scored on the published labels (`runs/round28/base3.json`) and on the corrected ones (`runs/round28/cadence-labels.json`), F1 of the final reading on `tune`, with the change's 95% interval. Every harmonic figure is unchanged.

| Corpus | Figure | Before | After | Change |
| --- | --- | ---: | ---: | --- |
| MPS | PAC | 71.4 | 71.9 | +0.47 [−0.94, +2.40] |
| MPS | HC | 51.5 | 52.4 | +0.92 [+0.00, +2.48] |
| MPS | any type | 61.7 | 62.3 | +0.58 [−0.36, +2.00] |
| MPS | phrase endings | 56.2 | 55.9 | −0.27 [−0.52, −0.08] |
| BPS | any type | 51.5 | 51.7 | +0.11 [+0.00, +0.30] |
| BPS | phrase endings | 45.5 | 45.5 | +0.00 |
| Bach chorales | any type | 55.8 | 57.7 | +1.85 [+0.97, +2.80] |
| Bach chorales | phrase endings | 88.5 | 93.7 | +5.22 [+4.55, +5.92] |
| Bach chorales | phrase endings, fermatas not weighed | 60.2 | 64.0 | +3.84 [+2.93, +4.74] |
| TAVERN | any type, phrase endings | | | +0.00 |

The fall in MPS phrase endings comes from the ten endings of second endings that the reader now has to find and mostly does not. The chorales gain because the final chord, where the reader and the detector already placed an ending, now has its label.
