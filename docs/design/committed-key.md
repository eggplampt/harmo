# A committed key at the time

This records the first experiment of proposal 5 of [cognitive-review.md](cognitive-review.md) (round 30): report, at each moment, the key a listener is committed to, and change it only when another key leads it clearly. It is a report: the search and the final reading are unchanged, and `bench --compare` against the round's baseline shows +0.0 on every existing figure.

## Summary

- **The committed key changes as often as the experts' keys do, and almost never undoes a change.** On `tune` it changes 0.109 times per bar against the experts' 0.105, where the key at the time changes 0.214 times. Changes undone within four quarter notes fall from 0.098 per bar (45% of changes) to 0.006 (6%).
- **It is less often the expert's key.** Key at the time falls by 2.5 points on `tune` (95% interval −2.9 to −2.1) and 3.4 on `agreement-tune` (−4.3 to −2.6), and key eq at the time by about as much. No margin and no way of scoring a key tried here gains accuracy: holding a key against a near-tied rival delays right changes more than it prevents wrong ones.
- **Scoring a key by the sum of its hypotheses does not help.** At an equal number of changes per bar, the key scored by its best hypothesis is as accurate as the summed key or more so.
- **Recommendation:** report the committed key in RESULTS.md beside the settled changes, as the key a listener names; offer it in the viewer as the steady key line with the leading key as its rival; leave the stability check as it is.

## What the committed key is

A **moment** is a slice of the score. At each moment the bench reads the beam two quarter notes later, as the key at the time does, and groups its hypotheses by the key in which they read the moment. Each key gets a **belief**:

- **best:** the score of its best hypothesis;
- **sum at T:** T times the log of the sum of exp(score / T) over all its hypotheses, which treats the beam as a sum over every way the key could be right, as a Bayesian listener's belief in a key is (Temperley 2007, pp. 116–118). Proposal 2 of the review asks for this "belief as a sum".

The **leading key** is the key with the highest belief. The committed key is then found by walking the moments in order:

- **Opening.** At the first moment whose beam holds any key, the committed key is the leading key. A listener names a key as soon as one is heard; the alternative of waiting until a key leads clearly would leave the opening without a key.
- **Holding.** At each later moment, the committed key stays unless the leading key's belief exceeds the committed key's belief by more than the interpretive margin (1.0, `--interpretive-margin`), in which case the leading key becomes the committed key.
- **Losing every hypothesis.** If no hypothesis of the beam reads the moment in the committed key, the leading key becomes the committed key.
- **A moment without a beam** has no committed key and leaves the commitment as it was.

The reading reported with the committed key is the reading of its best hypothesis, so that key eq can be judged as it is for the key at the time.

**Causality.** The committed key at a moment depends only on the beams of that moment and of earlier ones, each read two quarter notes after its moment, so it uses no more music than the key at the time. The prefix-invariance test now lists it, under each belief, beside the key status, and passes on all of `tune` (`HARMO_PREFIX_SET=tune cargo test --release --test prefix_invariance_test`).

## Variants tried

Three variants were specified before the first run, and all three are reported: **best**, **sum at 1** and **sum at 2**, each at the interpretive margin 1.0. Afterwards the same three were run at margins 0.5 and 2.0, only to see whether the sums lie on a better trade between accuracy and steadiness than the best hypothesis does. No other form was tried.

## Results

Figures from `harmo bench --set tune --set agreement-tune --set test --compare runs/round30/base.json` at round30 (52671f7) with this change. **Key** and **key eq** are key at the time and key eq at the time, in percent of the frames the main expert labels; **changes** and **undone** are per bar; **share undone** is undone changes over all changes. Differences are the committed key less the present key at the time, with 95% intervals from resampling pieces, paired within the run.

| set | key | belief | key | key eq | changes | undone | share undone | key difference | key eq difference | changes difference |
|---|---|---|---:|---:|---:|---:|---:|---|---|---|
| tune | experts | | | | 0.105 | | | | | |
| tune | at the time | | 79.6 | 85.1 | 0.214 | 0.098 | 45% | | | |
| tune | committed | best | 77.1 | 82.5 | 0.109 | 0.006 | 6% | −2.50 [−2.91, −2.12] | −2.61 [−2.94, −2.31] | −0.105 [−0.111, −0.098] |
| tune | committed | sum at 1 | 77.7 | 83.1 | 0.133 | 0.018 | 14% | −1.92 [−2.22, −1.63] | −2.01 [−2.24, −1.79] | −0.081 [−0.086, −0.076] |
| tune | committed | sum at 2 | 78.1 | 83.5 | 0.163 | 0.046 | 28% | −1.50 [−1.77, −1.26] | −1.52 [−1.72, −1.34] | −0.052 [−0.056, −0.047] |
| agreement-tune | experts | | | | 0.100 | | | | | |
| agreement-tune | at the time | | 86.7 | 90.9 | 0.189 | 0.097 | 51% | | | |
| agreement-tune | committed | best | 83.3 | 88.2 | 0.095 | 0.009 | 10% | −3.36 [−4.34, −2.55] | −2.65 [−3.44, −1.97] | −0.094 [−0.109, −0.083] |
| agreement-tune | committed | sum at 1 | 84.2 | 88.9 | 0.113 | 0.020 | 18% | −2.51 [−3.30, −1.85] | −2.00 [−2.63, −1.47] | −0.076 [−0.090, −0.066] |
| agreement-tune | committed | sum at 2 | 84.4 | 89.1 | 0.141 | 0.050 | 35% | −2.25 [−2.98, −1.60] | −1.76 [−2.32, −1.28] | −0.048 [−0.058, −0.037] |

