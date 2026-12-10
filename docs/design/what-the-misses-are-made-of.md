# Diagnosis: what the remaining misses are made of

*Round 58. A diagnosis on `tune`, not a change to the engine. The figures are those of the engine at 79f5132, before this round's label corrections, judged as `bench` judges them, two bars (8 quarter notes) after each moment.*

## Summary

Over rounds 46 to 57 the gain from each kept change shrank to half a point or less, the last two rounds kept nothing, and the readings offered per moment rose from 1.41 to 1.84. This round sorted every moment the engine misses on `tune` by its cause, to see what the gap is made of before choosing the next rounds.

Two kinds of miss were sorted:
- **The experts' shared reading is not offered:** where two experts give the same label and no reading offered is right or written differently. This is 9.85 points of the 265,118 frames where experts agree on `tune` (90.15% kept), and 7.63 points on `agreement-tune` (92.37% kept), which leaves out the TAVERN variations.
- **Nothing acceptable is offered:** where no reading offered is right, written differently or defensible. This is 7.39% of `tune`'s 1,342,170 labelled frames.

The main findings:
- **The largest single cause is that the search forgets.** About 28% of the missed shared readings, and 35% of the moments with nothing acceptable, were offered two quarter notes after the moment and are gone two bars later. A wider search keeps only a tenth of them back. Almost all of them are lost because a new chord follows only the best hearing of the music before it, so a slightly weaker hearing of the last few beats disappears at the next change of chord.
- **The engine's own errors are mostly in the chord, not the key.** Where the experts agree, the closest reading offered has the key right and the chord wrong in 70% of the missed frames. Judges found the chord errors scattered over many causes: an ornament taken for a chord tone or the reverse, an arpeggiated bass, a lone melodic line, an augmented sixth whose characteristic note is heard as passing. No single rule or weight covers them, which fits the run of rejected trials on `chord.ornamental_dissonance`.
- **About half of "nothing acceptable" is not wrong.** Judges reading the notes found that a teacher would accept one of the readings offered at about 55% of these moments (weighted by frames), and that at about 40% a listener could not tell yet what the chord was: a bare octave, a unison line, two voices in tenths. The figure is a ceiling on what is wrong, as measures.md says, and much of what is left under it is not a fault of the engine.
- **The TAVERN analyses carry label errors that the checks count as misses.** TAVERN's pieces lose 12.5% of their shared reading against 7.6% on `agreement-tune`, and they make up 46% of the frames where experts agree on `tune`. Several of the cadences of K. 455, WoO 71, WoO 68, K. 354 and Op. 34 are labelled a beat or an event early. Three corrections were made this round.
- **The checks steer rounds toward patching the list of offers.** Of the changes kept since round 42, seven add a special rule for what to offer after the first reading. Each passes the two-to-one rule on its own, but together they raised the readings offered per moment and the unexplained ones with them, and they treat the symptom of the forgetting above rather than its cause.

## How the misses were sorted

