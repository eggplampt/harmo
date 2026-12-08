# The bass and inversion errors

This record describes how the engine hears a chord's bass, why it gets inversions wrong, and what round 17 tested. Figures are on `tune` at the start of round 17 (commit c58ab54), from `harmo probe-bass`.

## How the bass is decided

`chord.bass_note` takes the lowest chord tone heard anywhere in a segment as its bass, except an unaccented fifth below an accented root within an octave. `chord.bass_change` charges a segment whose bass moves to another chord tone on a beat and holds there, so such a move usually opens a new segment. `chord.bass_rivals` holds the chord tone struck with the chord as a rival bass, at a cost of 1.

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

- **A bass part.** Hearing the lowest part in score order (cello, bassus, left hand) as a rival bass where another part dips below it would reach about 2.0k frames, mostly by coverage. The reader pools every part, so this changes what the engine represents.
- **One bass across a split.** Keeping an unchanged chord's bass when the bass climbs through chord tones within an octave reaches about 4.4k frames, but where analysts relabel the inversion the engine would then lose full.
- **Label slips.** `labelfit` lists labels whose figured bass no part sounds lowest. Round 17 checked about 45 of its top runs against the scores and corrected 28 labels in 14 analyses, most of them Haydn Op. 20 German sixths written `Ger7` over the cello's lowered sixth (`Ger65`). Round 18 checked the whole list against every part of the scores: 1,666 runs (22.8k frames) on `tune` and 262 runs (4.6k frames) on `test`. About a quarter of the runs (445 on `tune`, 55 on `test`) were genuine slips and are corrected in `tools/prepare_corpus.py`, along with chord, key and timing errors found beside them; 1,174 runs (16.2k frames) remain on `tune` and 207 (3.8k frames) on `test`. The remaining runs follow the practices above: a pedal, a melodic or arpeggiated bass under one label, the analyst following the bass part, or a bass implied under high voices. Nine Monteverdi madrigal scores turned out to write one or two voices an octave off for the whole piece, so the alto sat under the tenor or above the canto; `tools/prepare_corpus_scores.py` moves them back.
