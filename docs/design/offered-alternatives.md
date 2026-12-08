# Offered alternatives: chords the music has not sounded

Round 31 looked at why the readings offered beside the first are so often poor, and tried changing which of them are offered. The search, the final reading and the reading at the time are unchanged. Figures are on `tune` against round 31's baseline (`runs/round31/base.json`) unless named otherwise, with 95% intervals from `bench --compare`.

## Summary

- **Most alternatives were wrong.** Judges called an estimated 62% of the readings offered after the first wrong, about 1.27 per labelled frame (a blind sample of 36 alternatives, two judges each). Alternatives the rules call unexplained were judged wrong 96% of the time, against 11–14% for the final reading's unexplained labels.
- **The largest single cause is a seventh chord whose seventh has not sounded.** Such alternatives make up 0.32 per frame, 90% of them unexplained and none right. The engine's chord-fit rule averages over the notes that do sound, so a chord member that never sounds costs nothing, and such a chord scores about as well as the chord that the notes spell.
- **Leaving them out of the joint list improves the offers, but is not kept.** An alternative is left out when its segment has not yet heard its chord's root or seventh and the first reading's segment has heard its own (`--offer-filter 5`). Under the checks of the time, best of the offered gained 0.69 points of right and lost 0.26 of unexplained with 0.20 fewer readings offered per frame, and the change was adopted. The checks were then replaced ([check-changes.md](../check-changes.md)); under the new ones the alternatives improve on the chord but worsen on the key alone, and the filter is off again. [Under the new checks](#under-the-new-checks) gives the figures.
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

## Left open

- **The chord-fit rule ignores members that do not sound.** That is why these alternatives score so well. Counting a missing root or seventh in the search itself would fix the model rather than the offers, and might also change the final reading.
- **Alternatives held across a cadence's arrival,** and alternatives for a rest, where every chord scores alike.
