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

## A line's notes count for less as chord evidence (accepted)

**Idea.** The two trials above changed `chord.implied_harmony`, whose charge is small; the chord a line is read as is decided by `chord.compatibility` and `chord.ornamental_dissonance`, which count a note of an unaccompanied line as the same evidence as a note of a sounding chord. So one lone note can choose the chord: a lone Db makes a Db major chord in Op. 31/2/i m. 155, and in Op. 131/v m. 32 the line G#–B, with its long B, makes E major outscore G-sharp minor. The sources say a line's pitches do not uniquely identify its chords and context decides (Temperley 2001, p. 160); naming nonchord tones in a melody alone is arbitrary (Kostka, Payne and Almén 2023, p. 213); and where the texture thins to a line, the harmony before it continues (Caplin, p. 468).

**Change.** In a slice where only one pitch class sounds (`Slice::is_single_line`, which covers a single line and a unison), each rule's score is multiplied by a line weight below 1, so that the chord held from before, `chord.implied_harmony` and the other rules decide more.

**Target, written before benching.** The chord error of the single-line and unison textures, 1.50 and 0.78 points of `tune` (about 20,100 and 10,500 frames), with their key error, 0.40 and 0.25 points (about 5,400 and 3,400 frames), as a side target.

**Forms tried**, against `round25` at 62aeeb9, on `tune` (95% intervals):

| line weight | full | chord | full eq | stability: away from the analysts' key-change rate | worst corpus (full) |
|---|---|---|---|---|---|
| both rules 0.5 | +0.04 [-0.09, +0.17] | +0.06 [-0.06, +0.17] | +0.07 [-0.05, +0.20] | +0.0010 [+0.0005, +0.0016] | -3.70, variations_and_grounds |
| both rules 0.25 | -0.08 [-0.31, +0.12] | -0.09 [-0.30, +0.10] | +0.01 [-0.20, +0.21] | +0.0015 [+0.0007, +0.0023] | -9.94, variations_and_grounds |
| both rules 0 | -1.08 [-1.43, -0.78] | -1.18 [-1.54, -0.88] | -0.93 [-1.27, -0.64] | +0.0020 [+0.0012, +0.0029] | -18.05, variations_and_grounds |
| dissonance 0.75 | +0.01 [-0.03, +0.04] | +0.01 [-0.03, +0.05] | +0.02 [-0.02, +0.07] | +0.0003 [+0.0001, +0.0006] | -0.65, variations_and_grounds |
| dissonance 0.5 | +0.07 [-0.00, +0.15] | +0.08 [+0.01, +0.16] | +0.11 [+0.03, +0.19] | +0.0006 [+0.0003, +0.0009] | -1.30, variations_and_grounds |
| dissonance 0.25 | +0.04 [-0.06, +0.13] | +0.03 [-0.07, +0.12] | +0.08 [-0.02, +0.17] | +0.0011 [+0.0007, +0.0016] | -3.12, variations_and_grounds |
| compatibility 0.75 | +0.01 [-0.06, +0.09] | +0.01 [-0.05, +0.06] | -0.00 [-0.07, +0.08] | +0.0001 [-0.0002, +0.0005] | -0.71, variations_and_grounds |
| **compatibility 0.5** | +0.03 [-0.09, +0.15] | **+0.11 [+0.02, +0.22]** | -0.00 [-0.15, +0.13] | +0.0004 [-0.0001, +0.0008] | -0.97, variations_and_grounds |
| compatibility 0.25 | +0.09 [-0.02, +0.22] | +0.15 [+0.01, +0.30] | +0.08 [-0.04, +0.21] | +0.0004 [-0.0001, +0.0009] | -1.95, variations_and_grounds |
| compatibility 0.5, dissonance 0.75 | +0.06 [-0.04, +0.17] | +0.10 [+0.00, +0.19] | +0.08 [-0.03, +0.19] | +0.0003 [-0.0001, +0.0008] | -1.62, variations_and_grounds |
| compatibility 0.75, dissonance 0.5 | +0.05 [-0.05, +0.14] | +0.08 [-0.01, +0.16] | +0.11 [-0.00, +0.20] | +0.0009 [+0.0005, +0.0014] | -2.40, variations_and_grounds |

Lowering the weight of a line in `chord.ornamental_dissonance` lets a line run through notes outside the held chord at less cost, so the engine holds keys longer: every form that lowered it moved settled key changes per bar away from the analysts' rate, and so fails Stability. Applying the weight only once a chord had been heard, since a piece that opens on a line has nothing to hold, changed no figure by more than 0.01 (dissonance 0.5 and 0.25, compatibility 0.5): openings on a line are too rare to matter, so the simpler form was kept.

