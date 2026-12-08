# Retained tones: the struck bass and chord kept in mind

This note records a direction tested in round 20 and not built, with what was measured.

## The idea

Where a bass or a chord is struck and released while an upper line runs on, or where the texture thins to one or two voices, the analysts often keep the chord the listener has just heard, or the chord the line outlines. The step-2 reading of round 20 put these two patterns at about a third of the hard-class root errors where both analysts agree, mostly in TAVERN and the Mozart sonatas (for example K. 279/i, mm. 18 and 72; K. 281/iii, mm. 32–33; K. 280/iii, m. 38). The hard-class kinds at stake on `tune` were root errors by a third (39.4k frames), a fifth (26.2k) and a step (11.8k).

`chord.compatibility` and `chord.completeness` read only the notes sounding in each slice, so once the bass stops, the line alone decides. The sources describe a listener who keeps what was struck: an arpeggiation's harmony is found by hearing its notes as if sounded together (Burstein and Straus 2016, p. 125), a bass arpeggiation keeps its harmony (Kostka, Payne and Almén 2023, p. 134), and an unaccompanied melody implies harmonies it does not state (KPA p. 213; Temperley 2001, pp. 158–159). The proposed change was to the representation: a slice would also hold the notes released before it and not yet replaced, weighted below the sounding notes, so that the chord rules score the music heard so far.

## The cheap test

A probe (commit 59e3898, reverted) kept each released note until its voice struck a note within a given number of semitones (2, or any note), for at most a given time after its release (1 to 8 quarter notes), and added it to the surface split's fit (docs/measures.md, "The surface split") at a weight below a sounding note. It counted, on `tune`, the frames where the top reading's root is wrong and the expert's chord now fits better than every chord on another root, against the frames where the top reading's root is right and the expert's chord, which fitted best before, no longer does. Of 137,056 hard-class frames with a wrong root (47,007 thin) and 885,187 clear-class frames with a right root:

| retained notes | wrong root, now fits (hard) | of them thin | right root, no longer fits (clear) |
|---|---:|---:|---:|
| any note, until its voice strikes within 2 semitones, 2 quarter notes, weight 0.5 | 13,668 | 5,075 | 88,288 |
| the bass only, within 2 semitones, 4 quarter notes, weight 0.5 | 12,159 | 5,125 | 67,380 |
| any note, until its voice strikes again, 4 quarter notes, weight 0.5 | 6,080 | 1,751 | 17,753 |
| notes struck within the span only, within 2 semitones, 4 quarter notes, weight 1 | 9,515 | 76 | 7,460 |

- **Notes kept from before the span** hold the previous chord into the next one: for each hard-class error they would fix, they take the best fit away from three to seven frames that the engine reads right. Against the top reading's own chord in its errors, retaining any note within 2 semitones made the expert's chord fit better in 14,592 frames and worse in 7,015.
- **Notes struck within the span** add little, since the surface split already pools every note sounding in the span, as if sounded together. That pooled fit is what puts these spans in the hard class: the bass and the chord struck at the start are counted, and another root still fits as well. Retained notes only lengthen them, and change almost nothing in the thin shape (76 frames).
- **The tones mostly help where the engine is already right.** With notes kept from before the span until a note within 2 semitones replaces them, the expert's root came to fit best in 22–27% of the hard-class frames where the top reading already has it, and in 9–12% of those where it does not.

The direction was therefore not built: the evidence a listener keeps from the music just heard favours the analysts' chord in these errors about as rarely as it favours a wrong chord elsewhere. What the analysts hear in these passages is not supplied by the notes just heard.
