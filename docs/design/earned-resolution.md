# A resolution earned by the notes of the arrival

Round 28 took up the first idea of the [chord survey](chord-survey.md#1-let-the-notes-of-the-arrival-earn-a-dominants-resolution): a dominant followed by its tonic was paid as resolved even where the notes of the arrival spell another chord. The change kept withholds the payment where the bass struck at the arrival lies outside the expected chord and the notes sounding there spell another complete chord. It applies to `function.dominant_resolution` and `function.applied_resolution` alike. Figures are on `tune` against round 28's base (`runs/round28/base.json`); the runs and the screenshots are in `runs/round28/earned-resolution/`, which is not part of the repository.

## Summary

- **Kept:** full +0.023 [+0.005, +0.044], chord +0.04 [+0.02, +0.06], full eq +0.05 [+0.02, +0.07]; on `agreement-tune` full +0.10 [+0.05, +0.16]. Every check passes.
- **The three deceptive progressions of the survey (D01 to D03) are now read as the experts read them,** and D02's perfect authentic cadence has become a deceptive cadence.
- **The gain is a third of what was at stake.** The arrivals the survey counted fell from 2,325 frames to 862, but the net gain in full is about 300 frames, because many of the arrivals are read differently for other reasons too, and some arrivals that now read the right chord lose the key.
- **Four forms were measured.** The plainest form, and the one that ignores the bass, did not raise full; the narrow form applied to the dominant alone failed the stability check.

## What was at stake

`function.dominant_resolution` pays 0.75 for V, V7 or a leading-tone chord followed by the tonic of its key, and `function.applied_resolution` pays 0.75 for an applied chord followed by the chord it tonicizes. In D01 (Bach, chorale 2, m. 10) V65 moves to a complete F-sharp minor triad over F-sharp. Reading it as I costs 0.61 in the chord layer, for a bass outside the chord, and earns 0.75 in the key layer, so I wins.

- **Targeted error kind:** `root: third` in `harmo diagnose` (4.2% of `tune`, 55,708 frames; `vi` read as `I` is its third pair, 2,306 frames).
- **Frames at stake,** from `tools/chord_survey/resolution.py` at round 28's base, which match the survey's: 2,325 frames where the bass struck at the arrival lies outside the engine's tonic, the notes spell another complete chord and the expert has another root, against 908 at risk where the expert has the engine's root. With the bass outside alone, 3,505 against 2,510.
- **Second analyst:** in the departures table for `tune`, `root: a third away` has a ratio of 3.5 [2.8, 4.7], so the check does not apply.

## The music and the sources

The textbooks treat V–vi as the deceptive progression, the one that replaces the tonic the ear expects (Kostka, Payne and Almén 2023, pp. 88, 147). A deceptive progression results whenever a dominant is followed by something other than a tonic triad (p. 262), and applied dominants resolve deceptively as well, most often to the submediant of the chord they tonicize (p. 286). Burstein and Straus say that V–vi substitutes for V–I and makes a deceptive cadence when it ends a phrase (2016, p. 274). Caplin defines the deceptive cadence as the final root-position tonic replaced by another harmony, most often VI over the sixth degree (2024, p. 151).

The same sources also mark what must not be caught. Burstein and Straus say that vi6, the submediant over the tonic, is best heard as a tonic with an embellishing tone (2016, p. 280). A bass held over into the arrival is a pedal or a suspension, not the bass of a new chord. So the test asks for both a struck bass outside the tonic triad and a complete other chord.

**The listener.** The test reads only the slice on which the tonic segment opens: which notes sound there, and whether the lowest is struck there. A listener hears this as the chord arrives, so no later music is used.

## The forms

Fixed before measuring. The arrival is the slice on which the segment opens; its bass is its lowest note, counted only when struck there.

| form | the payment is withheld where | full | chord | full eq | verdict |
|---|---|---:|---:|---:|---|
| A, narrow | the bass is outside the chord and the notes spell another complete triad or seventh chord (`dominant_resolution` only) | +0.02 [+0.01, +0.04] | +0.04 [+0.03, +0.06] | +0.05 [+0.03, +0.07] | fails stability |
| B, plain | the bass is outside the chord | −0.01 [−0.06, +0.03] | +0.02 [−0.02, +0.06] | +0.03 [−0.01, +0.07] | fails accuracy |
| W, wide | the notes spell another complete chord on another root, wherever the bass lies | +0.01 [−0.05, +0.06] | +0.04 [−0.00, +0.08] | +0.04 [−0.01, +0.09] | fails accuracy |
| AA, narrow for both rules | as A, for `dominant_resolution` and `applied_resolution` | +0.02 [+0.005, +0.04] | +0.04 [+0.02, +0.06] | +0.05 [+0.02, +0.07] | **kept** |

- **B** charges every arrival over a bass foreign to the chord, which is also how a suspension or appoggiatura in the bass begins. Haydn and the Beethoven sonatas lost (−0.10 and −0.16), the chorales lost key (−0.13 [−0.28, +0.00]).
- **W** also catches a tonic under a sixth (vi6 over the tonic), which the sources call a tonic. It lost on the Beethoven quartets (−0.10 [−0.23, +0.02]) and the Well-Tempered Clavier.
- **A** raised full but marked more frames open while key now fell: open +0.025 [+0.002, +0.048] against key now −0.020 [−0.043, −0.001].
- **AA** adds the same test to the applied chords. Their deceptive resolutions are now no longer paid either, and the key layer no longer holds the applied reading open where the dominant's own is unpaid: open +0.011 [−0.012, +0.034], key now +0.001 [−0.017, +0.019].

In `applied_resolution` an arrival that fails the test earns nothing, neither the credit for a resolution nor the charge for an unresolved chord, so that only the payment is withheld, as in `dominant_resolution`.

## The checks, for the form kept

- **Accuracy:** full +0.023 [+0.005, +0.044] and chord +0.043 [+0.023, +0.064] on `tune`. On `agreement-tune` full +0.10 [+0.05, +0.16].
- **No corpus harmed:** the largest loss in full is the Beethoven quartets, −0.04 [−0.09, +0.00]. The chorales gain +0.10 [+0.04, +0.18].
- **Coverage,** at an equal mean offered: keys by layer +0.00 at 2.032; chords by layer −0.05 [−0.16, +0.01] on `tune` at 3.020 and −0.02 [−0.07, +0.00] on `agreement-tune` at 3.018; full on the joint list −0.00 [−0.07, +0.06] at 2.946. None fell.
- **Mechanism:** `root: third` fell by 606 frames, 77% of the frames the error kinds lost; no other kind fell by more than 86. The kinds that rose most were `root: step` (+100), `quality: missing seventh` (+84) and `key: subdominant, brief` (+80).
- **Not a convention:** full eq +0.046 [+0.024, +0.068].
- **Second analyst:** does not apply (see above). The gains are alike anyway: under full eq, main +0.08 [+0.04, +0.12], second +0.07 [+0.04, +0.11].
- **Stability:** settled key changes per bar +0.0001, and their distance from the analysts' rate −0.0001 [−0.0003, +0.0000]; the open share +0.011 [−0.012, +0.034] against key now +0.001.

Key falls by −0.013 [−0.026, −0.004] on `tune`. It is not a check, but it shows where the change is masked (see the places below).

## Cadences

The cadence detector reads the final reading, so it follows the chords:

- **MPS:** deceptive cadences found rise from 29 to 32 and matched from 7 to 10, F1 +8.1 [+0.0, +20.9]; perfect authentic cadences are unchanged.
- **Bach chorales:** perfect authentic cadences found fall from 676 to 670 and deceptive cadences rise from 20 to 27. The chorales' labels are untyped phrase endings, and some of the new deceptive cadences fall within phrases, so precision of any type falls −0.56 [−1.03, −0.11] and F1 −0.26 [−0.58, +0.05].
- **BPS:** one more deceptive cadence found, which no label confirms, F1 −4.8 [−11.4, +0.0].

No cadence F1 fell beyond its interval.

## The places in the viewer

Screenshots are `NAME-final.png` and `NAME-moment.png` in `runs/round28/earned-resolution/`.

- **D01** (Bach, chorale 2, m. 10): vi, as the expert. The chord before is now C-sharp minor, the expert's chord, in B minor (ii) where the expert has A (iii).
- **D02** (Bach, chorale 11, m. 21): VI in D minor, as both experts, and a deceptive cadence in place of the perfect authentic cadence.
- **D03** (Beethoven, Op. 18 no. 4/i, m. 83): VI, as the expert.
- **R02** (Beethoven, Op. 130/vi, m. 119): unchanged. Its error lies in the applied chord itself (C, E-flat and B-flat completed to viiø7/IV), not in the arrival, whose bass is in the chord.
- **G01** (Brahms, Op. 22 no. 1, m. 3, and three more bars like it): vi, where the engine read I64.
- **G02** (Bach, chorale 38, m. 2): vi, where the engine read I64; in m. 1 it now reads V6 as the expert does.
- **L01** (Bach, chorales 248 and 354, m. 3, the same music): E minor, the expert's chord, but read as ii in D a beat before the expert's change of key, where the experts have vi in G. The G reading is offered first at the moment. A chord fixed while the key is lost: this is where the key loss above comes from.
- **L02** (Beethoven, Op. 18 no. 5/i, m. 55, and m. 195 like it): a unison line after vi, now read as I6 where the expert and the base read iii. No dominant precedes it, so the rule does not act there; iii and I6 are offered as equally close, and the change tipped the tie by way of the readings before it.

## What remains

After the change, 862 frames of the narrow row remain (from 2,325) and 656 at risk (from 908). The remaining arrivals sampled by `resolution.py` are mostly not a payment for resolution: a tonic six-four (which the rule never pays), a vi7 over the sixth degree whose payment is already withheld but which the chord rules still read as I, or a dominant whose arrival the experts read as another dominant chord.
