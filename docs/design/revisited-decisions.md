# Earlier decisions, re-scored by the practical measures

Round 31 asked whether decisions made on exact agreement with one expert still stand when judged by the practical measures ([measures.md](../measures.md#practical-verdicts)). Every rejected trial whose code is still in the engine was turned on at the value its record tried, and every accepted change of rounds 20 to 30 that a switch or weight can turn off was turned off, one at a time. No default was changed.

## How it was done

- **First pass.** Each setting was benched with `bench --set tune --set agreement-tune --compare runs/round31/base.json` (round31 at 229bc71) and scored on the unexplained share of the final reading, of the reading two quarter notes on, of the best reading offered and of the offered alternatives, beside full, full eq and every corpus. 42 settings: 35 trials and 7 ablations. The full table, with every figure and its interval, is `runs/round31/revisit/table.md`.
- **Second pass.** During the round the checks were replaced ([check-changes.md](../check-changes.md)). The four settings that the first pass marked as possibly lowering the unexplained share were benched again against round31 at be8e10b under the new checks (`runs/round31/revisit/base-new.json`, runs in `runs/round31/revisit/new/`). Intervals to two decimals on `tune` come from `runs/round31/revisit/decide.py`, which resamples the pieces as `bench` does.

## What the first pass found

Of the 42 settings, two lowered the unexplained share of the final reading with an interval wholly below zero:
- **`chord.bass_restruck` at weight 1** (round 24, [bass.md](bass.md#a-bass-restruck-on-each-strong-beat-round-24)): final −0.06 [−0.10, −0.03], reading two quarter notes on −0.05 [−0.07, −0.03], best offered +0.00, no corpus worse. It is the only one that lowers the share without raising it anywhere.
- **The weights fitted in round 30** (`docs/design/fitted-weights.json`, in-sample): final −0.49 [−0.65, −0.33], two quarter notes on −0.69, best offered −0.32 [−0.41, −0.24], alternatives −2.39. These weights were fitted on `tune` itself, so the gain is optimistic.

Two others came close: the diminished seventh read without its root (`chord.harmonic_variance.rootless_diminished_seventh`, rounds 21 and 23), final −0.04 [−0.09, +0.01] with alternatives −0.10 [−0.16, −0.06]; and, among the ablations, a single line counted at full weight again (`chord.compatibility.line_weight` 1, undoing round 25), final −0.09 [−0.20, +0.00], two quarter notes on −0.10 [−0.17, −0.03] and alternatives −0.28 [−0.38, −0.19].

Every other trial left the unexplained share flat or raised it. Raising it most: rivals of detail in the beam (`--detail 0`, +0.21), the pedal forms F1, F2 and F4 (+0.18 to +0.20, five or six corpora worse), the free return of `key.nested_return` (A +0.17, C +0.14) and the cadence with the tonic on top (`perfect`, +0.08). Among the ablations, removing the resolution proposer of round 21 raises it most (+0.25 [+0.17, +0.32], seven corpora worse), and removing the ornament discounts of round 20 raises it at the time (+0.13). No ablation except the line weight lowers it.

## The four under the new checks

Changes on `tune` against `base-new.json`, with 95% intervals. "Best offered" and "alternatives" are judged two bars on.

| figure | `bass_restruck` 1 | fitted weights | line weight 1 (undo r25) | rootless dim7 |
|---|---|---|---|---|
| 1. best offered unexplained | −0.03 [−0.07, −0.00] | −0.60 [−0.73, −0.46] | +0.02 [−0.05, +0.09] | −0.03 [−0.07, +0.01] |
| 2. alternatives unexplained | −0.10 [−0.26, +0.02] | −1.76 [−2.30, −1.25] | −0.68 [−1.04, −0.36] | −0.15 [−0.28, −0.01] |
| readings per frame | −0.000 | +0.035 [+0.029, +0.042] | −0.010 [−0.014, −0.006] | −0.002 [−0.003, −0.001] |
| 3. both views, chord, `agreement-tune` (bench, one decimal) | +0.1 [0.0, +0.3] | −1.4 [−2.1, −0.6] | −0.7 [−1.2, 0.0] | +0.1 [−0.1, +0.4] |
| 4. best offered, chord unexplained | −0.05 [−0.07, −0.02] | −0.56 [−0.67, −0.47] | +0.01 [−0.05, +0.07] | −0.04 [−0.07, −0.01] |
| 4. alternatives, chord unexplained | −0.16 [−0.30, −0.03] | −4.64 [−5.12, −4.18] | −0.99 [−1.30, −0.68] | −0.20 [−0.31, −0.08] |
| 4. alternatives, key unexplained | −0.01 [−0.03, +0.01] | +1.59 [+1.17, +2.01] | +0.13 [−0.04, +0.31] | +0.01 [−0.08, +0.09] |
| order | −0.04 [−0.08, −0.01] | +0.24 [+0.09, +0.40] | −0.17 [−0.26, −0.09] | −0.02 [−0.07, +0.02] |
| key changes per bar | +0.000 | −0.004 [−0.006, −0.003], away from the experts | +0.000 | +0.000 |
| worst collection | Beethoven sonatas, alternatives chord right −0.6 | Other keyboard, alternatives key right −21.4 | WTC, alternatives unexplained +1.29 [−0.02, +2.89] | Other keyboard, alternatives key right −1.16 [−2.76, +0.82] |

- **`chord.bass_restruck` passes the figures.** It improves figures 1 and 4 for the chord, and the order; nothing gets worse. The best key's unexplained share moves by +0.005 [+0.000, +0.016], an interval that reaches zero. The gain is small: 0.03 points of the music. The cause was not rerun; round 24 found the rule changes the inversion where a bass is restruck on each strong beat, its aim.
- **The diminished seventh without its root passes the figures.** It improves figure 2 with fewer readings offered and figure 4 for the chord, and nothing gets worse; the worst collection is the three pieces of other keyboard music, whose change reaches zero. The cause was not rerun; rounds 21 and 23 found it reads more diminished sevenths where experts hear none than it corrects, which `diagnose` should check before it is kept.
- **The fitted weights fail.** They improve figures 1, 2 and 4 for the chord by the most of any setting, but offer fewer of both experts' chords where they disagree, worsen the key alternatives, the order and the rate of key changes, and the three pieces of other keyboard music lose 21 points of right key alternatives. They were also fitted on these pieces.
- **Undoing the round 25 line weight is undecided.** It improves figure 2 with fewer readings offered and the order, but both experts' chords on `agreement-tune` fall −0.7 [−1.2, 0.0], at the edge of a worsening, and the Well-Tempered Clavier's alternatives gain 1.29 points of unexplained [−0.02, +2.89], beyond the one-point limit though its interval reaches zero.

## What could not be re-scored

- **Code removed or reverted:** the home-key rules of round 25 ([home-key.md](home-key.md)), the single-line rules of rounds 25 and 26 ([single-lines.md](single-lines.md)), the earned-resolution forms A, B and W of round 28 (only the kept form AA is in the code, [earned-resolution.md](earned-resolution.md)), the six-four footing of `key.absent_tonic` (round 24, [key-split.md](key-split.md)), the raised-fourth waiver of round 21, the held-dominant probe of commit 2996ec0, voice-led ornaments (round 9) and merging by chord layer ([layers.md](layers.md)).
- **No switch for the accepted change:** the applied chord resolving to the cadential six-four (round 21, 02bbda0), the suspension over an arriving bass in `chord.ornamental_dissonance` (round 21, 83c5d70; its proposer half was ablated) and the earned resolution (round 28, a9afd12).
- **Not harmonic:** the cadence and phrase trials of rounds 26 to 29 leave every harmonic reading unchanged and are judged on cadence figures.
- **Excluded for hindsight or ground truth:** the oracles (`bench --oracle`), which read the experts' labels, and any look-ahead beyond the two quarter notes allowed. `--key-reserve 2` and `--detail-ranked 1` change only the final ranking at the piece's end, which already reads the whole piece; they were included and change nothing that decides.
- **No effect on these figures:** `--figure-offers 2` and `3`, and turning the round 30 figure off, change only the chords offered by layer, which the practical verdicts do not read.

## Recommendation

`chord.bass_restruck` and the rootless diminished seventh pass the figures of the new checks; each should have `diagnose` run for the cause before it is turned on, and the diminished seventh especially, given its record. The fitted weights stay rejected. Undoing the round 25 line weight should wait for a check of the two borderline figures.