The settled changes of the key at the time, which pass over moments where a rival key lies within the margin, are 0.09 per bar on `tune` and 0.08 on `agreement-tune` ([RESULTS.md](../../RESULTS.md), stability). The committed key reaches about the same rate by a different route: it is one key at every moment, with no moments passed over.

### By corpus

The committed key under **best**, on the corpora of `tune`:

| corpus | experts' changes | changes: at the time → committed | undone: at the time → committed | key at the time | key difference |
|---|---:|---:|---:|---:|---|
| wir | 0.14 | 0.247 → 0.125 | 0.106 → 0.006 | 76.9 | −4.10 [−5.13, −2.98] |
| abc_dcml | 0.06 | 0.187 → 0.091 | 0.091 → 0.002 | 79.5 | −0.71 [−1.32, −0.10] |
| mps | 0.04 | 0.141 → 0.057 | 0.085 → 0.003 | 86.5 | −1.78 [−2.59, −1.02] |
| wirwtc | 0.22 | 0.341 → 0.142 | 0.188 → 0.000 | 76.2 | −7.22 [−9.98, −4.95] |
| haydnsun | 0.03 | 0.206 → 0.092 | 0.106 → 0.002 | 70.1 | +3.64 [+2.30, +5.18] |
| tavern | 0.01 | 0.098 → 0.040 | 0.058 → 0.002 | 87.9 | +1.05 [+0.29, +2.05] |
| bps | 0.09 | 0.193 → 0.094 | 0.091 → 0.003 | 76.7 | −3.15 [−4.00, −2.29] |
| early_choral | 0.30 | 0.392 → 0.237 | 0.146 → 0.025 | 76.7 | −7.16 [−8.03, −6.32] |
| openscore-liedercorpus | 0.10 | 0.196 → 0.086 | 0.104 → 0.005 | 80.1 | −3.29 [−4.77, −1.75] |
| textbooks | 0.61 | 0.555 → 0.424 | 0.038 → 0.000 | 71.8 | −5.33 [−7.67, −2.93] |

The corpora with one key for long stretches (Haydn's quartets, TAVERN's variations) gain key accuracy, because a steady key outlasts brief wrong turns there. The corpora whose experts change key often (the chorales, the textbook examples, the Well-Tempered Clavier) lose most, because the committed key follows each real change late. Keyboard-other (3 pieces) and variations-and-grounds (1 piece) are too small to read.

### The trade between accuracy and steadiness

At margins 0.5, 1 and 2, on `tune`:

| belief | margin 0.5: key, changes | margin 1: key, changes | margin 2: key, changes |
|---|---|---|---|
| best | 78.5, 0.137 | 77.1, 0.109 | 74.9, 0.089 |
| sum at 1 | 78.4, 0.160 | 77.7, 0.133 | 76.2, 0.106 |
| sum at 2 | 78.4, 0.185 | 78.1, 0.163 | 77.4, 0.133 |

Every point lies below the key at the time (79.6 at 0.214 changes per bar). At an equal rate of changes, best is as accurate as either sum or more: at about 0.135 changes, best at margin 0.5 gives 78.5 against 77.7 for sum at 1 and 77.4 for sum at 2; at about 0.107, best at margin 1 gives 77.1 against 76.2 for sum at 1. `agreement-tune` agrees (best at 0.5: 85.4 at 0.118; sum at 2 at margin 2: 83.5 at 0.115). Summing gives more weight to keys that many hypotheses hold, which changes with the beam's make-up as much as with the music, so it adds changes without adding accuracy.

## What it shows

The leading key is already the most accurate key a listener at the time could name; a committed key trades accuracy for steadiness and cannot buy both. This agrees with round 8's finding ([tonicization.md](tonicization.md)) that a change of best hypothesis moves to the expert's key 51% of the time and away from it 28%: most changes are informative, so holding against them costs more right changes than wrong ones. It also agrees with the rounds 8 to 12 trials that held a key against near-tied rivals inside the search.

As a description of a listener the committed key is better. Its rate of changes matches the experts', and it almost never turns away and back within a beat or two, which half the changes of the key at the time do. A listener holds a key once heard for many seconds (Farbood 2016), and revising costs effort (Cecchetti, Herff and Rohrmeier 2022); the committed key models that, and the key at the time does not.

## Recommendation

- **RESULTS.md: report it** (done in round 30: a table under "How often the key and the chord change"). Add the committed key under **best** at the interpretive margin to the stability section, beside the settled changes: its changes per bar, its undone changes and its key at the time. It shows what a steady listener would name and what that costs, and it is cheap: the evaluation outside the search stayed at 5% of a bench run's CPU time. Only the best belief is worth reporting; the sums were no better at any rate of changes.
- **Viewer: offer it later as the steady key line**, with the leading key drawn as the rival where it differs. A student reading along sees one key that changes when the music has clearly moved, and the moments where the engine leans elsewhere.
- **The stability check: leave it as it is.** The check reads the settled changes of the key at the time, which measure the same tendency (0.09 per bar against the committed key's 0.11) and judge the key that the accuracy figures judge. If the viewer comes to show the committed key, the check should then read the committed key's changes per bar and its distance from the experts' rate instead, since that would be the key users see; its undone changes would be a useful second figure. Until then a second steadiness figure would only duplicate the first.
- **Do not build further toward accuracy.** No variant of the commitment gains key at the time on `tune` or `agreement-tune`.

## Rebuilding the figures

```
harmo bench --set tune --set agreement-tune --compare runs/round30/base.json
harmo bench --set tune --set agreement-tune --interpretive-margin 0.5 --compare runs/round30/base.json
harmo bench --set tune --set agreement-tune --interpretive-margin 2 --compare runs/round30/base.json
```

The `committed key at the time` lines give the figures above. The code is in `src/bench/committed_key.rs` (the beliefs and the walk), `committed_key_counts.rs` and `report_committed_key.rs`.
