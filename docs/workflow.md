# Improving the engine

Work proceeds in rounds. Each round finds where the engine is weakest, compares its analysis with the experts' there, and changes the engine one step at a time.

Find faults and tune on `tune`. Use `test` only to report results at the end of a round. A fault noticed in a test piece may still be fixed, but the fix is judged on `tune`.

## 1. Survey the errors

Run `harmo diagnose --set tune --set agreement-tune`. It assigns each wrong frame on `tune` to one error kind (key, root, quality, inversion, a label the engine cannot produce, and so on) and ranks the kinds by frames lost, for each corpus.

Treat the frames where the two analysts in `agreement-tune` disagree separately:
- The top reading counts as right if it matches either analyst, and the goal is to offer both readings.
- Classify the disagreements, for example cadential six-four as I64 or V, or tonicization against modulation.
- For each class, check whether the second reading is missing from the vocabulary, ranked too low, or pushed out of the beam.

Only `agreement-tune` has two analysts, so elsewhere ambiguity and error cannot be told apart.

## 2. Compare with the experts

For the largest error kinds, read weak passages in the score beside `harmo inspect` and the rule traces from `analyze --json`. Find what the expert hears that the engine does not, and trace it to a rule, a missing rule or a weight.

## 3. Check the ground truth

A systematic offset or a wrong key in the labels can look like an engine error. Fix these in the corpus preparation, not in the engine.

`harmo labelfit` checks the labels against the notes, independently of the engine. A label's **fit** is the share of the notes' sounding time, summed over voices, that belongs to its chord tones. The command reports the fit by set and lists, ranked by frames at stake times the gain in fit:
- **Moves in time:** runs of labels that fit markedly better a beat or one to eight bars earlier or later, as when an analysis numbers a pickup as m1 or leaves out an ending.
- **Other keys:** runs of labels whose figures fit markedly better read in another key, as when an analysis names the wrong key or leaves out a change of key.
- **Meters:** analyses that place labels past the end of their bar, as when the analysis and the score disagree on the meter.

`--piece TEXT` prints the fit of each key span and measure of the matching pieces, with each measure's fit when its labels move by up to two bars, and `--measures FIRST-LAST` prints each label there beside the pitch classes that sound. Many candidates are not errors: a unison passage, a pedal or a repeated phrase can fit better elsewhere by chance, so check each against the score before correcting it. To test a correction, write the ground truth into a copy of `data/` with `uv run tools/prepare_corpus.py --data DIR` and pass `--data DIR` to `labelfit` and `bench`.

## 4. Make one change at a time

A change can be a cited rule, a vocabulary entry or a weight, or a change to how the engine searches among interpretations ([search.md](search.md)) or to the theory model, such as how the beam is pruned or what a key can be. Its size does not matter. Making one change at a time keeps each change's effect measurable, so a large change is tested as one unit. Before benching a change, write down which `diagnose` error kind it targets and about how many frames are at stake.

Keep a change only if it passes all six checks:

| check | passes when |
|---|---|
| **Accuracy** | Full on `tune` improves and its 95% interval excludes zero, or the interval of the layer measure the change targets does. A change aimed at coverage passes instead when coverage at an equal number offered improves with an interval that excludes zero, and neither full nor full eq falls |
| **No corpus harmed** | no corpus loses more than about 1 full point |
| **Coverage** | how often both readings are offered where analysts disagree does not fall: keys and chords as offered by layer, and full as offered in the joint list |
| **Mechanism** | `diagnose` shows most of the gain coming from the targeted error kind |
| **Not a convention** | where a change is kept for its full gain, full eq improves too and its 95% interval excludes zero |
| **Stability** | settled key changes per bar on `tune` move toward the analysts' rate, or do not move away from it, while the share of frames marked open does not rise by more than its gain in key now |

Record rejected and masked ideas in the commit message or the round report.

**Intervals.** `bench --compare` resamples the pieces of each set with replacement, 1000 times and paired by piece, and prints a 95% interval for every change. This includes the change in coverage for each set with two analyses.

**Coverage.**
- Judge keys and chords by layer, and full on the joint list. Keys and chords are offered on their own in coverage by layer (see [Measures](measures.md)), so a rival reading in one layer takes no offered place from the other, and the key and chord lines of `by layer` decide the check. Full coverage is read from the joint list of offered readings. The key and chord columns of the joint list are still reported, but a fall in them alone does not fail a change.
- Compare each coverage at an equal mean number offered: full at an equal mean of the joint list, and keys and chords at an equal mean offered in their own layer. On `agreement-tune`, coverage rises several points for each extra reading offered, so otherwise a change could win or lose coverage only by offering more or fewer readings. When the means differ, rerun the side that offers more with a smaller margin (`--offer-margin` for the joint list, `--key-offer-margin` or `--chord-offer-margin` for a layer) until they agree within about 0.02, or interpolate between two such reruns.
- The default margins have changed twice: commit dd0b638 lowered them from 4.0 to 1.0, 1.5, 1.0 and 1.0, and commit 0f3e9e0 raised them to 1.75, 2.5, 2.5 and 1.75 (offer, key, chord and numeral). Each change moved every coverage figure and the mean number offered, while the top reading's figures stayed the same. Coverage measured under other margins is comparable only when the new side is rerun at the margins of the time, such as `--offer-margin 4 --key-offer-margin 4 --chord-offer-margin 4 --numeral-offer-margin 4` for runs before dd0b638, or `--offer-margin 1 --key-offer-margin 1.5 --chord-offer-margin 1 --numeral-offer-margin 1` for runs between the two commits.
- Check keys and chords on their own, because a change can keep full coverage by offering more keys for the same chord while offering fewer chords, or by offering more chords in one key while offering fewer keys.
- Coverage counts as fallen only when the 95% interval of its change lies entirely below zero.
- A change that raises `offered` without raising the mean number offered also counts in its favor, as long as it passes the full checks.

**Masked changes.** full needs the key and the chord both right, so a chord-layer change shows only where the key is right, and a key-layer change only where the chord is right. Judge each change on its own layer's measure as well. A chord-layer change that clearly improves `chord` and `numeral|key` but leaves full flat is recorded as **masked** rather than rejected, and tried again once key accuracy improves.

**Conventions.** A change whose full gain disappears under the equivalents measure was teaching the engine to match a notational convention, such as where a seventh starts or how a pedal's chords are inverted, rather than to hear the music better. Reject it, however large its full gain. A change that raises full eq without raising full fixes readings the experts would accept, and counts in its favor.

**Side effects.** A gain that shows up mostly outside the targeted error kind is a side effect. Report it, but do not accept the change as a fix for that kind.

## 5. Sweep the weights

Once the rules settle, run a one-at-a-time sweep on `tune`, then combine the best settings. Turn down any gain that comes mostly from one repertoire at the expense of others.

## 6. Report on `test`

At the end of the round, regenerate `RESULTS.md` with `harmo results`.
