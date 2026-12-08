# Fitting the rule weights together

Round 30 tried the first experiment of proposal 2 of [cognitive-review.md](cognitive-review.md): fit all rule weights at once, offline, to the main expert's readings, and judge them on pieces the fit did not see. Rules, citations and parameters stayed as they were; only weights changed, and each kept its rule's direction. Every weight had until now been set one at a time by sweeps.

## Summary

- **A joint fit gains a little full on held-out pieces, and nothing under full eq.** Fitted by five-fold cross-fitting, so that every `tune` piece is judged by weights not fitted on it, full rises by **+0.42 [+0.19, +0.66]** and chord by +0.47 [+0.28, +0.68]. Full eq moves +0.14 [−0.10, +0.37], key eq +0.08 [−0.15, +0.31] and key +0.08 [−0.18, +0.36]. The gain is mostly in figures of a chord the expert writes another way.
- **The fit moves the same few weights in every fold.** The key profile of recent context falls by about 40% (0.5 to 0.29–0.35), the evidence for a seventh by about 30%, the preference for diatonic chords by about 25%, and the cost of ornamental dissonance rises by about 25% (2.625 to 3.0–3.5). Most other weights move by less than 10%.
- **One fit on all of `tune` fails three checks of "Keeping a change"** (in-sample, so its accuracy is an optimistic figure): full eq does not rise (not a convention), settled key changes move away from the experts' rate and the open share rises by 5 points (stability), and full coverage on the joint list falls at an equal number offered. The stability failure is largely a matter of scale: the offer and interpretive margins are fixed score gaps, and lighter key weights bring more readings inside them.
- **The one-sided confusions hardly shrink.** A minor key read as its relative major falls by 7% of its frames; first inversions read as root position and V7 read as V fall a little; V read as V7 rises by 5%.
- **Recommendation: do not adopt these weights.** A joint fit is not where the remaining errors lie; if it is pursued, it should target full eq and refit the margins with the weights.

## Method

### Two paths for each piece

