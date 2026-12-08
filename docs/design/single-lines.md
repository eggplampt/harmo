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
