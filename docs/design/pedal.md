# A pedal under changing chords (round 28)

Round 28 tried idea 3 of the [chord survey](chord-survey.md#3-a-pedal-is-a-pedal): a bass note held or struck again while the chords above it change should stop deciding the chord above it. The engine can now represent such a held bass, but **no form of the rule passed the accuracy check, and the rule is off by default** (`pedal_discount` 0 in `chord.compatibility` and `chord.ornamental_dissonance`).

## What the sources say

- **A pedal is a nonchord tone between two chords it belongs to.** Kostka, Payne and Almén describe the pedal point as a tone that "begins as a chord tone, then becomes an NCT as the harmonies around it change, and finally ends up as a chord tone" (2023, p. 210), and advise leaving the inversions above it unmarked, which full eq already credits.
- **It is sustained as the chords around it change,** usually in the bass, and usually decorates a tonic or dominant heard at its start and end (Burstein and Straus 2016, p. 286).
- **The preference-rule model the chord rules follow cannot handle it:** Temperley names pedal tones as "an occasional problem" of his program (2001, p. 163).

## Earlier work this does not repeat

- **Round 20's retained tones** ([retained-tones.md](retained-tones.md)) added released notes as evidence. This removes a sounding note's evidence instead.
- **Round 22's held dominant** ([tonicization.md](tonicization.md)) was a key-layer reward for a long dominant. This is a chord-layer change.
- **Round 24's `chord.bass_restruck`** ([bass.md](bass.md)) chose between two chord tones as the bass. Here the held note is outside the chord.

## The cheap test

`tools/chord_survey/pedal.py` reads the population that `population.py` writes and takes each expert label heard over a known pedal: its lowest note is the lowest note of the label before, which has another root, and that note sounds through both, held or struck again. The first chord over the note is left alone, since the listener knows a pedal only once a chord above it has changed. Each label is scored by the fit of the [surface split](../measures.md#the-surface-split), on `tune` at round 28's head before the merges (597b839):

| frames over a known pedal | frames | with every note | pedal removed for every chord | pedal neutral for chords that leave it out |
|---|---:|---:|---:|---:|
| chord error, the expert's chord leaves the pedal out: the expert's chord beats the engine's | 4,242 | 889 | 3,414 | 2,096 |
| chord error, the expert's chord holds the pedal: the same | 5,014 | 2,680 | 2,502 | 2,672 |
| engine right, the expert's chord holds the pedal: it beats every chord on another root | 50,303 | 44,095 | 27,107 | 43,675 |
| engine right, the expert's chord leaves the pedal out: the same | 3,677 | 1,788 | 2,796 | 2,684 |

Removing the pedal for every chord breaks most of the right readings, but setting it aside only for chords that leave it out raised the errors the expert's chord would win from 889 to 2,096 while putting 420 right frames at risk. That was enough to build the rule. The 4,242 targeted frames are mostly roots a third (1,578), a fifth (1,365) or a step (542) away, and sevenths added (494).

## The representation and the rule

- **The engine records a held bass.** When a chord segment opens after a segment of another chord, and the lowest note of the slice before is the lowest note of the opening slice at the same pitch, the new segment keeps that note as its `held_bass`, with whether it began as a member of the first chord over it. The record is about the notes and the hypothesis, not a judgment, so it lives in the engine, and the slice hooks receive it from the slice after the opening on.
- **The rules decide what it means.** `chord.compatibility` and `chord.ornamental_dissonance` take a parameter `pedal_discount`: the share of the held bass's evidence, and that of its doublings below every other pitch class, set aside for a chord that leaves its pitch class out, while it is still the slice's lowest note. A chord that holds the note still counts it. Two switches narrow it: `pedal_from_chord_tone` asks that the note began as a member of the first chord over it, and `pedal_root_test` that the note does not complete the chord above it as its root, as G under B, D and F makes a dominant seventh.
- **It is causal.** The held bass is known at the change of chord, from the slice before and the slice of the change, and the discount begins on the slice after.

## Forms and results

The targeted kinds are `diagnose`'s roots a third, a fifth and a step away and the extra seventh, over the 4,242 frames above. F1 to F3 were fixed before measuring; F4 and F5 after reading F2's mechanism, and before measuring them. Each is benched with `bench --set tune --set agreement-tune` against round 28 at ec42ee1 (`runs/round28/base3.json`); figures are changes in points on `tune` with 95% intervals.

| form | full | chord | full eq | hard-class root | clear-class root |
|---|---|---|---|---|---|
| F1: any held bass, set aside fully | −0.08 [−0.16, −0.01] | −0.08 [−0.16, −0.01] | −0.04 [−0.13, +0.04] | +0.46 [+0.26, +0.66] | −0.16 [−0.22, −0.10] |
| F2: F1, begun as a chord tone | −0.08 [−0.16, −0.00] | −0.06 [−0.14, +0.00] | −0.03 [−0.12, +0.05] | +0.49 [+0.30, +0.68] | −0.15 [−0.22, −0.09] |
| F3: F2 at half | +0.01 [−0.04, +0.05] | +0.02 [−0.01, +0.06] | +0.02 [−0.02, +0.07] | +0.21 [+0.12, +0.32] | −0.01 [−0.03, +0.01] |
| F4: F2, not under its own chord as root | −0.07 [−0.15, +0.01] | −0.05 [−0.13, +0.02] | −0.03 [−0.12, +0.05] | +0.48 [+0.28, +0.68] | −0.13 [−0.19, −0.07] |
| F5: F4 at half | +0.01 [−0.03, +0.06] | +0.02 [−0.01, +0.06] | +0.03 [−0.02, +0.08] | +0.22 [+0.13, +0.32] | −0.01 [−0.02, +0.01] |

- **Accuracy fails in every form.** Full and chord never exclude zero above it; F1 and F2 lose full significantly.
- **The mechanism works where it aims and costs elsewhere.** Every form gains hard-class root, where the notes under the label do not spell the expert's chord, and the full forms lose the clear class by about a third as much. In `diagnose` (F2 against the same rules switched off, at 597b839), roots a fifth away fall by 526 frames, mostly dominants over a tonic pedal read as the tonic (V7 against I and V against I), but roots a third away rise by 637, with a new pair, V7 read as viio7: the held root of a dominant is set aside for its upper notes. Inversion rises by 929 and the missing seventh by 334.
- **The root test does not remove that cost.** F4 still reads V7 as viio7 in 2,509 frames, because a diminished seventh over the dominant's root makes a dominant minor ninth, which the vocabulary has no chord for.
- **At half the discount, the gain shrinks with the cost.** F5 changes 189 frames of full and 543 of full eq net, and both intervals reach zero. Its other checks: no corpus loses more than 0.30 (`tune-wirwtc`, −0.30 [−0.69, +0.04]); coverage at an equal number offered (2.913) does not fall on `agreement-tune` (key +0.06, chord +0.06, full +0.04 [−0.01, +0.09]); stability does not move (settled key changes −0.0001 [−0.0003, +0.0000], open +0.00). It is not masked: chord does not clearly improve, and numeral|key is unchanged.

## What the viewer shows

Screenshots are under `runs/round28/pedal/` (`base`, `f4`, `f5`), for the survey's pedal places R01, R11, R18, C10, C11 and C15.
- **C10** (Beethoven, WoO 73, m. 368) **turns right in root.** At the base the engine reads fifteen beats of B-flat major seventh over the pedal. With F5 it reads I, then V65 over the pedal's neighbour A, then I, where the experts write I, V and I. The inversion still differs.
- **R11** (Clara Schumann, Op. 13 no. 6, m. 4) **does not change**, as the cheap test predicts: both the expert's viio2/iii and the engine's IV64 hold the pedal A-flat, so nothing is set aside.

## Conclusion

Setting a held bass aside for the chords that leave it out lets the engine hear dominants over a tonic pedal, but the same freedom lets it hear the upper notes of a chord over its own held root as another chord. The pedal cannot be told from a held root by the notes and the chord alone: a diminished seventh over the dominant is both. A form that tells them apart would need what the experts use, the harmony at the pedal's two ends, which is heard only once the pedal ends and lies beyond the listener's two-quarter lag at the moment it would act. The representation stays in the engine, off by default, for a later attempt, such as one that charges a held bass only from the key layer, where the tonic and dominant are known.
