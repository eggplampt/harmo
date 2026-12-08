# Single lines and unisons (round 25)

This record covers changes tried on music where only one pitch class sounds: a single line over rests, or a unison passage. `diagnose` splits this music by texture in the table "one pitch class sounding, by texture". On `tune` the single line holds 8.0% of the frames and the unison 3.8%. Between them they hold 0.65 points of the key split's error part and 2.28 points of the chord error (key right, chord differs, analysts agree, no full eq credit).

## A chord heard only when the line outlines it (rejected)

**Idea.** The viewer showed the engine reading a whole chord out of one note: in Beethoven's Op. 31/2/i, mm. 155–158, a lone Db after a C major chord becomes a Db major chord and a change of key; in Op. 18/5/i, m. 80, a unison C# is read as a C-sharp major chord. In a single line, a listener hears a new chord when the line arpeggiates it, moving between two of its tones (Kostka, Payne and Almén 2023, p. 189; Burstein and Straus, p. 125), and a bare arpeggiation without a change of bass sounds as an anticipation rather than the harmony itself (Rothstein, p. 20). Otherwise the harmony already heard continues (Caplin, p. 468; Temperley 2001, pp. 159–160).

**Change.** `chord.implied_harmony` already charges a new segment that opens on a single line, and repays it, as the segment closes, by how much better the line's first two quarter notes fit the new chord than the old. The change scaled that repayment by how fully the line outlines the new chord, counting the distinct tones of the chord that the line sounds over those two quarter notes. Three forms were tried:
- **A:** two distinct tones earn the full repayment, one earns half.
- **B:** two distinct tones earn the full repayment, one earns nothing.
- **C:** as B, but the root alone also earns the full repayment.

**Target, written before benching.** The chord error of the single-line and unison textures, 2.28 points of `tune` (about 30,600 frames), and their key error, 0.65 points (about 8,700 frames).

**Result.** No form improved anything. Changes on `tune` against `round25` (d6e2b71), with 95% intervals:

| form | full | chord | full eq | key | worst corpus (full) |
|---|---|---|---|---|---|
| A | -0.03 [-0.07, +0.01] | -0.03 [-0.06, +0.01] | -0.02 [-0.06, +0.02] | -0.01 [-0.05, +0.02] | -0.14, wirwtc |
| B | -0.05 [-0.10, +0.00] | -0.05 [-0.09, +0.01] | -0.03 [-0.09, +0.03] | -0.00 [-0.05, +0.06] | -0.20, haydnsun |
| C | -0.08 [-0.12, -0.04] | -0.06 [-0.09, -0.02] | -0.08 [-0.12, -0.05] | -0.02 [-0.06, +0.02] | -0.45, variations_and_grounds |

- **Accuracy fails for every form.** No interval lies above zero, and C loses full significantly.
- **Mechanism fails: the targeted texture rows hardly move.** Chord accuracy on single lines went from 61.9% to 62.0% (A, B) or 61.7% (C), and on unisons from 58.7% to 58.5%, 58.1% and 58.3%. Their key error and chord error stayed within 0.01 points.
- **Stability fails for B.** Settled key changes per bar moved away from the analysts' rate by +0.0005 [+0.0002, +0.0008]. C raised the open share by +0.04 [+0.02, +0.07] with no gain in key now.
- **Coverage did not fall.** Keys offered by layer rose under A (+0.41 [+0.12, +0.73]) and B (+0.88 [+0.09, +1.56]) at an equal mean offered.

A probe of form B with the rule's weight raised from 0.25 to 0.5 raised chord accuracy on single lines by 0.8 points but lost full by 0.13 [-0.24, -0.01] on `tune` overall, so a larger charge does not rescue the idea.

**Why it fails.** The rule's charge is small (weight 0.25), and at the places that prompted it other rules decide the reading. At Op. 31/2/i the expert's chord, f: viio7, contains the lone Db, so holding C major is no better a reading than Db major: the chord layer must choose a chord that contains the sounding note, and `chord.compatibility` decides which. At Op. 18/5/i the C-sharp major chord comes from a segment that opens on the unison and runs on into the next bar's E#°7 chord, so the E# that makes the chord major is sounded by the following chord, not the line. Limiting the line's evidence does not reach a segment that joins a unison to the chord after it. That would need a change to how a segment's tones are weighed, which was not tried here.

The rule was left as it was. Its citation of Temperley was corrected to pp. 159–160.

## A line note that contradicts the held chord (rejected)

**Idea.** A listener holds the harmony under a single line only until the line contradicts it, and a single line modulates by bringing in tones of the new key that are not in the old (Kostka, Payne and Almén 2023, p. 322). In the viewer, Mozart K. 533/i m. 59 holds C major under the scale E-flat–D–C–B-flat–A-flat–G, where the expert reads C minor: the E-flat alters the held chord's third and costs nothing. The changes made a line note that is a chromatic alteration of a member of a chord (the same letter with another accidental, as E-flat is to C major) count against that chord, inside `chord.implied_harmony`.

**Target, written before benching.** Chord error in the single-line and unison textures: 1.50 and 0.78 points of `tune` (about 20,000 and 10,500 frames), with the single-line key error, 0.40 points (about 5,400 frames), as a side target.

**Forms tried**, each against `round25` at d6e2b71 (`--compare` against the base run):
1. In the comparison that repays a change on a line, an altered member counts against a chord, for both the old chord and the new: tune full -0.00 [-0.02, +0.01], chord -0.01 [-0.02, +0.00], full eq +0.00 [-0.01, +0.02].
2. The same, for the old chord only, as the listener's held harmony: tune full -0.00 [-0.01, +0.01], chord -0.00 [-0.02, +0.01], full eq +0.00 [-0.01, +0.01].
3. A slice charge, at the rule's weight, on a chord for each quarter note of a single line that alters one of its members, whether the chord is held or new: tune full +0.00 [-0.02, +0.03], key -0.03 [-0.05, -0.01], chord +0.02 [-0.00, +0.04], full eq -0.02 [-0.05, +0.01]; chord coverage by layer on `tune` fell -0.11 [-0.22, -0.01].

**Result.** No form moved accuracy; the third lowered key accuracy and chord coverage. In `diagnose` the third form left the textures where they were: single line chord 61.9 → 62.1%, unison 58.7 → 58.7%; single line key error 0.40 → 0.42 points. K. 533 m. 59 still reads C: I64 under the line. At the rule's weight of 0.25, the charge for a few altered notes is small beside the other costs of a change of chord, and raising it to flip such places would be tuning to them. The code was reverted.

**Why Op. 59/2/iv mm. 93–97 lies outside this idea.** There the line B–C–D keeps B minor with C natural, but C natural alters no member of the B minor triad: it contradicts the key's C-sharp, and the chord layer does not see the key. A fix there belongs to the key layer, which already counts C natural among the measure's pitch classes in `key.segment_profile`; what holds B minor is `key.modulation`'s cost of a change.