A path's score is the sum, over rules, of each rule's weighted contributions along it, so the derivative of the score by a rule's weight is that rule's unweighted total. `harmo probe-fit` (see [commands.md](../commands.md#probes)) gives, for each piece, each rule's weighted total along two paths, both rescored with the rules alone as `probe-splice` does:
- the final reading's path, or another path that reads less as the expert does (below);
- a path that reads more as the expert does: the best final hypothesis of a search that adds a reward for each slice read as the main expert's whole label. This is the oracle's `full` mode, which rewards the expert's reading at every slice as round 13's `cadence-full` does near cadences.

The rescored final reading matches the search's own score to within one part in 300,000 on every piece.

**How much of the expert's reading the rules can reach.** With a reward of 100 per slice, the constrained path matches the main expert on **91.4% of the labelled frames of `tune`** (against 59.9% for the final reading), and on every frame of 305 of 975 pieces. The rest is out of reach: labels the vocabulary cannot write, segments the chord layer does not open, or paths the beam loses.

### The fit

Each weight is written as its current value times a factor, w = w₀·eᵗ, so that it keeps its sign; rules at weight 0 stay off. One step of the fit decodes a quarter of the training pieces with the weights so far, and moves each t by the difference of the rule's weighted totals along the two paths, summed over the pieces and divided by the root mean square of that difference across rules, times 0.1/√(step number). Three passes over the training pieces make 12 steps; the fitted factors are the mean over the steps (an averaged perceptron). Pieces whose expert path outscores the final reading are left out of a step, since there the search lost the path and the weights are not to blame (about one piece in eight for the hope variant below).

**The scale of the weights is held fixed.** The perceptron's loss falls as every weight shrinks together, so the first form, with a separate step size per rule in the manner of AdaGrad, only scaled every weight down by about a quarter. The fit therefore holds the compatibility rule, the notes' evidence for a chord, at its weight.

**Folds.** `uv run tools/fit_weights.py folds` deals the pieces of each `tune` corpus, ordered by a hash of their id, to five folds in turn (196, 195, 195, 195 and 195 pieces).

### Variants tried

Three variants were tried, plus the unscaled first form above, which was not judged. The first was fixed in advance; the other two were fixed after it failed on fold 5, so fold 5 was seen once before they were defined. The cross-fit over all five folds is the fair judge of the variant kept.

| variant | path that reads more as the expert | path compared with it | fold 5 full | fold 5 full eq |
|---|---|---|---:|---:|
| expert | constrained path, reward 100 per slice | final reading | −1.64 [−2.52, −0.80] | −1.54 [−2.55, −0.53] |
| **hope** | best path with reward 0.03 per slice | final reading | **+0.94 [+0.31, +1.58]** | +0.59 [−0.03, +1.27] |
| hope-fear | best path with reward 0.03 per slice | best path with cost 0.03 per slice | +0.57 [−0.10, +1.36] | +0.12 [−0.55, +0.81] |

**Why comparing with the expert's whole reading fails.** Along the fully constrained path every rule scores worse than along the final reading. It pays for each label the notes support poorly, and it changes chord more often, which every rule that charges a change charges again. So the update lowers every cost relative to compatibility, and the engine then hears more spurious changes. Even a small step that way lowers full on the training pieces: moving the weight that moves most by 18% in that direction, and the others in proportion, gives −0.25 [−0.42, −0.06], and by 5% gives no change. The rule margins are thin: on fold 1, a reward of 0.03 per slice already lifts the path from 61% to 65.5% of frames, and a reward of 1 to 89%. So the "hope" path, the best path once a small reward is added, differs from the final reading only where the expert's reading is nearly as good by the rules, which is where a weight can make a difference (a local update, as in Liang et al. 2006 and Chiang 2012). The hope-fear variant asks the expert's reading to win by a margin. Its gains are smaller, and it offers fewer readings (offered −1.73 [−2.24, −1.14] on fold 5), so it was not cross-fitted.

## Results

### Held out, by fold (variant hope)

Each fold is judged by `bench --weights` on its own pieces against a base run of the same pieces.

| fold | full | key | chord | full eq | key eq |
|---|---:|---:|---:|---:|---:|
| 1 | +0.48 [−0.09, +1.04] | +0.10 [−0.51, +0.77] | +0.73 [+0.26, +1.20] | +0.39 [−0.14, +0.89] | +0.06 [−0.43, +0.60] |
| 2 | +0.47 [+0.09, +0.85] | +0.04 [−0.42, +0.52] | +0.34 [−0.11, +0.81] | +0.18 [−0.36, +0.78] | +0.09 [−0.31, +0.51] |
| 3 | +0.42 [+0.01, +0.85] | +0.04 [−0.46, +0.52] | +0.37 [+0.03, +0.73] | −0.01 [−0.43, +0.37] | +0.10 [−0.31, +0.45] |
| 4 | −0.17 [−0.68, +0.37] | −0.38 [−0.90, +0.15] | +0.29 [−0.16, +0.74] | −0.38 [−0.86, +0.10] | −0.35 [−0.80, +0.13] |
| 5 | +0.94 [+0.31, +1.58] | +0.64 [−0.27, +1.58] | +0.68 [+0.24, +1.15] | +0.59 [−0.03, +1.27] | +0.56 [−0.30, +1.36] |
| **all five, pooled** | **+0.42 [+0.19, +0.66]** | +0.08 [−0.18, +0.36] | +0.47 [+0.28, +0.68] | +0.14 [−0.10, +0.37] | +0.08 [−0.15, +0.31] |

The pooled intervals resample the 975 pieces with replacement, paired by piece, as `bench --compare` does. Key at the time falls in every fold (−0.30 to −0.65).

### One-sided confusions

Frames of `tune` where the main expert has the first label and the final reading the second, in the same key (or, for the last pair, keys a minor third apart), from `harmo probe-runs` with each fold's weights:

| confusion | current weights | cross-fitted | reverse, current | reverse, cross-fitted |
|---|---:|---:|---:|---:|
| first inversion read as root position | 28,822 | 28,477 | 14,116 | 13,351 |
| V read as V7 | 19,759 | 20,786 | 11,778 | 10,261 |
| minor key read as its relative major | 30,534 | 28,315 | 18,842 | 18,905 |

The fit does not match each rule's expected total with its observed total, as a likelihood fit would. Most of these confusions are not on the hope path, since the rules separate the two labels by more than the small reward.

### One fit on all of `tune` (in-sample)

Fitted on all of `tune` with the hope variant, and judged on `tune` and `agreement-tune` against `runs/round30/base.json`. Both sets were used in the fit, so its accuracy is in-sample and optimistic. It gains less than the cross-fit (+0.30 against +0.42), which shows how much a fit varies with its pieces.

| check | figure | verdict |
|---|---|---|
| Accuracy | full +0.30 [+0.06, +0.53] on `tune`; +0.44 [−0.12, +0.95] on `agreement-tune` | passes, in-sample |
| No corpus harmed | worst corpus: Haydn quartets −0.6 full | passes |
| Not a convention | full eq +0.06 [−0.18, +0.30] | **fails** |
| Second expert | full eq: main −0.10, second −0.24, main less second +0.14 [−0.04, +0.35] | passes |
| Stability | settled key changes per bar −0.0044, moving away from the experts' rate by +0.0044 [+0.0029, +0.0060]; open share +4.99 [+4.75, +5.27] against key at the time −0.51 | **fails** |
| Coverage, by layer, at an equal mean offered | key −0.83 [−3.37, +1.93] at 2.05 against 2.03; chord −0.31 [−0.91, +0.32] at 2.88 against 2.86 | passes |
| Coverage, full on the joint list | −0.72 [−1.31, −0.09] at 2.94 against 2.95 | **fails** |
| Mechanism | no single error kind is targeted; the gain is spread over chord figures | not applicable |

The means were matched by rerunning the fitted weights with `--key-offer-margin 2.1` and the base with `--chord-offer-margin 2.1`.

### Fitted weights

Current weights beside the weights fitted without each fold (f1 to f5) and on all of `tune`, sorted by the largest move in any fold. A move counts as consistent when every fold moves the weight the same way by more than 2%. The all-`tune` weights are in [fitted-weights.json](fitted-weights.json), the candidate weights file.

| rule | current | f1 | f2 | f3 | f4 | f5 | all | consistent |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| key.context_profile | 0.5 | 0.310 | 0.318 | 0.345 | 0.305 | 0.293 | 0.305 | yes |
| chord.seventh_evidence | 1 | 0.950 | 0.675 | 0.684 | 0.760 | 0.643 | 0.693 | yes |
| key.signature | 0.1 | 0.090 | 0.082 | 0.073 | 0.078 | 0.070 | 0.074 | yes |
| function.diatonic_preference | 1 | 0.738 | 0.761 | 0.764 | 0.749 | 0.706 | 0.834 | yes |
| chord.completeness | 1.5 | 1.079 | 1.285 | 1.329 | 1.291 | 1.225 | 1.327 | yes |
| chord.bass_change | 0.5 | 0.438 | 0.459 | 0.451 | 0.440 | 0.367 | 0.380 | yes |
| chord.ornamental_dissonance | 2.625 | 3.388 | 3.217 | 3.282 | 3.165 | 3.529 | 2.994 | yes |
| chord.harmonic_variance | 0.1875 | 0.148 | 0.141 | 0.152 | 0.151 | 0.157 | 0.156 | yes |
| key.segment_profile | 0.25 | 0.215 | 0.232 | 0.201 | 0.221 | 0.194 | 0.209 | yes |
| chord.strong_beat | 0.5 | 0.413 | 0.441 | 0.442 | 0.412 | 0.423 | 0.435 | yes |
| function.dominant_resolution | 0.75 | 0.621 | 0.664 | 0.652 | 0.641 | 0.691 | 0.680 | yes |
| chord.seventh_sonority | 1.25 | 1.092 | 1.037 | 1.080 | 1.071 | 1.052 | 1.036 | yes |
| key.modulation | 1 | 0.907 | 0.847 | 0.862 | 0.928 | 0.913 | 0.957 | yes |
| chord.thin_texture_rhythm | 0.5 | 0.531 | 0.580 | 0.573 | 0.590 | 0.546 | 0.517 | yes |
| function.applied_resolution | 0.75 | 0.680 | 0.759 | 0.725 | 0.656 | 0.663 | 0.727 | |
| key.absent_tonic | 1 | 0.968 | 1.012 | 1.067 | 1.014 | 0.989 | 0.904 | |
| function.rare_mediant | 1 | 1.031 | 0.907 | 0.986 | 0.931 | 0.970 | 0.942 | |
| key.unconfirmed_departure | 0.5 | 0.470 | 0.482 | 0.484 | 0.480 | 0.457 | 0.454 | yes |
| key.cadential_confirmation | 0.375 | 0.345 | 0.379 | 0.355 | 0.363 | 0.369 | 0.388 | |
| function.picardy_third | 1 | 1.006 | 0.975 | 0.959 | 1.004 | 1.088 | 0.989 | |
| key.opening_tonic | 1.25 | 1.153 | 1.193 | 1.177 | 1.234 | 1.159 | 1.189 | |
| key.raised_fourth | 0.5 | 0.468 | 0.512 | 0.495 | 0.503 | 0.498 | 0.472 | |
| function.rare_seventh | 1.5 | 1.503 | 1.557 | 1.600 | 1.553 | 1.590 | 1.570 | |
| key.area_duration | 0.1875 | 0.178 | 0.176 | 0.177 | 0.179 | 0.179 | 0.177 | yes |
| key.phrase_close | 1 | 1.045 | 0.944 | 1.024 | 1.021 | 1.018 | 1.005 | |

The remaining seven scoring rules (implied harmony, the six-four, the cadential bass, the bass rivals, six-four tonicization, the delayed seventh and the augmented-sixth bass) move by less than 5% in every fold. Compatibility is held at 1.

**What the consistent moves say.** Relative to the notes' evidence for a chord, the fit trusts the key of recent context less, a sounding seventh less as a sign of a seventh chord, and the cost of an unresolved note outside the chord more. It also charges changes of chord a little less (strong beat, harmonic variance, completeness). The chord gains are spread over figures; V read as V7 grows even as the evidence for a seventh is trusted less, so the moves do not map onto single confusions.

## What this means for proposal 2

- **The sweeps sat close to a joint optimum for full eq.** A joint fit of this kind finds a direction worth about half a point of full, consistently across folds. Almost all of it is a difference of notation that full eq already credits.
- **The margins are tied to the weights.** The offer margins and the interpretive margin are score gaps chosen by calibration on the current weights. Any change of weights large enough to matter moves the open share and the coverage, as here. A fit that is to be kept must refit those margins with the weights, as the proposal's "every margin calibrated as a by-product" implies.
- **A next form, if one is wanted,** would reward on the hope path the readings that full eq credits, rather than the expert's exact label, and recalibrate the margins after the fit. The one-sided confusions do not look reachable by weights alone: in most of them the rules separate the two readings by more than any small reward can bridge.

## Reproducing this

All files are written under `runs/round30/fit/`, which is not part of the repository.

```sh
cargo build --release
uv run tools/fit_weights.py folds --out runs/round30/fit/folds
# fit without fold 5, then judge fold 5 against a base run of the same pieces
uv run tools/fit_weights.py fit --train runs/round30/fit/folds/fold1.txt ... --train runs/round30/fit/folds/fold4.txt \
    --variant hope --out runs/round30/fit/hope-not5.json
./target/release/harmo bench --set tune --pieces runs/round30/fit/folds/fold5.txt --label base-f5
cp runs/latest.json runs/round30/fit/base-f5.json
./target/release/harmo bench --set tune --pieces runs/round30/fit/folds/fold5.txt \
    --weights runs/round30/fit/hope-not5.json --compare runs/round30/fit/base-f5.json
cp runs/latest.json runs/round30/fit/hope-f5.json
# after the same for every fold, pool the five held-out runs against a base run of all of tune
uv run tools/fit_weights.py pool --base runs/round30/base.json runs/round30/fit/hope-f1.json ...
```

A fit of four folds takes about five minutes on 18 cores. Every bench at the default weights, with or without `--pieces`, gives the figures of the base run exactly.