**Kept: `chord.compatibility` at line weight 0.5.** The checks, on `tune` against the base run:
- **Accuracy passes** on the targeted layer measure: chord +0.11 [+0.02, +0.22]. Full +0.03 [-0.09, +0.15] and key -0.04 [-0.17, +0.07] do not move significantly.
- **No corpus harmed passes**, barely: the single piece of variations_and_grounds, 60% of it a single line, loses 0.97 full; haydnsun loses 0.61 [-1.47, +0.10].
- **Coverage passes.** Rerun at an equal mean offered (chord margin 2.45, joint margin 1.72): chords by layer +0.02 [-0.90, +0.67] at 3.001 offered (3.003 before), keys by layer +0.24 [-1.10, +1.33] at 2.032 (2.030), full in the joint list -0.34 [-1.23, +0.30] at 2.889 (2.891).
- **Mechanism passes.** Chord accuracy in single lines rose from 61.9% to 62.9% (about 1,070 frames) and fell in unisons from 58.7% to 58.5% (about 100 frames); with between-chords music, +0.2 points, the texture of one pitch class holds about 1,080 of the 1,480 frames gained in chord, about 73%. The chord error of single lines fell from 1.50 to 1.47 points and their key error from 0.40 to 0.35; unisons' chord error rose from 0.78 to 0.79 and their key error from 0.25 to 0.27.
- **Not a convention** does not apply, since the change is not kept for a full gain; full eq is flat, -0.00 [-0.15, +0.13].
- **Second analyst** does not apply: the departures it targets, roots a third, a fifth or a step away, have ratios well above 1. The change gains against the second analyst anyway: full eq +0.26 [+0.02, +0.48], main less second -0.05 [-0.20, +0.09].
- **Stability passes:** away from the analysts' rate +0.0004 [-0.0001, +0.0008]; open share -0.04 [-0.15, +0.06].

On `agreement-tune`, full +0.24 [-0.09, +0.57], chord +0.18 [-0.08, +0.44] and full eq +0.35 [+0.03, +0.68].

**At the places that prompted it.** Op. 131/v mm. 32–36 now read G-sharp minor (E: iii) under the line, the expert's chord, though still in E rather than g#. Op. 18/5/i m. 80 no longer joins the unison C# to the next bar's E#°7: it reads A: I6, still not the expert's C-sharp minor. Op. 31/2/i m. 155 still reads a Db major chord: the expert's f: viio7 contains Db too, so a weaker line does not decide between them.

## Where the key error of single lines is decided, and line notes weighed by the beat (rejected)