Each missed frame was given the first cause in this order that applies to it. The causes are worked out from runs of the engine, not from judgment; a sample of each was then judged by reading the notes ([below](#what-the-judges-found)).

1. **Label error, labelfit run:** the frame lies in a run of labels that `harmo labelfit` finds fitting the notes much better moved in time or read in another key. These are only candidates: most turn out to be chance matches in repeated music.
2. **Convention not credited:** a reading offered has the key right (or written differently) and the chord right (or written differently), but the label as a whole is neither. Most are TAVERN's way of writing a chord of the tonicized dominant, such as I/V or ii/V in C, where the engine writes V or vi.
3. **Within a beat:** the expert's exact label is offered within a quarter note of the frame, so the engine hears the expert's chord but changes to it at another moment. Where the expert's chord holds at most a third of the pitch classes sounding at the frame, it is counted as **label error, misplaced by up to a beat**; otherwise as **chord change placed up to a beat off**.
4. **Offered at the time, lost two bars on:** an acceptable reading (for the shared reading, one right or written differently) is offered two quarter notes after the moment (`--settled-lag 2`) and not two bars after it.
5. **Offered only after more than two bars:** offered 16 or 64 quarter notes after the moment, and neither at 2 nor at 8.
6. **Dropped by the search limits:** offered two bars on by a search with a beam of 400, a beam margin of 6, 96 candidates per slice and no limit on chord hypotheses.
7. **Label suspect, notes contradict it:** the expert's chord holds at most a third of the pitch classes sounding, and the reading offered first holds all of them.
8. The rest, by the closest reading offered: **chord wrong, key right**; **key wrong, chord right**; **key and chord wrong**.

The scripts that did this are not part of the repository; the frame tables they read come from `bench --frames`, and the others from `labelfit --json`, `probe-ranked-low` and `notes`.

## The experts' shared reading

| cause | frames | share of misses | points on `tune` | points on `agreement-tune` |
|---|---:|---:|---:|---:|
| offered at the time, lost two bars on | 7,364 | 28.2% | 2.78 | 2.66 |
| chord wrong, key right | 6,993 | 26.8% | 2.64 | 1.95 |
| chord change placed up to a beat off | 4,710 | 18.0% | 1.78 | 1.26 |
| key wrong, chord right | 1,817 | 7.0% | 0.69 | 0.68 |
| label error, misplaced by up to a beat | 1,254 | 4.8% | 0.47 | 0.29 |
| key and chord wrong | 1,035 | 4.0% | 0.39 | 0.31 |
| convention not credited | 928 | 3.6% | 0.35 | 0.09 |
| label error, labelfit run | 811 | 3.1% | 0.31 | 0.03 |
| dropped by the search limits | 807 | 3.1% | 0.30 | 0.29 |
| label suspect, notes contradict it | 342 | 1.3% | 0.13 | 0.03 |
| offered only after more than two bars | 63 | 0.2% | 0.02 | 0.03 |
| all | 26,124 | 100% | 9.85 | 7.63 |

By collection, as a share of each collection's missed frames:

| cause | TAVERN | Mozart sonatas | Bach chorales | other When in Rome |
|---|---:|---:|---:|---:|
| chord wrong, key right | 29.0% | 28.4% | 23.5% | 26.0% |
| offered at the time, lost two bars on | 23.3% | 34.2% | 37.6% | 35.6% |
| chord change placed up to a beat off | 19.1% | 18.8% | 8.7% | 10.6% |
| key wrong, chord right | 6.2% | 8.7% | 14.3% | 12.5% |
| label error, misplaced by up to a beat | 5.6% | 3.4% | 4.1% | 8.7% |
| key and chord wrong | 4.2% | 4.6% | 6.8% | 3.8% |
| convention not credited | 5.2% | 0.7% | 2.9% | 2.9% |
| label error, labelfit run | 5.1% | 0.5% | 0.0% | 0.0% |
| label suspect | 2.1% | 0.5% | 0.8% | 0.0% |
| missed frames | 15,157 | 8,483 | 2,068 | 416 |

Where the chord is wrong and the key right, the experts' chord and the one offered differ most often by a root a third away (34%, such as vi65 against I, or I64 against iii6), a fifth away (24%, such as V7 against I), in inversion only (18%) or by a root a step away (10%). In almost all of them the search holds no hypothesis that reads the moment as the experts do two bars on.

## Nothing acceptable offered

| cause | frames | share | points of `tune` |
|---|---:|---:|---:|
| offered at the time, lost two bars on | 34,212 | 34.5% | 2.55 |
| chord wrong, key right | 22,651 | 22.8% | 1.69 |
| key and chord wrong | 13,487 | 13.6% | 1.00 |
| chord change placed up to a beat off | 12,433 | 12.5% | 0.93 |
| label error, labelfit run | 4,049 | 4.1% | 0.30 |
| key wrong, chord right | 3,621 | 3.7% | 0.27 |
| dropped by the search limits | 3,558 | 3.6% | 0.27 |
| label error, misplaced by up to a beat | 1,742 | 1.8% | 0.13 |
| label suspect, notes contradict it | 1,703 | 1.7% | 0.13 |
| offered only after more than two bars | 1,665 | 1.7% | 0.12 |
| all | 99,149 | 100% | 7.39 |

The shares are much the same in every collection. The settling loss ranges from 23% (Other keyboard) to 42% (Mozart sonatas); key and chord both wrong is larger in the quartets, the Lieder and the Textbooks (15% to 31%), where the key moves more; and the labelfit candidates are largest in the Beethoven sonatas (9.8%) and quartets (6.2%).

## What the judges found

Four places were drawn from each cause of each kind of miss, 88 in all, weighted by length. Three judges (AI models asked to judge as a theory teacher, as in [measures.md](../measures.md#judged-samples)) read the notes of each, without the automatic cause, and said whether the expert label is right, whether a teacher would accept any reading offered, whether a listener could tell the expert's reading within about two beats, and what went wrong. Weighted by the frames of each cause, with four places per cause, so only the larger shares mean much:

| | shared reading missed | nothing acceptable |
|---|---:|---:|
| expert label right | 81% | 57% |
| expert label questionable | 13% | 41% |
| expert label wrong | 6% | 2% |
| a reading offered is acceptable to a teacher | 44% | 55% |
| listener can tell within two beats | 94% | 46% |
| genuinely ambiguous at the time | 4% | 40% |

By the judges' own causes:

| judged cause | shared reading missed | nothing acceptable |
|---|---:|---:|
| chord fit: ornament, arpeggiation or lone line | 27% | 19% |
| chord fit: bass | 10% | 18% |
| chord fit: seventh or quality | 1% | 0% |
| key memory | 19% | 11% |
| dropped by the search (merged at the next chord) | 14% | 0% |
| convention | 13% | 3% |
| chord-change timing | 10% | 20% |
| label error | 6% | 2% |
| genuinely ambiguous | 0% | 26% |

The automatic causes held up where they are mechanical: three of four places in each label-error cause were judged label errors, and three of four "convention" places were judged to say the same thing another way. The "lost two bars on" places were judged real misses (the expert right, a listener able to tell, nothing offered acceptable) with the cause in the chord fit or the merge.

## Examples

**Lost at the next chord.**
- Bach chorale 1, m. 5 beat 2: G2–B3–E4 under a held D5, vi65 for both experts. The engine holds vi65 13th, 1.86 below I, until the next chord opens on beat 3; that chord follows the hearing of I, and vi65 is gone (`harmo explain` says so in as many words). `function.rare_seventh` gives I most of its margin (1.50), although its own source ranks vi7 above IM7 and iii7 in frequency.
- K. 455, m. 305: a plain D–F♯–A arpeggio from D2 after V65, root-position V for both experts; the engine keeps V65 because the next chord followed that hearing.
- K. 333/ii, m. 62 beat 3.5: A3 struck with E♭4 and G4 is viiø7/V before I64; the engine hears the A as a passing note under I.

**Chord wrong, key right (chord fit).**
- K. 284/iii, m. 122 beat 4: B♭–D–G♯ is an Italian sixth whose G♯ resolves to A; the engine hears the G♯ as a leaping ornament over B♭ (VI).
- K. 353, m. 14 beat 3: the D♭ over E♭–G–B♭ makes V7/IV; the engine hears it as passing and keeps I.
- WoO 65, m. 562: a lone melody A4–B4–A4 between D-major chords; the engine takes the neighbour B as the root of vi.

**Chord change placed up to a beat off.**
- K. 333/i, m. 80 beat 4: E♭3–G3–C♯4–B♭5 is a German sixth; the engine carries the chord of beat 3 over the new E♭ bass.
- K. 354, m. 269 beat 2: the bass arpeggiates E♭–E♭–G–G under G–B♭–E♭; the experts write I, the engine I6, both describing one tonic.
- Mozart K. 332/iii, m. 77: after the tonic, a lone line D–B, C–A, B–G, A–F descends in thirds; the experts hold I over the bar, the engine reads chords in the sequence.

**Key memory.**
- K. 457/i, mm. 46–56: F minor chords that both experts hear as ii in E♭, the key of the second theme heard twenty bars before; the engine hears a new key of F minor.
- Bach chorale 34, m. 9 beat 3: the A-major triad after D–F–A is plainly V in D minor; the engine keeps C major and names it vi, with the wrong quality.
- K. 330/i, m. 19: the second theme opens on G–B–D after the half cadence on G; the experts hear I in G, the engine still V in C.

**Convention not credited.**
- K. 455, m. 29 beat 3: i/ii for both experts, ii in G for the engine; the same chord in the same key.
- WoO 76, m. 101: IV/V against I in F; WoO 72, m. 237: ii6/V against vi6 in C.

**Label errors.**
- K. 455, m. 16: beat 1 sounds D–G–B over D, beat 2 D–F♯–A, beat 3 G octaves; both analyses write I from beat 2. Corrected this round, with every cadence of the variations ([below](#label-corrections)).
- WoO 71, m. 330: an A-minor arpeggio fills beats 1 and 2 under a V7 label; the dominant comes on beat 3. Corrected.
- Op. 59 No. 3/i, m. 65 beat 4.5: C♯–E–G–B♭ resolving to a D chord is viio7/ii, not viio7/V. Not yet corrected.

**Genuinely ambiguous (nothing acceptable).**
- Op. 31 No. 2/i, m. 91: bare G octaves in a descending bass A–G–F♯; the expert writes i in A minor.
- Op. 130/ii, m. 52: a unison scale rising D to F, labelled I.
- K. 613, m. 447 beat 2: two voices in tenths, G4–B♭5 then F4–A5, labelled I64; the engine's dominant seventh fits as well.

## Where the experts disagree and only one view is offered

Where two experts give different labels, the engine offers both exact labels at 20.5% of the 48,300 frames, one of them at 52.8%, and neither at 26.7% (exact labels only; the bench's figure 3, which judges each layer on its own and credits labels written differently, is higher). Where only one view is offered, the missing one:
- is **not offered anywhere within a beat, at the time or later** in 65% of the frames: the engine does not entertain it closely enough to offer it;
- was **offered at the time and lost two bars on** in 19%;
- is offered **within a beat** in 12%;
- is kept by a **wider search** in 3%.

By what the experts differ on, both views are offered least where one expert writes an applied chord and the other the same chord in the key (0.4% of 3,814 frames: the engine cannot write TAVERN's I/V form), where their roots lie a fifth apart (6%) or a third apart (6%), and most where they differ by a seventh (46%) or by the key of the same chord (33%). `differences --ranked-first` gives the reasons by layer: of the missing readings, 4,318 frames are unproducible, 9,241 are held but a mean 12.1 below the best (far outside the offer margin of 1.75), 13,834 were pruned by the beam or the limit on chord hypotheses, and 7,373 were cut at proposal or never held.

## What fixing each cause could return

Estimates in points of the shared-reading figure on `tune`, with the share of nothing acceptable in brackets. They assume a fix that works on the cause without costing elsewhere, which none of the trials so far has managed for the first.

| cause | at stake | plausible return | why |
|---|---:|---:|---|
| lost while settling (the merge at the next chord) | 2.8 (2.6) | 0.8 to 1.4 | the rejected trials of round 41 and round 47 recovered about a third of it, at the cost of as many unexplained alternatives |
| chord fit | 2.6 plus parts of others (1.7) | 0.5 to 1.0 over several rounds | many small kinds: augmented sixths, suspensions, arpeggiated basses, lone lines, chromatic neighbours |
| chord change up to a beat off | 1.8 (0.9) | 0.4 to 0.8 | half timing, half the bass of an arpeggiated chord, which an equivalence for bass arpeggiation would credit |
| label errors | 0.9 (0.6) | 0.4 to 0.6 | three in four of the beat-level candidates are real; most of the labelfit runs are chance matches; this round's corrections returned 0.06 |
| key memory | 0.7 to 1.1 (0.3 to 1.3) | 0.3 to 0.5 | a return to a recent key heard as new (K. 457), a new key heard too late (K. 330) |
| convention not credited | 0.35, more by the judges (0.0) | 0.35 to 1.0 | an equivalence for a chord of the tonicized key written as an applied numeral, I/V against V, needs a cited source and a judged sample |
| search limits | 0.3 (0.3) | 0.3 | a beam of 400 and no limit on chord hypotheses keeps them, at several times the running time |
| genuinely ambiguous | about 0.4 (about 3) | none | no engine can be right here; these frames should not count as misses |

So the shared-reading figure on `tune` can plausibly rise by 3 to 5 points from these causes together, and the share with nothing acceptable could fall by 2 to 3 points, of which about half would come from changing what is counted (ambiguous moments, conventions, labels) rather than from the engine.

## Label corrections

Corrected this round in `tools/prepare_corpus.py`, each in its own commit with the evidence:
- **K. 455:** I a beat early at the cadences of the theme and of every variation (mm. 4 to 108), I written from the downbeat over two beats of the dominant (mm. 170, 178, 194, 210), m. 328 a beat early in 4/4, and m. 191's V6 where vii°7/V sounds. Fit 85.0 → 86.9 for both analyses.
- **WoO 71, mm. 326–332:** V7 held over two beats of the tonic in each other bar, and a label lost in conversion at m. 332. Fit 84.8 → 85.2 (main), 86.3 → 86.7 (B).
- **Les Adieux/i, mm. 78–86:** three chords labelled a bar late after a stepping line. Fit of mm. 78–90 0.747 → 0.976.

- **Reger, Modulation 41 (Textbooks):** the score is an empty placeholder bar, so its five labels could never be offered; the piece is now excluded. `harmo explain` panicked on it, and now reports that no reading covers the place.

Together they raise the shared-reading figure on `tune` by 0.06 points; nothing else moves beyond its tolerance.

Checked and left: the labelfit candidates for WoO 80 mm. 255–263, WoO 73 mm. 249–268, K. 179 mm. 263–267, WoO 69 near m. 265, Op. 90/i mm. 218–230 and Op. 59 No. 2/iv mm. 97–106 are chance matches in repeated music or analytic choices.

Found by the judges and not yet corrected: Op. 59 No. 3/i m. 65 beat 4.5 (viio7/V for viio7/ii); Op. 132/i m. 206 beat 4 (i6 held over B–F–A–D♯); Monteverdi Book 4 No. 20 m. 28 (VII in D minor for a C♯-minor triad); WoO 68 mm. 24 and 79, K. 354 m. 61 and Op. 34 m. 74 (labels an event early); the first slice of Op. 74/ii labelled I64 over a root-position chord.

## Where the method steers rounds badly

### Rounds treat the symptom of the merge with offer rules

The largest cause of both kinds of miss is the merge at the next chord. The rounds since 42 met it with rules that add to the list of offers after the fact: the related key, the first reading as heard at the beat, the key and the chord heard at the time, the bass struck at the beat, the root remembered as the bass. Each passed the two-to-one rule alone. Together they raised the readings offered per moment and the unexplained alternatives, and they leave the cause in place. The two trials that went at the cause (keeping a recent hearing alive past the next chord change, and keeping earlier hearings that differ in kind) recovered a third of the loss and were rejected because the hearings the merge drops are about as often unexplained as acceptable.

The checks judge each change at the margin, so they cannot see this. A change that removes the cause would need to replace several offer rules at once, and would be judged against a run that already has them.

### The figure that decides most changes is half noise

"A good reading is offered" (figure 1) and the unexplained alternatives (figure 2) both rest on the verdicts, and the judges found that at about half of the moments with nothing acceptable a teacher would accept a reading offered, and at about 40% a listener could not tell yet. Bare octaves, unison lines and two-voice textures make up much of it. A round that chases figure 1 is chasing the edge of the verdict rules as much as the engine's faults, and a change that offers a plausible reading at a bare octave gains or loses by chance of labelling.

### The shared reading is a guard, but it is where the real faults are

Where two experts agree, the judges found the expert right in 81% of the missed places and a listener able to tell in 94%: these are the engine's clearest faults. The checks use this figure only as something that must not get worse. It moves little because TAVERN, whose two analyses agree on 84% of their frames and carry beat-level label errors, makes up nearly half of its frames on `tune`.

### Every check is per moment, so a cost is always found

The two-to-one rule and the order check charge every unexplained alternative a change adds, whatever it costs a listener. Recovering a lost hearing adds alternatives that are as often unexplained as acceptable, so it fails, even where it brings back the experts' shared reading. Judged blind, only 11% to 14% of unexplained readings ranked first are wrong; the unexplained alternatives the checks count are a ceiling too, not a count of harm.

### The tools hide where readings are lost

- No tool gives a cause for each missed frame. `differences` sorts misses by how the labels differ; `probe-lost`, `probe-ranked-low` and `differences --ranked-first` each give one part of the cause, on different sets of frames, with different meanings of "held".
- `probe-lost --causes` calls 29.6 of its 38.6% "pruned", but a wider search keeps only a tenth of them: most are merged at the next chord, not pruned by the limits. `differences --ranked-first` likewise counts frames "pruned by the beam or the limit on chord hypotheses" that a search without those limits still does not offer.
- `probe-ranked-low` asks whether the pool two bars on holds the exact label. Two bars on, almost nothing that was lost is held, so nearly every record says "not held", and a label written differently (I/V against V) counts as not held either.
- `labelfit` reports a move in time only for runs that gain 32 frames, so a single label a beat early, the commonest label error found here, never appears.

## Proposals, by expected effect on progress

1. **Go at the merge in the model, and judge it as one change.** Keep, for each new chord, the best hearing of the recent music for each distinct reading the listener could still hold, ranked by what the memory says (the listener-memory design, step 4 onward), and retire the offer rules it makes redundant in the same change. Judge the result against a run without those offer rules too, so that the comparison sees the whole list. Expected effect: the largest single cause, up to 2.8 points of the shared reading.
2. **Make the shared reading a target, not only a guard, and weigh it apart from TAVERN.** Add "the experts' shared reading is offered" to the figures a change may improve, and report it with and without TAVERN. Let a change that raises it beyond its tolerance pass with unexplained alternatives earned one to one rather than two to one, in the layer it raises. Expected effect: changes that recover the experts' agreed readings stop failing on the alternatives they bring along.
3. **Take the genuinely ambiguous moments out of figure 1.** A frame where one pitch class sounds (bare octaves, unison lines; the "single line" and "unison" textures that `differences` already finds) or two voices without a bass should be judged apart, or counted as acceptable for any reading whose chord contains what sounds. This needs a cited source and a fresh judged sample, as measures.md requires for any change to the rules of the verdicts. Expected effect: removes about 1 to 3 points of noise from the figure that decides most changes.
4. **Credit two conventions the judges accept.** A chord of the tonicized key written with an applied numeral against the same chord in the same key (I/V against V, ii/V against vi; 928 frames of the shared reading, nearly all TAVERN), and the inversion of a chord whose bass arpeggiates within its span (I against I6 where the bass moves between root and third). Each with a source and a judged sample. Expected effect: up to 0.35 and about 0.4 points of the shared reading, with figure 3 gaining where experts differ only in this way.
5. **Add a cause table to the tools.** `differences --causes` (or a script beside `ranked_low.py`) should give each missed frame one cause, as this round did: label checks, conventions, within a beat, lost while settling, offered later, search limits, and the layer that is wrong. `probe-lost` should split "pruned" into merged at the next chord and pruned by the limits. Expected effect: each round starts from the causes rather than the differences, and can check that a change worked on the cause it aimed at.
6. **Check labels at the beat level and review TAVERN's cadences.** Add a single-label move to `labelfit` (a label whose chord fits the notes markedly better one beat later, where the label after it is the chord that sounds there), and correct the TAVERN cadences it finds, each with its evidence. Expected effect: about 0.5 points of the shared reading on `tune`, and a cleaner guard.
7. **Stop tuning one rule for many chord faults.** The chord faults are many small kinds. A round on chord fit should take one kind at a time (augmented sixths, suspensions over a held bass, lone lines between chords, arpeggiated basses) with its own sample of places, rather than another weight or factor for `chord.ornamental_dissonance`, which the last four rejected trials tried.
