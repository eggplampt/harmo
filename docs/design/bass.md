# The bass and inversion errors

This record describes how the engine hears a chord's bass, why it gets inversions wrong, and what round 17 tested. Figures are on `tune` at the start of round 17 (commit c58ab54), from `harmo probe-bass`.

## How the bass is decided

`chord.bass_note` takes the lowest chord tone heard anywhere in a segment as its bass, except an unaccented fifth below an accented root within an octave. `chord.bass_change` charges a segment whose bass moves to another chord tone on a beat and holds there, so such a move usually opens a new segment. `chord.bass_rivals` holds the chord tone struck with the chord as a rival bass, at a cost of 1. Since round 24, `chord.cadential_bass` charges a triad carried across a six-four on its fifth that is held into a new chord over the same bass ([below](#a-six-four-held-into-the-dominant-round-24)).

## The errors

- **Size.** Inversion is the largest single error kind: 82.8k frames, 6.2% of `tune`. Full eq already credits 45% of them, so 45.4k are uncredited.
- **The analyst's bass is struck first and then undercut** by a lower chord tone in the same label in 14.3k uncredited frames, mostly in the Beethoven quartets (5.5k) and sonatas (4.1k). The engine takes the lower note.
- **The analyst's bass is lowest at the onset and never undercut** in 12.5k. The engine's segment mostly begins after the label, where `chord.bass_change` has opened a new segment of the same chord on a later bass.
- **The engine's bass sounds at the onset and the analyst's only later** in 6.9k: the opposite practice to the first class.
- **The analyst's bass is never the lowest note** in 8.0k. These are mostly conventions (an inversion left unmarked over a pedal), the analyst following the cello or bassus while another part dips below it (2.0k), and a few label slips.
- **Texture.** 20.6k uncredited frames are chordal, 17.0k have a broken-chord bass, 4.8k have the lowest part resting.
- **Embellishing basses are rare here.** Only about 250 frames have a bass entering and leaving by step, below the beat, with the same chord on both sides, so passing and neighbour six-fours (Kostka, Payne and Almén 2023, p. 137) are not a cause.

## Analysts follow both practices

Kostka, Payne and Almén say the real bass note of an arpeggiated bass "will depend on the context, taking into account such factors as metric placement, duration, and register" (2023, p. 134), and that arpeggiated inversions are often left unmarked (p. 115). Caplin reads an earlier bass struck on the beat as the real bass over a later, lower root (Cadence, p. 60), but the textbook definitions name the inversion from the lowest note (Kostka, Payne and Almén 2023, pp. 42–43; Burstein 2014, p. 86). The corpus shows both: wherever the engine's choice of bass would change, the frames it already gets right outnumber those it would gain.

## What was tested

None of these was kept.
- **The struck bass over a later, lower chord tone** (the fifth exception of `chord.bass_note` extended to every chord member): about 11.5k uncredited frames gained against 40.8k right frames lost. Splitting by metric level, by which note lasts longer, by whether the struck note falls on a beat, and by register left the loss larger in every case.
- **The bass as heard so far** (each slice's inversion from the notes heard up to two quarter notes after it, not from the whole segment): 3.6k frames turned right against 2.5k turned wrong, and +0.4k net under full eq, with TAVERN losing. 20 frames of the disagreements change.
- **The cost of the bass rival** (weights 0.5, 0.75 and 1.5 against 1): no change in full, and both analysts' chords offered by layer on `agreement-tune` change by +0.22 [−0.26, +0.75], +0.06 and −0.63 [−1.30, −0.13], with keys −1.37 [−2.18, −0.45] at 0.5.
- **The lowest chord tone as a second rival** (`chord.bass_rivals.lowest_rival`): chords offered by layer +0.11 [+0.02, +0.22], full and keys unchanged. Round 9 found the same; it is too small to be worth the extra hypotheses.

## Leads left

- **A bass part.** Tried in round 23 (below): it holds the analysts' chord in the beam but does not change the top reading, and `agreement-tune` has no score where it applies. It is worth trying again only with a set of pieces of three or more parts that two analysts label, or a rule that weighs the bass part's note against the lowest note.
- **One bass across a split.** Keeping an unchanged chord's bass when the bass climbs through chord tones within an octave reaches about 4.4k frames, but where analysts relabel the inversion the engine would then lose full.
- **Label slips.** `labelfit` lists labels whose figured bass no part sounds lowest. Round 17 checked about 45 of its top runs against the scores and corrected 28 labels in 14 analyses, most of them Haydn Op. 20 German sixths written `Ger7` over the cello's lowered sixth (`Ger65`). Round 18 checked the whole list against every part of the scores: 1,666 runs (22.8k frames) on `tune` and 262 runs (4.6k frames) on `test`. About a quarter of the runs (445 on `tune`, 55 on `test`) were genuine slips and are corrected in `tools/prepare_corpus.py`, along with chord, key and timing errors found beside them; 1,174 runs (16.2k frames) remain on `tune` and 207 (3.8k frames) on `test`. The remaining runs follow the practices above: a pedal, a melodic or arpeggiated bass under one label, the analyst following the bass part, or a bass implied under high voices. Nine Monteverdi madrigal scores turned out to write one or two voices an octave off for the whole piece, so the alto sat under the tenor or above the canto; `tools/prepare_corpus_scores.py` moves them back.

## A bass part as a rival (round 23)

Round 23 tried the first lead above, on branch `r23-bass-part` against round 23's base (commit 0ef177e). The score reader now keeps each note's part, in score order, and `chord.bass_rivals` can hear a third rival bass (`part_rival`, off by default): the lowest chord tone that the bass part has sounded so far in the segment, where the bass part in each slice is the sounding part lowest in score order, such as a quartet's cello. The rival is heard only while a note of another part lies below it, so in music for one part it never differs from the bass. It is opened as the other rivals are, at a cost of 1, from the notes heard so far. Kostka, Payne and Almén say the real bass note depends on "metric placement, duration, and register" (2023, p. 134).

- **Frames at stake.** Measured with `harmo probe-bass` before the change, the uncredited inversion runs where the lowest part sounds the analyst's bass at the onset while another part lies below it hold 1,683 frames in 128 runs on `tune`, 1,503 of them in the Beethoven and Haydn quartets. The targeted kind is `diagnose`'s inversion (78,036 frames, 64.7% credited by full eq). On `agreement-tune` every disagreement on inversion is in a score of one or two parts, so the class is empty there.
- **What it changes.** The rival puts the analyst's chord into the beam: among the uncredited inversion frames on `tune`, those whose chord the beam never holds fall from 8,273 to 6,595, and the chord offered within a beat of its onset rises 0.11 (+0.08 to +0.15). But the top reading still takes the lowest note: the 1,683 frames stay uncredited, and inversion errors fall by 8 frames.
- **Accuracy.** Full +0.01 (+0.00 to +0.02) and full eq +0.01 (+0.00 to +0.02), 92 frames net. The gain lies outside the targeted kind: key errors of the relative key fall by 96 frames and those where the engine tonicizes and the analyst modulates by 48, while roots a third or a step away rise by 40.
- **No corpus harmed.** No corpus moves by more than 0.02 full.
- **Coverage.** On `agreement-tune` nothing changes: keys, chords and full are +0.00 at the same mean numbers offered (2.106, 3.004 and 2.940). So the change cannot pass as a coverage change.
- **Mechanism.** Fails: inversion accounts for 8 of the 92 frames, so the gain is a side effect.
- **Not a convention.** Full eq rises with full.
- **Second analyst.** The inversion ratio on `tune` is 2.3 (1.8 to 3.1), so the check does not apply; agreement with each analyst is unchanged.
- **Stability.** Settled key changes per bar move toward the analysts' rate (−0.0001, −0.0002 to +0.0000), and the open share falls 0.01.

It was not kept. Holding the bass part's note as a rival is not enough for the top reading to follow it, and the measure that would show a coverage gain has no pieces of this texture. The parameter stays, off.

## A six-four held into the dominant (round 24)

The inspection found a six-four that the engine reads as the tonic before it ([inspection.md](inspection.md), R16: Beethoven, WoO 73, m. 163). Over a B-flat chord with B-flat1 in the bass, F3 enters on the second beat under B-flat and D, and the F7 chord follows on the fourth beat over the same F. Both analysts call the bar V7. The engine keeps one segment of I from m. 162 to the F7 chord. The inspection blamed the fifth exception of `chord.bass_note`, but that exception does not apply here: the B-flat1 struck before is lower than the F, so the F is never the segment's lowest note. `chord.bass_change` does not charge the move either, because the F lies a twelfth above B-flat1, beyond its register of an octave. Nothing in the rules marks the six-four as a chord of its own.

### Frames at stake

Measured before the change with `harmo probe-syntax --set tune`, which now gives for each cadential six-four of the main analyst whether the top reading's label continues from the frame before, the metric level at its onset, whether the dominant is the lowest note there, and whether it stays lowest into the frame after the six-four. The six-fours are those the analyst writes as I64 followed by a root-position V or V7, or as a V whose first frames sound a six-four over the dominant.

- **All the analyst's cadential six-fours** hold 40.7k frames. The top reading gives a tonic that is not a six-four (I or I6, in either mode) on 3,325 of them: 3,274 written I64 and 51 written V.
- **Where its tonic began before the six-four**, the six-four starts on a beat and the dominant is the lowest note there, the top reading holds such a tonic on 897 frames in 82 six-fours: 864 written I64 and 33 written V. These are the frames the rule aims at.
- **Where the dominant also stays the bass until the resolution**, 293 frames in 26 six-fours (272 written I64, 204 of them read as root-position I; 21 written V). In many of the others the six-four is a single line or an arpeggio in one hand, as in Mozart's K. 265, m. 129.

The frames written I64 fall in `diagnose`'s kind **inversion** (I against I64), and those written V in **root: fifth** (I against V). Both kinds are larger by far (78.0k and 38.5k frames on `tune`), so the target is under 0.1% of `tune` and the gain can only be small. R16 itself is not among them, because the analyst's V7 begins on the downbeat with F5 alone, before the six-four sounds.

### The rule

`chord.cadential_bass` charges, at its close, a major or minor triad whose bass is not its fifth when:
- the fifth became the bass after another pitch class, and stays the lowest note (held, restruck or over rests) to the segment's end, with the root sounding over it;
- it arrives, where it is first struck at its lowest, on a beat, and on a beat at least as strong as the next chord's;
- the next chord's first slice keeps the fifth in the bass and drops the root.

Kostka, Payne and Almén say the cadential six-four "does not represent a tonic triad" and that reading I–ii–I64–V–I as I–ii–I–V–I is wrong (2023, p. 135); it falls on a stronger beat than the V, or a stronger part of the beat, and its root and third move down by step over the held bass (p. 135). Burstein and Straus describe it as accented embellishing tones over a root-position V on the same bass, on a stronger beat than the V (2016, pp. 224, 231), and Caplin as an embellishment of the dominant proper whose six and four act as suspensions (*Cadence*, pp. 23, 59). The charge falls on the reading that carries the earlier triad across the six-four, so a hypothesis that opens a new segment where the fifth arrives, as a six-four or as the dominant, gains on it. It is causal: it is scored when the next chord opens, from the slices already heard, and until then the beam holds both readings.

A variant also counted the third as an upper note of the six-four and required the next chord to drop both the root and the third. It reached more segments and gained less: full +18 frames, full eq +55, while root fell 53 frames, with Beethoven's Op. 130/vi losing 28 frames. Requiring the root, the fourth above the bass that defines the six-four, was kept. A weight of 3 instead of 1 gives full +72 frames and full eq +95, close to weight 1; the weight was left at 1.

### Judged

Against round 24's base (commit 8c34a24), `bench --set tune --set agreement-tune`. Intervals below are from 1000 paired resamples of the pieces, unrounded.
- **Accuracy.** Full +0.0045 points (+0.0009 to +0.0093), 60 frames. Full eq +0.0062 (+0.0025 to +0.0107), 83 frames. Key eq unchanged. Passes, barely.
- **Mechanism.** `diagnose` counts 60 fewer wrong frames: root: fifth −42 (V against I −24, V7 against I −8), inversion −28, root: step −6, against timing +10 and seventh added +8. Inversion's I against I64 rises by 16 frames, false six-fours. Over the analyst's cadential six-fours, the frames read as a tonic that is not a six-four fall by 48 (3,274 to 3,242 written I64, 51 to 35 written V), and R16 gains 8 more. Most of the gain is in the targeted six-fours. Within the narrowest class, where the dominant stays the bass until the resolution, only 40 frames turn, all of them I6 readings; the 204 root-position frames stay, mostly single lines and arpeggios in which the fifth is not first struck at its lowest on the beat.
- **No corpus harmed.** No piece loses more than 4 frames.
- **Coverage.** On `agreement-tune` by layer, keys and chords +0.00 at equal means (2.106 and 3.004), and full on the joint list +0.01 (+0.00 to +0.05) at 2.906. Passes.
- **Not a convention.** Full eq rises with full, interval above zero.
- **Second analyst.** The kinds hit are inversion (ratio 2.3, 1.8 to 3.1) and root: a fifth away (3.8, 2.9 to 5.0), so the check does not apply. Agreement with the main and the second analyst both rise 0.01 under full eq, main less second +0.00.
- **Stability.** Settled key changes per bar −0.0000 (−0.0001 to +0.0000), open share −0.00 (−0.01 to +0.01). Passes.
- **At the moment.** Full now falls 74 frames (−0.0055, −0.0113 to −0.0000): until the dominant arrives, the hypothesis that continues the tonic still leads. This is the cost of letting the dominant decide, and no check uses it.

It passes every check and is kept, on by default. Its gain is small because the class is small, and the narrowest cases, where a melodic bass reaches the fifth before the six-four's beat, stay wrong.

## A bass restruck on each strong beat (round 24)

Round 24 tried a second narrow rule, for the inspection's wrong place T01 ([inspection.md](inspection.md); Beethoven Op. 31 no. 2/i, m. 217): over the final tonic, D is struck in the bass on every half bar, and an arpeggio beneath it touches a lower F on a weak beat, which the engine takes as the bass of the whole span (i6 for the expert's i). It was tried on branch `r24-bass-restruck`, against round 24's head (`r24-head`, with round 24's corrections to the corpus), base `runs/r24/base-head.json`.

**The rule.** `chord.bass_restruck` hears each chord tone after `chord.bass_note`. It counts how often one chord tone is struck as the lowest note on the strong beats of a segment (a downbeat, or the middle of a bar of four beats): a strike of the same note adds one, the same note held over the beat keeps the count, and another lowest note starts it again. When that note has been struck on at least two strong beats, and the lowest chord tone of the segment lies below it, within an octave, has never been an accented bass note and has been struck less often than it, the restruck note stays the bass. Kostka, Payne and Almén weigh the real bass by "metric placement, duration, and register" (2023, p. 134) and take the bass struck with the chord as the primary one (p. 115); Caplin reads a lower root at the end of a bar as an arpeggiated embellishment of the real bass struck on the beat (*Cadence*, p. 60). The rule uses only notes already heard. It was left off in round 24 and turned on in round 31 under the checks on the readings offered ([revisited-decisions.md](revisited-decisions.md)).

**Kind and frames at stake, before benching.** The kind is `diagnose`'s inversion (78,040 frames on `tune`), and within it the inversion that later listening spoils: `diagnose --json`'s `flows.spoiled_shapes["in the key: only the inversion"]` holds 6,962 frames at base, and `flows.spoiled_kinds["inversion"]` 6,354. Counted with `tools/inspection/flows.py`'s weighting and `harmo analyze` run with and without the rule, the music whose top reading changes inversion under it is 46 of the 880 quarter notes of spoiled inversion and 189 of the 11,832 of the inversion kind (credited or not). A first form, without the condition that the lower tone be struck less often, changed 53 and 209, but lost the opening of Mozart's K. 310/iii, where the melody is the lowest note on each downbeat and the left hand's A strikes twice on every offbeat below it.

**Result.** Against `runs/r24/base-head.json`, with `bench --set tune --set agreement-tune`:
- **Accuracy:** fails. Full +0.03 (−0.04 to +0.11), full eq −0.02 (−0.04 to +0.01), key eq +0.00. On `agreement-tune`, full +0.07 (+0.01 to +0.15).
- **The targeted kind:** spoiled inversion falls from 6,962 to 6,786 frames (−176, 2.5%), spoiled frames of the inversion kind from 6,354 to 6,236, and the inversion kind from 78,040 to 77,920. T01 turns right over its whole final tonic (48 quarter notes).
- **No corpus harmed:** passes; the largest fall is `tune-haydnsun`, −0.20 (−0.83 to +0.15).
- **Coverage:** at equal numbers offered, on `agreement-tune` keys +0.00, chords +0.10 (−0.02 to +0.23) and full +0.13 (+0.04 to +0.25).
- **Mechanism:** of 358 frames gained in full, inversion accounts for 120 and disagreement for 136; roots a third away fall by 76, and missing sevenths rise by 56.
- **Not a convention:** full eq does not rise with full (−0.02).
- **Second analyst:** the inversion ratio on `tune` is 2.3 (1.8 to 3.1), so the check does not apply. On `agreement-tune` full eq agreement rises with both analysts, main +0.04 (−0.00 to +0.10) and second +0.03 (−0.01 to +0.08).
- **Stability:** unchanged (open share −0.01).

It was not kept: the gain is too small to show. Where it changes the top reading, the analysts side with the restruck bass about as often as with the lower tone: the gains (T01, Haydn's Symphony 104/i, a Monteverdi madrigal) are offset by losses in Op. 2 no. 3/i and Haydn's Op. 20 no. 5/i, where the analyst names the inversion from the lower tone between the beats. It touches 2.5% of the spoiled inversion; most of the rest arises otherwise ([spoiling.md](spoiling.md)). The rule stays, off. Its rise in joint coverage on `agreement-tune` was not its aim, and is reported, not counted.

## A lone line after a chord (round 24)

Round 24 tried a narrow rule for one wrong place of the inspection ([inspection.md](inspection.md), R12, Mozart K. 533/i, m. 59): a C major chord over E, then a scale that runs down alone to G, which the engine takes as the chord's bass (I64 for the expert's I6). It was tried on branch `r24-bass-lone-line`, against round 24's head (`r24-head`, with round 24's corrections to the corpus), base `runs/r24/base-head.json`.

