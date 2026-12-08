# Single lines and unisons (round 25)

`diagnose` reports the music where one pitch class sounds, by texture ([measures.md](../measures.md)). On `tune` it holds about a fifth of the real key error and about a fifth of the chord error. This record gives the changes tried on it and what came of them.

## A line note that contradicts the held chord (rejected)

**Idea.** A listener holds the harmony under a single line only until the line contradicts it, and a single line modulates by bringing in tones of the new key that are not in the old (Kostka, Payne and Almén 2023, p. 322). In the viewer, Mozart K. 533/i m. 59 holds C major under the scale E-flat–D–C–B-flat–A-flat–G, where the expert reads C minor: the E-flat alters the held chord's third and costs nothing. The changes made a line note that is a chromatic alteration of a member of a chord (the same letter with another accidental, as E-flat is to C major) count against that chord, inside `chord.implied_harmony`.

**Target, written before benching.** Chord error in the single-line and unison textures: 1.50 and 0.78 points of `tune` (about 20,000 and 10,500 frames), with the single-line key error, 0.40 points (about 5,400 frames), as a side target.

**Forms tried**, each against `round25` at d6e2b71 (`--compare` against the base run):
1. In the comparison that repays a change on a line, an altered member counts against a chord, for both the old chord and the new: tune full -0.00 [-0.02, +0.01], chord -0.01 [-0.02, +0.00], full eq +0.00 [-0.01, +0.02].
2. The same, for the old chord only, as the listener's held harmony: tune full -0.00 [-0.01, +0.01], chord -0.00 [-0.02, +0.01], full eq +0.00 [-0.01, +0.01].
3. A slice charge, at the rule's weight, on a chord for each quarter note of a single line that alters one of its members, whether the chord is held or new: tune full +0.00 [-0.02, +0.03], key -0.03 [-0.05, -0.01], chord +0.02 [-0.00, +0.04], full eq -0.02 [-0.05, +0.01]; chord coverage by layer on `tune` fell -0.11 [-0.22, -0.01].

**Result.** No form moved accuracy; the third lowered key accuracy and chord coverage. In `diagnose` the third form left the textures where they were: single line chord 61.9 → 62.1%, unison 58.7 → 58.7%; single line key error 0.40 → 0.42 points. K. 533 m. 59 still reads C: I64 under the line. At the rule's weight of 0.25, the charge for a few altered notes is small beside the other costs of a change of chord, and raising it to flip such places would be tuning to them. The code was reverted.

**Why Op. 59/2/iv mm. 93–97 lies outside this idea.** There the line B–C–D keeps B minor with C natural, but C natural alters no member of the B minor triad: it contradicts the key's C-sharp, and the chord layer does not see the key. A fix there belongs to the key layer, which already counts C natural among the measure's pitch classes in `key.segment_profile`; what holds B minor is `key.modulation`'s cost of a change.
