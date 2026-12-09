# Earlier decisions, re-scored by the practical measures

Round 31 asked whether decisions made on exact agreement with one expert still stand when judged by the practical measures ([measures.md](../measures.md#practical-verdicts)). Every rejected trial whose code is still in the engine was turned on at the value its record tried, and every accepted change of rounds 20 to 30 that a switch or weight can turn off was turned off, one at a time. No default was changed.

## How it was done

- **First pass.** Each setting was benched with `bench --set tune --set agreement-tune --compare runs/round31/base.json` (round31 at 229bc71) and scored on the unexplained share of the final reading, of the reading two quarter notes on, of the best reading offered and of the offered alternatives, beside full, full eq and every corpus. 42 settings: 35 trials and 7 ablations. The full table, with every figure and its interval, is `runs/round31/revisit/table.md`.
- **Second pass.** During the round the checks were replaced ([check-changes.md](../check-changes.md)). The four settings that the first pass marked as lowering or nearly lowering the unexplained share were benched again under the new checks, against `runs/round31/rescore/base0.json` (round31 at 83f201f, defaults); the runs are in `runs/round31/revisit/new0/`. Intervals to two decimals on `tune` come from `runs/round31/revisit/decide.py`, which resamples the pieces as `bench` does.

## What the first pass found

Of the 42 settings, two lowered the unexplained share of the final reading with an interval wholly below zero:
- **`chord.bass_restruck` at weight 1** (round 24, [bass.md](bass.md#a-bass-restruck-on-each-strong-beat-round-24)): final −0.06 [−0.10, −0.03], reading two quarter notes on −0.05 [−0.07, −0.03], best offered +0.00, no corpus worse. It is the only one that lowers the share without raising it anywhere.
- **The weights fitted in round 30** (`docs/design/fitted-weights.json`, in-sample): final −0.49 [−0.65, −0.33], two quarter notes on −0.69, best offered −0.32 [−0.41, −0.24], alternatives −2.39. These weights were fitted on `tune` itself, so the gain is optimistic.

Two others came close: the diminished seventh read without its root (`chord.harmonic_variance.rootless_diminished_seventh`, rounds 21 and 23), final −0.04 [−0.09, +0.01] with alternatives −0.10 [−0.16, −0.06]; and, among the ablations, a single line counted at full weight again (`chord.compatibility.line_weight` 1, undoing round 25), final −0.09 [−0.20, +0.00], two quarter notes on −0.10 [−0.17, −0.03] and alternatives −0.28 [−0.38, −0.19].

Every other trial left the unexplained share flat or raised it. Raising it most: rivals of detail in the beam (`--detail 0`, +0.21), the pedal forms F1, F2 and F4 (+0.18 to +0.20, five or six corpora worse), the free return of `key.nested_return` (A +0.17, C +0.14) and the cadence with the tonic on top (`perfect`, +0.08). Among the ablations, removing the resolution proposer of round 21 raises it most (+0.25 [+0.17, +0.32], seven corpora worse), and removing the ornament discounts of round 20 raises it at the time (+0.13). No ablation except the line weight lowers it.

## The four under the new checks

Changes on `tune` against `base0.json`, with 95% intervals. "Best offered" and "alternatives" are judged two bars on.

| figure | `bass_restruck` 1 | fitted weights | line weight 1 (undo r25) | rootless dim7 |
|---|---|---|---|---|
| 1. best offered unexplained | −0.03 [−0.07, −0.01] | −0.61 [−0.74, −0.48] | +0.02 [−0.05, +0.09] | −0.03 [−0.07, +0.01] |
| 2. alternatives unexplained | −0.11 [−0.23, −0.01] | −2.31 [−2.79, −1.84] | −0.51 [−0.81, −0.23] | −0.09 [−0.23, +0.05] |
| readings per frame | −0.000 [−0.001, +0.000] | +0.031 [+0.024, +0.037] | −0.010 [−0.014, −0.006] | −0.002 [−0.003, −0.000] |
| 3. both views, chord, `agreement-tune` (bench, one decimal) | +0.1 [0.0, +0.3] | −1.4 [−2.1, −0.6] | −0.7 [−1.2, 0.0] | +0.1 [−0.1, +0.4] |
| 4. best offered, chord unexplained | −0.04 [−0.07, −0.02] | −0.57 [−0.68, −0.48] | +0.01 [−0.05, +0.07] | −0.04 [−0.07, −0.01] |
| 4. alternatives, chord unexplained | −0.16 [−0.27, −0.06] | −4.98 [−5.45, −4.53] | −0.77 [−1.05, −0.48] | −0.12 [−0.23, −0.00] |
| 4. best offered, key unexplained | +0.00 [+0.00, +0.01] | −0.05 [−0.12, +0.02] | +0.00 [−0.04, +0.04] | +0.01 [−0.02, +0.05] |
| 4. alternatives, key unexplained | −0.00 [−0.02, +0.02] | +1.42 [+1.03, +1.80] | +0.10 [−0.06, +0.25] | +0.02 [−0.08, +0.13] |
| order | −0.05 [−0.09, −0.02] | +0.29 [+0.13, +0.46] | −0.21 [−0.32, −0.11] | −0.03 [−0.08, +0.01] |
| key changes per bar | +0.000 | −0.004 [−0.006, −0.003], away from the experts | +0.000 | +0.000 |
| worst collection | Beethoven sonatas, alternatives right −0.5 | Other keyboard, key alternatives right −20.3 | Well-Tempered Clavier, alternatives unexplained +1.48 [+0.22, +3.00] | Other keyboard, key alternatives right −1.13 [−2.76, +0.81] |

- **`chord.bass_restruck` passes the figures.** It improves figures 1 and 2 and figure 4 for the chord, and the order, with the same number of readings offered; nothing gets worse. The best key's unexplained share moves by +0.004, an interval that reaches zero. The gain is small, 0.03 points of the music. The cause was not rerun; round 24 found that the rule changes the inversion where a bass is restruck on each strong beat, which is its aim.
- **The diminished seventh without its root passes the figures narrowly.** It improves figure 4 for the chord, with fewer readings offered, and nothing gets worse; the worst collection is the three pieces of other keyboard music, whose change reaches zero. The cause was not rerun; rounds 21 and 23 found that it reads more diminished sevenths where experts hear none than it corrects, which `diagnose` should check before it is kept.
- **The fitted weights fail.** They improve figures 1, 2 and 4 for the chord by the most of any setting, but offer both experts' chords less often where they disagree, worsen the key alternatives, the order and the rate of key changes, and the three pieces of other keyboard music lose 20 points of right key alternatives. They were also fitted on these pieces.
- **Undoing the round 25 line weight fails.** It improves figure 2 with fewer readings offered, and the order, but the Well-Tempered Clavier's alternatives gain 1.48 points of unexplained, an interval above zero and a gain beyond the one-point limit for a collection. Both experts' chords on `agreement-tune` also fall, −0.7 [−1.2, 0.0], at the edge of a worsening. Round 25's change stays.

## What could not be re-scored

- **Code removed or reverted:** the home-key rules of round 25 ([home-key.md](home-key.md)), the single-line rules of rounds 25 and 26 ([single-lines.md](single-lines.md)), the earned-resolution forms A, B and W of round 28 (only the kept form AA is in the code, [earned-resolution.md](earned-resolution.md)), the six-four footing of `key.absent_tonic` (round 24, [key-split.md](key-split.md)), the raised-fourth waiver of round 21, the held-dominant probe of commit 2996ec0, voice-led ornaments (round 9) and merging by chord layer ([layers.md](layers.md)).
- **No switch for the accepted change:** the applied chord resolving to the cadential six-four (round 21, 02bbda0), the suspension over an arriving bass in `chord.ornamental_dissonance` (round 21, 83c5d70; its proposer half was ablated) and the earned resolution (round 28, a9afd12).
- **Not harmonic:** the cadence and phrase trials of rounds 26 to 29 leave every harmonic reading unchanged and are judged on cadence figures.
- **Excluded for hindsight or ground truth:** the oracles (`bench --oracle`), which read the experts' labels, and any look-ahead beyond the two quarter notes allowed. `--key-reserve 2` and `--detail-ranked 1` change only the final ranking at the piece's end, which already reads the whole piece; they were included and change nothing that decides.
- **No effect on these figures:** `--figure-offers 2` and `3`, and turning the round 30 figure off, change only the chords offered by layer, which the practical verdicts do not read.

## Recommendation

`chord.bass_restruck` and the rootless diminished seventh pass the figures of the new checks. Each needs `diagnose` run for the cause before it is turned on, the diminished seventh especially, given its record. The fitted weights stay rejected, and the round 25 line weight stays.

## Decision after the cause check

`harmo diagnose --set tune` was run with each change against the base (`runs/round31/cause/`), and each was benched again alone and together.
- **`chord.bass_restruck` is turned on at weight 1.** It cuts the final reading's frames lost by 622 on `tune`; the largest share is the kind it aims at, inversion (−216), with fewer places where the experts disagree (−136), key errors (−128) and roots a third away (−128), and 40 more frames with a seventh missing. Its figures under the new checks are those above, and nothing gets worse.
- **The diminished seventh without its root stays off.** It does cut the kinds it aims at (a seventh missing −582, another root −302), but adds 590 frames of key errors (another key +314, the dominant key +276) and 205 of inversion, as rounds 21 and 23 found. On top of `chord.bass_restruck` it improves no figure of the checks with an interval clear of zero except the right alternatives of the chord alone (+0.2 [+0.1, +0.3]), and the three pieces of other keyboard music lose 1.7 points of key alternatives that are right or written differently.