**The rule.** `chord.bass_lone_line` hears each chord tone before `chord.bass_note`. Once a segment has sounded its chord in three pitch classes or more, a chord tone of a single line that follows (every sounding note of one pitch class, in unison or octaves), falling below the beat, lies outside the bass: `chord.bass_note` leaves it out of the evidence from which it takes the lowest chord tone, so the chord keeps the bass it was struck with. Kostka, Payne and Almén say the bass note struck with the chord is the primary one (2023, p. 115), and that a melodic bass is not the harmonic foundation, so no inversion is marked for it (p. 134); Burstein and Straus say chord tones sounded in succession imply the harmony as if sounded together (2016, p. 125). The rule uses only notes already heard.

**Kind and frames at stake, before benching.** The kind is `diagnose`'s inversion (78,040 frames on `tune`, 64.7% credited by full eq), and within it the music that later listening spoils: right in the reading held at the moment, wrong in the top reading, with the same root and quality as the held reading. `diagnose --json`'s `flows.spoiled_shapes["in the key: only the inversion"]` holds 6,962 frames at base, and `tools/inspection/flows.py` 880 quarter notes, 0.52% of `tune`. The music that fits the figure was counted as the music whose top reading changes inversion under the rule, with `harmo analyze` run with and without it:

| form of the rule | spoiled, fits | of which turned right | inversion kind, fits | top reading turned right / wrong (all kinds) |
|---|---|---|---|---|
| any single line after two pitch classes or more | 136 | 116 | 584 | 524 / 848 |
| after three pitch classes or more | 94 | 78 | 297 | 255 / 325 |
| and only notes below the beat (the form benched) | 42 | 25 | 169 | 121 / 156 |

