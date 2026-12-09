# Offered alternatives: chords the music has not sounded

Round 31 looked at why the readings offered beside the first are so often poor, and tried changing which of them are offered. The search, the final reading and the reading at the time are unchanged. Figures are on `tune` against round 31's baseline (`runs/round31/base.json`) unless named otherwise, with 95% intervals from `bench --compare`.

## Summary

- **Most alternatives were wrong.** Judges called an estimated 62% of the readings offered after the first wrong, about 1.27 per labelled frame (a blind sample of 36 alternatives, two judges each). Alternatives the rules call unexplained were judged wrong 96% of the time, against 11–14% for the final reading's unexplained labels.
- **The largest single cause is a seventh chord whose seventh has not sounded.** Such alternatives make up 0.32 per frame, 90% of them unexplained and none right. The engine's chord-fit rule averages over the notes that do sound, so a chord member that never sounds costs nothing, and such a chord scores about as well as the chord that the notes spell.
- **Leaving them out of the joint list improves the offers, but is not kept.** An alternative is left out when its segment has not yet heard its chord's root or seventh and the first reading's segment has heard its own (`--offer-filter 5`). Under the checks of the time, best of the offered gained 0.69 points of right and lost 0.26 of unexplained with 0.20 fewer readings offered per frame, and the change was adopted. The checks were then replaced ([check-changes.md](../check-changes.md)); under the new ones the alternatives improve on the chord but add unexplained keys on `agreement-tune`, and the filter is off. [Under the new checks](#under-the-new-checks) gives the figures.
- **Judged again, fewer alternatives are wrong:** an estimated 0.84 per frame (45%) after the change, or 0.91 if each category's judged rate is pooled over both samples, against 1.09 on the same pooled rates before.

## Where poor alternatives come from

`harmo probe-offers` lists every alternative with its source, its relation to the first reading, and which chord members its segment has heard; `tools/inspection/offer_sources.py` sums it. Per labelled frame, with the share unexplained:

| alternative | per frame | unexplained |
|---|---:|---:|
| all | 2.05 | 53% |
| from the beam | 1.49 | 55% |
| held beside the beam (another key, coarser, finer) | 0.48 | 38% to 54% |
| same chord, another key | 0.47 | 28% |
| same key, another chord | 1.19 | 56% |
| key and chord both differ | 0.40 | 74% |
| fits the notes at the moment worse than the first reading | 0.84 | 77% |
| its seventh never heard | 0.32 | 90% |

The source of an alternative matters little; what it is matters much. Alternatives in another key with the same chord are the good ones. In half of the cases where an alternative fits the notes at the moment worse, the engine's chord rules score the two chords alike, because a missing chord member is not counted against a chord.

Sixteen places drawn at random from the largest groups were read in the viewer. Five of them were a seventh chord over a plain triad or arpeggio with no seventh, such as `V7/IV` over a C-major arpeggio in C with no B♭. Three held a chord across a change the first reading hears, including a cadence's arrival. A bare bass line read as a minor dominant in a major key, which the judges of round 30 named, has heard no third in either reading and is not caught by any form below.

## The forms tried

Each form leaves alternatives out of the joint list only. Each was written down before its run, and each was run once.

| form | readings offered | best of offered: right | best of offered: unexplained | both offered on `agreement-tune`, full |
|---|---:|---:|---:|---:|
| baseline | 3.05 | 75.9 | 4.1 | 28.1 |
| 1: seventh not heard | 2.89 | +0.56 [0.48, 0.66] | −0.21 [−0.25, −0.17] | 28.5 |
| 2: more of root, third and seventh unheard than the first reading | 2.80 | +0.42 [0.29, 0.55] | −0.07 [−0.12, −0.01] | 28.3 |
| 3: key and chord both differ from every reading before it | 2.93 | −0.67 [−0.77, −0.57] | +1.16 [1.07, 1.25] | 27.9 |
| 4: form 2 or form 3 | 2.72 | −0.37 [−0.54, −0.20] | +1.05 [0.95, 1.16] | 28.0 |
| **5: as form 2, root and seventh only (kept under the old checks)** | **2.85** | **+0.69 [0.57, 0.81]** | **−0.26 [−0.31, −0.21]** | **28.8** |
| margin 1.5, for reference | 2.86 | −0.66 | +0.22 | 26.7 |
| 6: form 5, or held across a change of bass (against form 5) | 2.77 | −0.83 [−0.94, −0.73] | +0.35 [+0.31, +0.39] | 26.8 |

- **Form 5 was kept under the checks of the time.** Kostka, Payne and Almén name a seventh chord where the seventh sounds for all or part of the chord (2023, p. 219), and a seventh chord can lose its fifth but not its root or seventh (pp. 224, 237). Form 2 also asks for the third, which may be the reason it removes more good readings.
- **Forms 3 and 4 fail:** where the first reading has the key wrong, an alternative that differs in key and chord is often the expert's.
- **Form 6 fails:** a third of what it removes is right or written differently. Many alternatives held across a change of bass are the expert's coarser reading, a chord prolonged through what the first reading hears as a new one. Telling those from the wrong ones probably needs the arrival of a cadence. It stays behind `--offer-filter 6`.

## Form 5 under the checks of the time

Against the baseline, on `tune` and `agreement-tune` (`runs/round31/f5.txt`):
- **The final reading and the reading at the time are unchanged,** so accuracy, no corpus harmed, nothing made unexplained, stability and the second expert do not move.
- **Coverage.** On `agreement-tune` the joint list offers both experts' readings more often with fewer readings offered: full +0.72 [+0.15, +1.29] and full eq +1.80 [+0.95, +2.71], at 2.77 readings offered against 2.93. Keys and chords offered by layer are unchanged. TAVERN alone loses full, −0.69 [−1.73, −0.05], at 0.21 fewer readings offered.
- **Every corpus** gains right and loses unexplained in the best of the offered.
- **Alternatives:** 0.20 fewer per frame, of which 0.235 fewer unexplained and 0.022 more defensible and 0.007 more right, as better readings move up into the places freed. The share unexplained falls from 53.1% to 46.2%.
- **Prefix invariance** holds on all of `tune`.

## Under the new checks

The checks of [Keeping a change](../measures.md#keeping-a-change) were replaced at the end of round 31: a change is now judged on the readings offered two bars after each moment, by the four groups, and must improve one of four figures and worsen none. Every form was benched again against round 31 with the filter off (`runs/round31/rescore/`). Two bars on, the engine offers 1.45 readings per moment rather than 3.05, so the filter removes fewer of them. Form 5 on `tune`:

| figure | change |
|---|---|
| best offered: right / unexplained | +0.1 [0.0, +0.1] / 0.0 [0.0, 0.0] |
| alternatives: right / unexplained | +1.7 [+1.6, +1.9] / −6.5 [−7.2, −5.8], at 0.04 fewer readings offered |
| both views offered | unchanged |
| alternatives, chord alone: unexplained | −8.4 [−9.3, −7.6] |
| **alternatives, key alone: right / unexplained** | **−4.2 [−4.7, −3.7] / +1.0 [+0.8, +1.2]** |
| order (unexplained listed ahead of an acceptable reading) | −0.6 [−0.8, −0.5] |
| **collection Textbooks, alternatives, key alone: right** | **−21.3 [−24.4, −18.3]** |

Figure 4 worsens on the key alone, and a collection loses far more than a point of right in it, so form 5 is not kept. Every other form fails the same way (forms 3, 4 and 6 also worsen the best offered), since each leaves out alternatives in the first reading's key whose chord is wrong. Those alternatives have the key right, so the key-alone share of right among the alternatives falls as they go, although no reading of the key changes. Whether the key-alone figures should judge a change aimed at the chord is a question for the checks, brought to the user with this record.

**Judged again per moment.** The check was then clarified ([check-changes.md](../check-changes.md)): the key-alone and chord-alone alternatives are judged by the number of unexplained alternatives per moment, since a share falls whenever good readings are left out. Form 5 was benched again against round 31 with `chord.bass_restruck` on and the filter off (`runs/round31/perm/f5-vs-f0.txt`):

| alternatives per moment | `tune` | `agreement-tune` |
|---|---|---|
| key alone, unexplained | 0.0398 → 0.0399, +0.0002 [−0.0006, +0.0010] | **0.0069 → 0.0087, +0.0017 [+0.0007, +0.0030]** |
| key alone, right | 0.247 → 0.206 | 0.205 → 0.179 |
| chord alone, unexplained | 0.148 → 0.100, −0.048 [−0.054, −0.043] | 0.100 → 0.073, −0.027 [−0.034, −0.022] |

On `tune` the key is no worse, and the Textbooks collection no longer stands out: the collection worst off on the key, Early choral, gains 0.006 unexplained alternatives per moment. On `agreement-tune`, though, unexplained keys are added. The list holds at most a fixed number of readings, so a reading left out lets the next one in, and that one is sometimes in a wrong key. The rise is small, about one alternative in 600 moments, but its interval is above zero, so **form 5 fails** and the filter stays off. A form that leaves the place empty instead of filling it might pass.

## The judged samples

`harmo practical-sample --set tune --count 12 --seed 31 --alternatives` drew 12 alternatives from each category other than right, before the change and again after it; 27 of the 36 places are the same in both. Each place was judged blind by two language-model judges, from `tools/practical/judging.txt`, as in [practical-measures.md](practical-measures.md#the-judged-samples). The two judges agreed on whether a place is wrong on 32 of 36 places before and 36 of 36 after. `tools/practical/estimate_alternatives.py` weights each category's judged rate by its share of the alternatives.

| alternative's category | judged wrong, before | judged wrong, after |
|---|---:|---:|
| written differently | 42% [19, 68] | 33% [14, 61] |
| defensible | 29% [11, 57] | 17% [5, 45] |
| unexplained | 96% [70, 100] | 75% [47, 91] |
| **all alternatives** | **62% [54, 70], 1.27 per frame** | **45% [31, 58], 0.84 per frame** |

The last row counts the verdicts of both samples at the places they share. Most of the change between them comes from the 9 places that differ and from judging noise in strata of 12, so the more cautious figure applies each category's rate pooled over both samples to the two runs' category shares: 1.09 alternatives judged wrong per frame before and 0.91 after.

- **Unexplained alternatives are nearly all wrong,** unlike the final reading's. A label that no rule explains is a plausible error when the engine prefers it and an implausible one when the engine ranks it second or lower.
- **Written differently is not safe for an alternative:** a third to two fifths were judged wrong, and all three alternatives written as the expert's chord under another numeral were. The rules were made for the final reading and are not changed here; [practical-measures.md](practical-measures.md#open-questions) leaves them open.

The samples are in `tools/practical/round31/` and the verdicts in `tools/practical/round31/verdicts/`.

## The chord-fit rule and members not heard

The offer filter fixes the list, not the search. A second branch, `r31-unheard-members`, tried to fix the search. Figures are against `runs/round31/base2.json` (round 31 with offer filter 5), on `tune` and `agreement-tune`, with runs in `runs/round31/unheard-members/`.

**Why the gap exists.** Two rules already charge a chord for a root or seventh that never sounds: `chord.completeness` (1.5 for a missing root) and `chord.seventh_evidence` (up to 1 for a seventh heard too little), with `chord.seventh_sonority` for the other seventh chords. All three are close rules, scored only once the segment ends. A hypothesis whose segment is still open is pruned, ranked and offered without them, and the readings are offered two quarter notes after the moment, when the segment holding it is often still open. Until then the only chord rule that sees the notes is `chord.compatibility`, which averages over the notes that sound, so a seventh chord over its triad's notes scores as the triad does.

**The form, written down before the runs.** `chord.unheard_member`, a slice rule: each slice costs its duration for the root, and in a seventh chord for the seventh, that the segment has not heard by the end of the slice (Kostka, Payne and Almén 2023: p. 219, a seventh chord is named where its 7th sounds for all or part of the chord; p. 224, neither root nor 7th can be left out; p. 237, an incomplete seventh chord keeps its root and 7th). It uses no music after the slice. To read the segment's members, the chord layer's slice hooks now receive the members heard so far. Targets: `quality: extra seventh` (25,479 frames on `tune`, 1.9%, mostly V where the engine has V7) and the part of `root: third` where the engine's root is not heard (viio or viio7 read as V7, about 5,600 frames), on the final reading; and on the offers, the alternatives whose seventh or root has not sounded. The close rules already charge these in the final reading, so most of the effect was expected in the reading at the time and the offers. **The fallback**, also written down before: the same, but a member that sounds in a slice beginning within two quarter notes of the slice counts as heard, the look-ahead the engine allows, so that an arpeggiated chord whose seventh or root arrives within the beat is not charged.

**The sweep**, on `tune`, full with 95% intervals:

| weight | form, full | form, chord | fallback, full | fallback, chord | fallback, open share |
|---|---:|---:|---:|---:|---:|
| 0.0625 | +0.05 [−0.07, +0.18] | +0.07 [−0.03, +0.17] | +0.08 [−0.02, +0.17] | +0.14 [+0.07, +0.21] | +0.16 [+0.08, +0.24] |
| 0.125 | +0.11 [−0.06, +0.27] | +0.15 [+0.00, +0.29] | +0.16 [+0.02, +0.29] | +0.21 [+0.11, +0.31] | +0.27 [+0.16, +0.38] |
| 0.1875 | +0.13 [−0.07, +0.32] | +0.13 [−0.05, +0.30] | | | |
| 0.25 | +0.09 [−0.13, +0.30] | +0.12 [−0.09, +0.30] | +0.28 [+0.12, +0.43] | +0.31 [+0.18, +0.43] | +0.42 [+0.28, +0.57] |
| 0.5 | −0.35 [−0.63, −0.09] | −0.42 [−0.71, −0.15] | +0.31 [+0.14, +0.48] | +0.36 [+0.21, +0.51] | +0.47 [+0.31, +0.63] |
| 1 | −1.55 [−1.93, −1.20] | −1.74 [−2.14, −1.35] | +0.28 [+0.08, +0.47] | +0.35 [+0.19, +0.52] | +0.47 [+0.30, +0.65] |

No source gives a value; 0.125 is the form's best. In every run the reading at the time gains more than the final reading (full at the time +0.81 [+0.64, +0.97] for the form at 0.125), as the gap above predicts.

**The form at 0.125 under the checks:**
- **Accuracy** passes on its layer only: chord +0.15 [+0.003, +0.29]; full +0.11 [−0.06, +0.27].
- **No corpus harmed** passes: the largest loss is Variations and grounds, −0.62 full.
- **Coverage** passes: on `agreement-tune`, keys +0.23 [−1.28, +1.68] at an equal number offered (key margin 2.45, 2.095 against 2.103), chords −0.34 [−1.07, +0.22] at fewer offered (2.95 against 3.03), and full in the joint list +0.24 [−0.61, +0.95] at 2.75 against 2.77.
- **Mechanism fails.** `diagnose` gives `quality: extra seventh` −4,247 frames but `quality: missing seventh` +3,961: the rule moves the line between triad and seventh chord rather than hearing it better, since a seventh that arrives later in the chord is now charged for the slices before it. The two kinds together give −286 of a net −1,529 frames.
- **Not a convention** passes: full eq +0.24 [+0.08, +0.39].
- **Second expert** does not apply: `seventh added` has a ratio of 2.9 [2.1, 4.1] on `tune`.
- **Nothing made unexplained** passes: unexplained −0.20 [−0.32, −0.08].
- **Stability** passes by a hair: the open share rises +0.154 [+0.031, +0.270] against a gain in key at the time of +0.032, and settled key changes move away from the experts' rate by +0.0007 [−0.0000, +0.0014].
- **Offered:** best of the offered gains right +0.24 [+0.01, +0.41] and loses unexplained −0.22 [−0.29, −0.14], with 0.025 [0.012, 0.044] fewer alternatives per frame, of them 0.028 fewer unexplained; the share of alternatives unexplained falls 0.89 points.

**The fallback** fixes the trade between the two seventh kinds and raises full significantly from 0.125 up. At 0.25: full +0.28 [+0.12, +0.43], full eq +0.25 [+0.10, +0.39], unexplained −0.27 [−0.39, −0.16], best of the offered unexplained −0.19 [−0.27, −0.11], no corpus losing more than 0.08, and on `agreement-tune` full in the joint list +0.71 [−0.08, +1.51]. `diagnose` gives −3,804 frames net, of which `extra seventh` −2,332 and `missing seventh` +1,000, while `root: third` rises by 838; most of the gain lies in key kinds outside the target. **It fails stability** at every weight: the share of frames whose key is marked open rises 0.16 to 0.47 points while key at the time does not move (at 0.25, +0.42 [+0.28, +0.57] against +0.01).

**Rejected under the checks of the time.** The form failed the mechanism check and the fallback the stability check.

**Under the new checks** ([measures.md](../measures.md#keeping-a-change)), against `runs/round31/rescore/base0.json` (round 31 with main merged, offer filter off), with the readings offered judged two bars on (`runs/round31/unheard-members/w0.125-f0.txt` and `la0.25-f0.txt`). The final reading is unchanged from the runs above, so `diagnose` gives the same counts.

| figure, on `tune` | form at 0.125 | fallback at 0.25 |
|---|---:|---:|
| best offered, unexplained | −0.2 [−0.3, −0.1] | −0.3 [−0.4, −0.2] |
| alternatives, unexplained | −5.0 [−5.7, −4.4] | −6.6 [−7.4, −5.9] |
| readings offered | −0.03 [−0.04, −0.03] | −0.04 [−0.05, −0.03] |
| both views offered, key and chord | +0.6 [0.0, +1.3] | +1.0 [+0.2, +1.8] |
| best offered, chord alone, unexplained | −0.1 [−0.2, −0.1] | −0.2 [−0.2, −0.1] |
| alternatives, chord alone, unexplained | −6.6 [−7.3, −5.9] | −8.4 [−9.3, −7.5] |
| best offered, key alone, unexplained | 0.0 [−0.1, 0.0] | 0.0 [−0.1, 0.0] |
| **alternatives, key alone, unexplained** | **+0.7 [+0.5, +1.0]** | **+0.8 [+0.5, +1.1]** |
| alternatives, key alone, right | −3.3 [−3.8, −2.7] | −4.1 [−4.7, −3.5] |
| order | −0.6 [−0.8, −0.4] | −0.6 [−0.9, −0.4] |
| settled key changes per bar | −0.001 [−0.001, 0.000] | 0.000 [−0.001, +0.001] |
| worst collection: Textbooks, alternatives, key alone, right | −18.1 | −21.6 |

On `agreement-tune` the key-alone alternatives' unexplained share moves +0.2 [−0.2, +0.6] for the form and +0.5 [+0.1, +0.9] for the fallback.

- **Both forms improve what they aim at:** far fewer unexplained alternatives, with fewer readings offered, and both experts' views offered more often.
- **Both fail on the key alone,** as the offer filter did: the alternatives' keys get worse. Leaving out chords whose root or seventh has not sounded lets other readings of the same chord in other keys take their places.
- **Cause.** For the form, `quality: extra seventh` −4,247 frames is offset by `quality: missing seventh` +3,961, of a net −1,529; for the fallback, −2,332 and +1,000 of −3,804, with `root: third` +838 and most of the rest in kinds of key error.

**Rejected.** `chord.unheard_member` stays in the catalog at weight 0, with its look-ahead switch off. Charging an unheard member as the segment goes cleans the chord alternatives and the reading at the time, so the gap is real. A form that keeps it needs to stop the keys offered beside the first reading from getting worse, and, under the checks of the time, to raise the share of frames marked open no more than key at the time gains. Why the open share rises was not traced.

## Left open

- **The chord-fit rule ignores members that do not sound** while a segment is open. The attempt above to count them in the search was rejected; the offer filter stays the fix.
- **Alternatives held across a cadence's arrival,** and alternatives for a rest, where every chord scores alike.

## Round 32: a seventh not yet heard, its place kept

**Where the alternatives go wrong.** On `tune`, two bars on, the alternatives offered after the first reading were sorted by how they differ from it. The largest group of unexplained ones differs in chord quality alone: 78,905 of 121,287 such alternatives are unexplained. Of those 78,905, 68,249 add a seventh to the first reading's triad, in the same key and on the same root, where the seventh is not sounding at that moment. Those 82,373 alternatives (adding a seventh that is not sounding) are right on only 1,775 and written differently on 8,315.

**The forms,** each behind `--offer-filter`, against round 32 with `chord.struck_triad` (`runs/r32-struck-triad.json`). Changes are in points, or in alternatives per moment, with 95% intervals:

| form | best offered unexplained, `tune` | alternatives unexplained, `tune` | key-alone alternatives unexplained per moment, `agreement-tune` |
|---|---|---|---|
| 1: a seventh chord whose segment has not heard its seventh | −0.006 [−0.015, +0.003] | −6.1 [−6.8, −5.4] | **+0.0016 [+0.0006, +0.0028]** |
| 5: as round 31 | 0.000 [−0.013, +0.014] | −6.5 [−7.2, −5.9] | (not read) |
| 7: form 1, a reading left out keeping its place | **+0.006 [+0.001, +0.012]** | −6.8 [−7.5, −6.1] | −0.0002 [−0.0005, 0.0000] |
| 8: form 5, keeping its place | **+0.019 [+0.009, +0.031]** | −7.3 [−8.0, −6.7] | |
| **9: form 7, only where the first reading is the same triad in the same key** | +0.000 [−0.000, +0.002] | −3.1 [−3.6, −2.8] | 0.0000 [0.0000, 0.0000] |

Form 1 lets the next reading take the place left empty, and that reading is sometimes in a wrong key, as round 31 found for form 5. Keeping the place (forms 7 and 8) stops that, but then a seventh chord left out on its own, with the first reading on another chord, can be the only alternative that matched the expert, and the best offered gets worse. Form 9 leaves out only the seventh chord that adds nothing to the first reading but a seventh not yet heard: the first reading already offers that chord's triad. A seventh chord is named where the seventh sounds, for all or part of the chord's duration (Kostka, Payne and Almén 2023, p. 219).

**Form 9 under the checks** (`bench --compare`):
1. Best offered: `tune` right −0.0015 [−0.0048, 0.0000], unexplained +0.0004 [−0.0004, +0.0019]; `agreement-tune` unchanged.
2. Alternatives: unexplained −3.1 [−3.6, −2.8] on `tune` and −3.0 [−3.8, −2.3] on `agreement-tune`, right +0.9 [+0.8, +1.0] and +1.0 [+0.8, +1.3], with 0.026 and 0.015 fewer readings offered per moment.
3. Both views offered: unchanged.
4. Unexplained alternatives per moment: chord alone −0.024 [−0.028, −0.021] on `tune` and −0.014 [−0.019, −0.010] on `agreement-tune`; key alone −0.0009 [−0.0014, −0.0005] on `tune` and 0.0000 on `agreement-tune`.
- Order: −0.39 [−0.56, −0.26] on `tune`, −0.20 [−0.33, −0.11] on `agreement-tune`.
- Collections: none worse. Key changes per bar: unchanged, as the search is untouched.
- Cause: only alternatives that add an unheard seventh to the first reading are removed, by construction.

**Verdict.** Kept, and made the default. The best offered right on `tune` has an interval that ends at zero: in a few places the seventh chord left out was the expert's.

## Round 33: a seventh not yet heard, in any key

**Where the alternatives go wrong.** After round 32, on `tune` two quarter notes on (`probe-offers`), the alternatives whose seventh their segment has not heard are still 91.7% unexplained: 199,000 of 217,000 frames, 0.2% right. Most of them add that seventh to the first reading's triad in another key or tonicization, which round 32's form leaves in: V7/IV in E-flat beside I in E-flat, V7 in A-flat beside the same triad, or V7/V beside V. 121,000 of the 217,000 differ from the first reading as an applied chord against an unapplied one, 95.0% unexplained.

**The forms,** written down before they were run, each behind `--offer-filter` and judged against round 32's default (`r33-base`). Changes are in points with 95% intervals; the best offered is given to four decimals, read with the bench's own resampling:

| form | best offered unexplained, `tune` | alternatives unexplained, `tune` | `agreement-tune` | key-alone alternatives unexplained per moment, `tune` |
|---|---|---|---|---|
| **10: form 9 in any key and tonicization: the alternative's chord is the first reading's triad with a seventh added that its segment has not heard** | +0.0006 [0.0000, +0.0018] | −3.0 [−3.4, −2.7] | −3.1 [−3.8, −2.5] | −0.0014 [−0.0018, −0.0010] |
| 11: form 7 where the alternative has the first reading's root | **+0.0014 [+0.0002, +0.0030]** | −3.2 [−3.5, −2.8] | −3.1 [−3.8, −2.5] | −0.0017 [−0.0023, −0.0012] |
| 7: round 32's form, any seventh chord whose seventh is unheard, its place kept | **+0.0053 [+0.0010, +0.0114]** | −3.6 [−4.1, −3.3] | −3.5 [−4.3, −2.8] | −0.0025 [−0.0031, −0.0019] |
| 1: as 7, the next reading taking the place | 0.0 [0.0, 0.0] | −2.9 [−3.3, −2.6] | −2.7 [−3.5, −2.0] | **+0.0009 [+0.0001, +0.0016]** |
| 12: form 10, or any chord holding the first reading's chord and members beside it that its segment has not heard (vi7 beside I), its place kept | **+0.0030 [+0.0006, +0.0062]** | −3.1 [−3.5, −2.8] | −3.1 [−3.9, −2.5] | −0.0016 [−0.0020, −0.0012] |

Forms 7, 11 and 12 leave out, in a few places, a seventh chord of another quality than the first reading's triad that was the only good reading offered, as round 32 found for form 7; form 12's best offered unexplained is read with a resampling outside the bench, the others with the bench's own. Form 1 again lets readings in other keys take the empty places. Form 10 leaves out only a seventh chord that adds nothing to the first reading's chord but a seventh not yet heard, whatever key it is read in: until the seventh sounds, the triad is all that is heard, and the key that the seventh chord implies (an applied dominant, or a dominant of another key) rests on a note that has not sounded. A seventh chord is named where the seventh sounds, for all or part of the chord's duration (Kostka, Payne and Almén 2023, p. 219).

**Form 10 under the checks** (`bench --compare runs/r33-base`):
1. Best offered: on `tune`, defensible −0.0006 [−0.0018, 0.0000] and unexplained +0.0006 [0.0000, +0.0018], 8 frames of the Pathétique's first movement; right and written differently unchanged; `agreement-tune` unchanged.
2. Alternatives: unexplained −3.0 [−3.4, −2.7] on `tune` and −3.1 [−3.8, −2.5] on `agreement-tune`; right +0.8 [+0.7, +0.9] and +1.0 [+0.8, +1.3]; 0.021 and 0.013 fewer readings offered per moment.
3. Both views offered: unchanged.
4. Unexplained alternatives per moment: key alone −0.0014 [−0.0018, −0.0010] on `tune` and 0.0000 [−0.0002, 0.0000] on `agreement-tune`; chord alone −0.021 [−0.023, −0.018] and −0.013 [−0.016, −0.010]. Best offered by layer: unchanged within 0.001 point.
- Order: −0.3 [−0.3, −0.2] on `tune`, −0.2 [−0.3, −0.1] on `agreement-tune`.
- Collections: none worse. Key changes per bar: unchanged, as the search is untouched.
- Cause: of the 141,000 alternative frames removed on `tune` (`probe-offers`), 98% were unexplained: applied against unapplied 102,000, the same chord a fifth apart in key 22,000, tonicization against modulation 7,000, and the rest in relative, parallel and other keys.

**Verdict.** Kept, and made the default. `HARMO_PREFIX_SET=tune` prefix invariance passes.

### Round 33: the added sixth as a rival chord (rejected)

**Where the best offered goes wrong.** Of the 7.6% of `tune` where no reading offered two bars on is acceptable, the largest groups name the expert's root in the expert's key with another inversion or seventh (0.30 points for the dominant), or a root a third away. Among the latter, about 0.2 points are a seventh chord that the expert hears where the engine offers only the triad it contains: ii65 against IV (432 frames), ii2 against IV64, vi7 against I, iiø65 against iv, VI7 against i. The sixth added to the triad sounds, and the engine hears it as a non-chord tone.

**The rule.** `chord.added_sixth_rival` keeps a major or minor triad and the seventh chord a third below it, whose upper notes the triad forms, as rival chords of a span in which the seventh chord's root sounds, as `chord.seventh_rival` does for a triad and its own seventh. Kostka, Payne and Almén hear a iiø65 closing a plagal cadence as perhaps better explained as a iv with an added sixth (2023, p. 240), and report Rameau's IV with an added sixth beside the ii65 that one might prefer: "whichever analysis you choose" (p. 419).

**The forms,** at rule weight 1, against form 10 above (`r33-f10`):

| form | both chords offered where experts differ, `tune` | best offered | unexplained chord-alone alternatives per moment, `tune` |
|---|---|---|---|
| R0: rivals in the beam (`kind` 0) | +0.2 [+0.1, +0.3] | unchanged | **+0.0007 [+0.0004, +0.0011]** |
| R1: rivals beside the beam (`kind` 1) | +0.1 [0.0, +0.2] | unchanged | **+0.0006 [+0.0004, +0.0008]** |
| R2: R0, only where the added sixth is never the lowest note, so that both chords share a bass (`above_bass` 1) | +0.1 [0.0, +0.2] | unchanged | **+0.0004 [+0.0001, +0.0006]** |

**Verdict.** Rejected: every form adds unexplained chord alternatives, and none makes a good reading offered more often. Keeping the rival lineage alive brings its chord into the joint list at places where the expert hears the triad, as often as where the expert hears the seventh chord. The rule stays in the catalog at weight 0.
