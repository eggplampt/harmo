# The key errors split by kind (round 24)

This record follows idea 1 of [inspection.md](inspection.md#1-split-the-key-errors-by-kind-and-judge-key-rules-on-the-part-that-is-error). `diagnose` now sorts the frames of the key group into kinds of key difference and marks the part of each that is labelling practice, as [measures.md](../measures.md#the-key-split) defines. This record gives what the split shows on `tune`, what a look at the scores found, and whether any kind is worth a key rule. No rule was changed.

The figures are those of branch `r24-key-split` at its first commit, on the engine of `round24` (8c34a24). RESULTS.md gives the current ones.

## What the split shows

The key group holds 15.3% of the frames of `tune`. Of it, 11.5 points are practice and 3.9 are error:

| kind | % of tune | key eq | same chord | error |
|---|---:|---:|---:|---:|
| pivot placement | 4.20 | 1.06 | 3.14 | 0 |
| applied chord against a key | 1.70 | 1.48 | 0.22 | 0 |
| parallel mode | 1.51 | 0.01 | 0.95 | 0.55 |
| key with no footing | 0.53 | 0.08 | 0.15 | 0.30 |
| other, same chord | 3.54 | 0.28 | 3.27 | 0 |
| other, chord differs | 3.87 | 0.84 | 0 | 3.03 |

- **The error part is almost all music where the chord differs as well as the key.** Pivot placement, applied chords and the other same-chord frames are practice by definition.
- **The reach of the pivot test does not matter for the error.** At 4, 8 and 16 quarter notes the error figures are the same, and only practice moves between pivot placement and the other kinds.
- **The largest error kind is a mixture.** Of the 3.03 points of "other, chord differs", 1.43 have the engine's key in the expert's labels within 8 quarter notes, a change of key placed elsewhere with a chord read differently near it; 0.65 more name the expert's root, differing in a seventh or an inversion. That leaves 0.96 points far from the expert's key and on another root, spread over every key relation (a fifth below 0.22, relative 0.21, other 0.19, a fifth above 0.12) and every collection.
- **A tonic six-four gives a key area its footing in `key.absent_tonic`, but not in the split.** If the split counted a tonic six-four as the area's tonic, the areas without a tonic would fall from 249 (2.08% of the frames, key right in 45%) to 128 (0.88%, key right in 31%). The areas whose only tonic is a six-four hold 1.2% of the frames, and the key is wrong in about 45% of them, against 16% in areas with a tonic in root position or first inversion.
- **About a fifth of the error part sounds one pitch class alone** (0.74 of the 3.9 points), and a quarter of the error in areas without a tonic.
- **Where the expert reads a dominant and the engine the key of that dominant** (V in C against a chord in G), the frames come to 1.24% of `tune`, but only 0.28 points are error: most name the same chord and count as practice. 14% of these frames lie in runs longer than 8 quarter notes.

## The places

Thirteen places were read with `tools/inspection/place.py`: the longest stretches of the largest error kinds.

| piece, measures | expert \| engine | kind | verdict |
|---|---|---|---|
| Beethoven, Op. 53/i, mm. 146–151 | c: V \| G: IV43 | other, chord differs | **wrong:** the dominant pedal before the recapitulation, heard as a key of G with a IV43 over the pedal |
| Beethoven, Op. 31 no. 2/i, mm. 155–158 | f: viio7, i \| D♭, A♭ | other, chord differs | **wrong:** keys read out of a single line |
| Monteverdi, Book 4 no. 2, m. 54 | d: I \| G: I | other, chord differs | label: the analysis ends at m. 49, and its last label is held over mm. 50–60 |
| Beethoven, Op. 14 no. 1/i, mm. 103–105 | E: I, V43 \| C: I, V7 | other, chord differs | label: the notes are C: V7–I; the engine is right |
| Beethoven, Op. 131/i, mm. 77–79 | A: vi6 … V65/IV \| D: viio … V7 | other, chord differs | defensible: thin counterpoint, a tonicization of D read as the key |
| Beethoven, WoO 69, mm. 255–257 | A: I \| c#: iv | other, chord differs | label: no A sounds under the experts' A: I; the engine's chords fit the notes |
| Beethoven, Op. 130/i, mm. 57–59 | G♭: I6, V, iii \| b♭: VI | other, chord differs | **wrong:** the second group in G♭ read as VI of B-flat minor; the listener held G♭ at the moment |
| Beethoven, Op. 90/i, mm. 104–107 | C: V7 \| G: I, IV, It6 | other, chord differs | **wrong:** a chromatic wedge over a prolonged dominant of C, read as passing chords in G |
| Beethoven, Op. 127/i, mm. 155–157 | E♭: V7 \| A♭: V7 | other, chord differs | label: an E-flat seventh chord sounds, not the expert's B-flat seventh |
| Beethoven, Op. 18 no. 3/iv, mm. 41–45 | A: i, viio7 \| a: i64, V7 | parallel mode | practice: the expert writes the minor tonic in A major, over a dominant pedal |
| Beethoven, Op. 13/i, mm. 143–146 | g: V7, viio64/V \| G: V | parallel mode | practice: neighbour chords over a dominant pedal, and the mode of a dominant |
| Beethoven, Op. 131/v, mm. 32–36 | g#: i \| E: I64, V | key with no footing | **wrong:** a single line G#–B read as E: I64 with no E sounding |
| Beethoven, Op. 18 no. 5/i, mm. 79–82 | E: I, vi \| A: V7, V/vi | key with no footing | defensible in m. 79 (the D is a seventh); **wrong** from m. 80, where a unison C# is read as a C-sharp major chord |

Of the nine places of "other, chord differs", four are wrong, one defensible and four are faults in the labels. The four wrong places are of two sorts that recur in [inspection.md](inspection.md): a prolonged dominant heard as the key of the dominant (Op. 53, Op. 90), and keys read out of a single line (Op. 31 no. 2; Op. 131/v and Op. 18 no. 5 among the areas without a tonic). Op. 130 is a reading that later listening spoils.

## Which kind to target

**No kind is both mostly error and large.** Parallel mode has 0.55 points of error, but both places read were practice, and on `tune` its ratio in the departures table (1.1, 0.7 to 2.3) reaches 1, so the Second analyst check would apply to any rule aimed at it. Of the key kinds in that table, it is the only one whose interval reaches 1; "a fifth below", "a fifth above", "relative", "other" and both tonicization kinds lie above it. "Other, chord differs" is large, but it mixes key-change placement, chord errors in a key that is practice, labels that do not fit, and a thin core of real errors with no common cause.

**The best-defined candidate is the key with no footing,** 0.30 points of error (0.37 with the parallel-mode frames in those areas), most of the places read wrong. Two things let these areas stand:
- `key.absent_tonic` counts a tonic chord in any inversion as the area's tonic, so an area whose only tonic is a six-four is never charged. In Op. 131/v that six-four is read out of a single line in which the tonic never sounds. Kostka, Payne and Almén write that the cadential six-four "does not represent a tonic triad" (2023, p. 135), and Caplin reads it as an embellished dominant (*Cadence*, pp. 23, 59). Counting only a tonic in root position or first inversion is a model fix to the existing rule, causal as the rule is now. The areas at stake hold 1.2% of the frames, with the key wrong in about 0.54 points and error in about 0.13.
- The rule charges a fixed amount when the area is left, whatever its length, so a long area without a tonic costs no more than a short one.

The other cause, chords and keys read from a single line or a unison, is a fault of the chord layer and is better addressed there.

## A tonic six-four gives no footing

**The change.** `key.absent_tonic` counts a tonic chord as the area's footing only in root position or first inversion, not as a six-four, so that its test agrees with the split's.

**Targeted before benching:** the error part of "key with no footing" on `tune`, 4,041 frames (0.30%) on the baseline of `round24` at 0820217. The areas whose only tonic is a six-four hold about 1.2% of the frames, with the key wrong in about 0.54 points and error in about 0.13, so about 1,700 error frames are at stake. The other key kinds serve as guards.

**Rejected.** On `tune`, against the same baseline:
- **The targeted kind falls, but the error only moves.** The error part of "key with no footing" falls from 4,041 to 3,356 frames and parallel mode's from 7,337 to 7,165, but "other, chord differs" rises from 40,391 to 41,469, so the error part of the key group grows by 221 frames. The areas without a tonic fall from 249 to 188, and the key is right in fewer of those that remain (41.6% against 45.1%). Charging the six-four areas drives the reading into other keys that are no better, often with another chord.
- **Accuracy:** full +0.01 [−0.06, +0.12], full eq −0.02 [−0.07, +0.03], key eq −0.02 [−0.08, +0.04], chord −0.02 [−0.04, −0.00]; key now −0.05 [−0.10, −0.01] and full now −0.04 [−0.07, −0.01] fall. No gain.
- **No corpus harmed:** fails. Full on the When in Rome pieces (`tune-wir`) falls by 0.08 [−0.17, −0.00].
- **Coverage** at equal n, both offered: key −0.27 [−0.71, +0.00], full −0.06 [−0.18, +0.02], chord +0.01 [−0.05, +0.08].
- **Stability:** the share of open frames falls by 0.18 points [−0.25, −0.10]; settled key changes per bar do not change.

A tonic six-four in a new key is, more often than the split assumed, the start of a real arrival there, so the rule is better left counting it. The code was left as it was.