Figures are in quarter notes on `tune`. The first form lost most in Beethoven's Op. 131/v, whose unison passages descend to the chord's root, which the analyst takes as the bass; the second lost in the Hammerklavier's opening, where a low B-flat struck alone on the downbeat is the bass of the chord that follows. Each narrowing removed more of the gain than of the loss. In R12 itself only one quarter note turns right, since the expert labels the scale that follows as C minor.

**Result.** Against `runs/r24/base-head.json`, with `bench --set tune --set agreement-tune`:
- **Accuracy:** full −0.02 (−0.07 to +0.02), full eq −0.06 (−0.11 to −0.01), key eq −0.00. Inversion errors rise from 78,040 to 78,306 frames, and spoiled inversion from 6,962 to 7,062.
- **No corpus harmed:** fails. `tune-keyboard_other` (three pieces) loses 3.1 full (−6.55 to +0.00) and TAVERN 0.23 (−0.44 to −0.05): in Chopin's Op. 10 no. 1 the arpeggios that run alone below the opening octave reach the bass the analyst names.
- **Coverage:** at equal numbers offered on `agreement-tune`, keys +0.00, chords +0.18 (+0.02 to +0.39), full +0.12 (−0.02 to +0.30).
- **Mechanism:** fails; the targeted kind grows.
- **Not a convention:** full eq falls.
- **Second analyst:** the inversion ratio on `tune` is 2.3 (1.8 to 3.1), so the check does not apply. Agreement under full eq falls with both analysts (main −0.11, second −0.13).
- **Stability:** unchanged.

It was not kept. A single line that sounds alone after a chord is as often the bass that the analysts name as a melodic line above it: the octave lines of Beethoven's late quartets and Chopin's arpeggios are read from their lowest note, and the few scales like R12's are too rare to show. The same practices that round 17 found cancelling meet here too. The code stays on branch `r24-bass-lone-line` and was not merged.