**What decides the key on a line.** Before changing a key rule, the key-wrong time inside every stretch of `tune` where one pitch class sounds for a quarter note or more was sorted by where the difference arose. This was a rough count, made from the engine's final top reading and the score's notes, with key eq ignored, so it includes labelling practice:
- **Most of it is inherited (about 1.2 points of `tune`, two thirds).** The key was already wrong when the line began, and neither the engine nor the expert changed key inside it. The line holds the key, as the experts do, and the error comes from the music before it.
- **The rest is split between the two directions.** The expert changes key inside the line while the engine holds, about 0.29 points (Beethoven, Op. 59 no. 2/iv, mm. 93–97, where the expert hears C major from the line's C natural); the engine changes key while the expert holds, about 0.23 points (Op. 95/i, m. 49, a unison D major scale; Op. 59 no. 2/iv, m. 260). Both change to different keys in 0.04 points.
- **Neither candidate form fits.** Of the 181 changes of key in the engine's top reading that open on a line, the expert's key at that point is the engine's new key in 92 and the old key in 57. Of the 95 whose new tonic does not sound in the line's first two quarter notes, the expert takes the new key in 47 and holds the old in 31. Many of these are parallel-mode changes over a line that sounds no third (G minor to G major in Op. 31 no. 1/i, m. 166). Charging a change of key whose tonic does not sound in the line, as unconfirmed, would work against the experts more often than for them. A test of whether the line brings in a tone outside the old key, after Kostka, Payne and Almén (2023, p. 322), divides the same way: of 61 changes over a line wholly within the old key's scale, the expert takes the new key in 33 and holds the old one in 20.
- **The places read.** Op. 31 no. 2/i, m. 91 (a unison G after A minor, read as G: I) and Op. 127/iv, m. 68 (an octave line Eb–E–G read as E-flat: I, where the expert holds B-flat: viiø43/V) are changes of key on a line; Op. 131/v, m. 32 (E: I64 for a line G#–B) holds the key of E heard before; Op. 90/i, m. 167 (the expert's C: I64 on a unison G) is a label that the notes do not yet support.

**Change tried.** The form with the most support was to weigh a line's notes by their metrical position, giving extra weight to pitches at structurally important points, as Temperley suggests for melodies (*Music and Probability*, pp. 63–64). In `key.segment_profile`, a note of a single-line or unison slice counted toward the measure's set of pitch classes only if it began on a beat (metric level 2 or stronger); notes of chordal slices counted as before. The rule stayed causal: it reads the same measure and look-ahead as before.

**Target, written before benching.** The key error of the single-line and unison textures, 0.40 and 0.25 points of `tune` (about 5,400 and 3,400 frames), of which the count above puts about a third inside the lines themselves.

**Result.** Rejected. Changes on `tune` against `round25` at 62aeeb9, with 95% intervals:
- **Accuracy fails.** Full -0.06 [-0.14, +0.02], key -0.02 [-0.13, +0.09], chord -0.05 [-0.10, -0.00], full eq -0.08 [-0.18, +0.01], key eq -0.05 [-0.15, +0.04], key now -0.08 [-0.17, +0.01], full eq now -0.08 [-0.16, -0.02]. On `agreement-tune`, full -0.09 [-0.43, +0.25].
- **No corpus harmed fails.** On `tune-bps`, key now -0.48 [-0.80, -0.14], full now -0.38 [-0.64, -0.13] and full eq -0.39 [-0.84, -0.03]; on `tune-haydnsun`, key now -0.26 [-0.52, -0.03].
- **Mechanism fails.** The single line's key error went from 0.40 to 0.41 points and the unison's stayed at 0.25; key accuracy on single lines fell from 85.7% to 85.3%.
- **Coverage** did not rise: offered -0.05 [-0.12, +0.02]; the key was offered within a beat less often, -0.19 [-0.34, -0.06].
- **Stability** held on `tune`: settled key changes per bar moved +0.0003 [-0.0002, +0.0008] away from the analysts' rate, and the open share +0.04 [-0.06, +0.15].

Leaving out a line's notes off the beat removes the chromatic tones that announce a new key as often as passing tones that do not, so the key layer reads less from the line rather than better. The code was reverted.

**What this leaves.** The key error measured on single lines and unisons is mostly the key error of the music before them, carried through the line as an expert would carry it. It is better attacked where it arises than in a rule about lines.

## First and second endings heard back to back (not built)

The viewer showed Op. 18 no. 5/i heard with its first and second endings back to back, an order no performance plays: a listener entering the second ending has just heard the end of the repeated section. A probe on branch `r25-volta-probe` read the volta brackets of the scores and measured the music they affect on `tune`. Later endings hold 0.12% of the frames and the first two bars after a first ending without a second bracket 0.07%. The engine does no worse at the start of a later ending than elsewhere (full 70.1% against 59.9%, key 81.7% against 83.3%), and of four places read only one, Op. 18 no. 5/i, takes its error partly from the first ending. Righting every wrong frame there would add about 0.08 points of full, too little to show on a bench, so no change was built. The score reader still reads endings as written.

## Key errors carried into lines, and where they begin (round 26)

Round 25 found that about two thirds of the key error on single lines and unisons is inherited from the music before the line. This round looked for where that error begins, to decide whether one rule is responsible.

**Method.** `harmo probe-line-origins --set tune` takes every frame of a single line or unison (one pitch class, a quarter note or more) whose top-reading key differs from the main analyst's. It walks back to the **origin**, the first frame of the run over which the top reading holds that key and the analyst another, and gathers the frames by origin. A frame is **carried** when its origin lies before the stretch it is in. For each origin the probe records:
- how it arose: the top reading changes key there (**engine moved**), or the analyst changes key and the top reading holds its own (**expert moved**);
- how the two keys relate, as `diagnose` sorts key errors;
- the texture of the origin's slice;
- what the listener held there: the leader of the beam two quarter notes after the origin, the offer lag, and each rule's share of its score gap to the best hypothesis holding the analyst's key, as `analyze --json` gives for key rivals.

**Most carried error is practice.** Carried frames come to 16,640 frames, 1.24 points of `tune`, which matches round 25's rough count. Of these, key eq credits 0.34 points and the two readings name the identical chord in 0.48 points. **Only 0.37 points (5,024 frames) is the key split's error part.** The key error that arises inside the lines is 0.25 points (3,305 frames), so the inherited share of real error is about 60%.

**The real carried error comes from many places.** It comes from 245 origins in 133 pieces, and the 50 largest hold only 52% of it.
- **By relation:**
  - parallel mode 24% (37 origins);
  - other 18% (47);
  - the analyst tonicizes where the engine modulates 17% (47);
  - subdominant 16% (40);
  - relative 9% (32);
  - the engine tonicizes where the analyst modulates 9% (18);
  - dominant 7% (24).
  
  Even the parallel kind splits both ways: the engine reads major where the analyst reads minor in 0.06 points, and the reverse in 0.03.
- **By texture:** 71% of it begins in chordal music, 17% in a single line, 7% in a unison and 5% in a brief line between chords.
- **By what the listener held at the origin:**
  - The engine moved but the listener led the analyst's key: 36% (84 origins).
  - The engine moved but the listener led a third key: 27% (43).
  - The analyst moved and the listener held the old key: 27% (82).
  - The engine moved and the listener led the wrong key: 8% (30).
  
  So in about two thirds of it, the wrong key at the origin was not what the listener heard there. The final reading placed it there later, when the path through it overtook the others: before the line in about 27% of the error, as the line began in 8%, and during or after the line in 29%. Inside the lines, the reading held at the moment has the analyst's key in only 609 of the 5,024 frames, so the listener is wrong there too by the time the line sounds.
- **By rule,** where the listener led the wrong key at the origin:
  - **Where the analyst moved and the listener stayed:** `key.modulation`, the cost of a change of key, leads in 799 frames (45 origins, 0.06 points). In 485 frames (29 origins) no hypothesis holding the analyst's key was left in the beam.
  - **Where the engine moved:** `function.diatonic_preference` leads in 216 frames (19 origins). No other rule leads in more than about 90.

**What the places show.** Nine origins were read: the five largest and four chosen at random. Six of them were also opened in the viewer. Op. 7/i m. 137 was read as text, as were two random ones that carry only 8 and 4 frames: Purcell Z. 807 m. 161, a brief turn to E-flat that the engine hears inside G minor, and Haydn Op. 20/1/ii m. 21, a V7/IV that the engine hears as a move to E-flat four bars before the analyst does. The places show as many causes as there are places:
- **Op. 81a/i m. 174 (188 frames).** A B-flat chord with C-flat over it is V of E-flat minor, and E-flat minor follows. When the E-flat arrives, the listener moves to E-flat major. The chord layer had heard m. 174 as B-flat major without its C-flat. It then keeps E-flat major under the E-flat minor arpeggios as `Eb: i` and `Eb: bIII`. Here the mode is wrong.
- **Op. 90/i m. 96 (124 frames).** After a chain of diminished sevenths, D7 goes to G7. The analyst hears V7/V and a long V7 of C; the engine hears D7–G as V7–I in G. This is a reading of a dominant prolongation that the listener could fairly hold until C arrives.
- **Op. 7/i m. 137 (116 frames).** Four bars of G7 lead to C minor. The analyst reads c: V7; the engine reads `Eb: V7/vi`, so one side tonicizes where the other modulates. At the moment the listener held `Bb: V7/ii`.
- **Op. 2 no. 3/i m. 91 (110 frames).** G major turns into G7 and then C minor. The engine takes C major with a minor tonic, `C: i6`, where the analyst writes c. At the moment the listener held G with V2/IV, and C major overtook it two quarter notes later.
- **Op. 18 no. 5/i m. 79 (80 frames).** The analyst hears E major with a passing D natural; the engine hears E7 as V7 of A. The wrong key took over only when the unison C# of m. 80 sounded. This is round 25's case of a unison read with the chord after it.
- **Op. 81a/i m. 82 (32 frames).** The analyst reads an augmented sixth, Ger65 in E-flat; the engine spells it as C-flat 7 and reads `fb: V43`. The difference is enharmonic.
- **K. 533/i m. 155 (8 frames).** The analyst reads A-flat and D-flat as ♭VI in F; the engine modulates to D-flat. One side tonicizes where the other modulates.

Screenshots of the final reading and of the moments are in `runs/round26/shots/r26-origin-*.png`.

**Decision: no change.** No single cause with one responsible rule accounts for much of the carried error. The largest group with a common rule is `key.modulation` holding the old key where the analyst modulates. It covers 0.06 points of `tune`, spread over 45 origins and six key relations. That rule is the cost of every change of key, and the Stability check guards its weight. Changing it for 0.06 points would be a global change judged on a target smaller than the bench can resolve. The parallel-mode origins are the largest relation, but they split both ways and among causes: a chord layer that drops a C-flat, and a minor tonic written in a major key, as the analysts themselves sometimes do (K. 533/i m. 153, `F: i`). No variant was benched.

**What this leaves.**
- The key error carried into lines is better counted as **0.37 points of real error**, not the 1.2 points measured with key eq ignored.
- It is the ordinary key error of the music before the line. That error has the same mixture of causes as key error elsewhere, so it is best attacked by kind, wherever it falls, rather than through lines.
- About two thirds of it is placed by the final reading rather than heard at the origin. Work on the moment reading, or on how a later path rewrites an earlier key, would reach more of it than a rule at the origin.
