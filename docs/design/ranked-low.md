# Expert readings held but ranked low (round 36)

Round 35 ([layered-search.md](layered-search.md)) found that the search can cheaply hold more, but that what it adds to the readings offered is about 47% unexplained, no better than what is offered already: the ranking, not the room, is the limit. Round 36 took the ranking as its target: where an expert's reading is in the search but scores too far below the reading ranked first to be offered, which rules push it down, and can a better rule lift it? The margins, the beam and the offer count stayed as they are. No rule change was kept.

## What pushes expert readings down

`harmo probe-ranked-low` ([commands.md](../commands.md#probes)) lists every expert label left out of the readings offered two quarter notes after a moment, whether the search holds it (in the beam or beside it), how far its best holder falls below the beam's best, and each rule's share of the difference between the two hypotheses since they parted (`trace_difference`). `tools/inspection/ranked_low.py` sums it. Figures are on `tune` at commit 73f10ca.

- **Most expert readings left out are not held at all.** Of 403,036 frames of expert labels not offered (both experts counted where there are two), the search holds 31.8%. Where nothing offered is acceptable, it holds 26.6%. Two bars after the moment (`--offer-lag 8`), where figure 1 of the checks judges what is offered, it holds only 3.8% of the labels left out where nothing acceptable is offered: a reading ranked low two quarter notes on is almost always gone two bars on.
- **One rule pushes hardest in most places.** Among the held labels, the rule whose push against the expert's reading is largest is `chord.ornamental_dissonance` for 30.2% of the frames (33.8% where nothing offered is acceptable), `key.modulation` for 26.0% (18.0%) and `function.diatonic_preference` for 9.5% (7.4%); no other rule reaches 7%. Two bars on, `chord.ornamental_dissonance` is the largest push for 45% of the few held readings.
- **The places are varied.** Read in the score, the ornamental cases include a melody note held over an arpeggiated accompaniment whose step comes only when the note is released (Fanny Hensel, Op. 9 No. 6, m. 2: C5 over E-flat major, read as vi6), scales and compound melodies in a single line (Beethoven, Op. 7/i, m. 21; Mozart, K. 332/iii, m. 68; K. 613, m. 98, where the experts hold V through a falling line and the engine reads I), and a held bass under a moving line (Hensel, Op. 9 No. 4, mm. 1–2, read as ii2 over the pedal where the expert hears I). Among the label pairs, inversions, sevenths and chords sharing two notes dominate; no one pattern holds more than about 2% of the frames.

## The same rules push unexplained readings down as much

A rule that pushes an expert's reading down is not wrong if it pushes poor readings down as hard. `harmo probe-ranked-low --contrast` lists up to four readings at each moment that the search holds but does not offer, with the practical verdict of each and of the reading ranked first, and the rules that separate them.

- **The pushes are alike.** For readings just outside the offer margin (a gap of 1.75 to 4), `chord.ornamental_dissonance` separates a right reading from the first by 0.78 on average and an unexplained one by 0.79. The largest excess against right readings is `function.diatonic_preference` (0.18 against 0.10), and the rules that push unexplained readings down most beyond right ones are `function.rare_seventh` (0.20 against 0.03) and `chord.compatibility` (0.36 against 0.26).
- **Where a rule alone keeps a reading out, it is mostly right to.** Counting the frames where one rule's push is larger than the reading's gap less the offer margin, so that without it the reading would be offered, no rule keeps out as many acceptable readings as twice the unexplained ones it keeps out, which is what the two-to-one rule of [Keeping a change](../measures.md#keeping-a-change) asks of added readings. Over every rule the ratio of acceptable to unexplained is at most 0.77 (`key.context_profile` and `key.area_duration`); `chord.ornamental_dissonance` is 0.26. Split by how the reading relates to the first, only readings in the parallel key come above 1 (`function.diatonic_preference` 1.77, `key.context_profile` 1.47, `key.modulation` 1.30).
- **The readings that would turn a moment acceptable are outnumbered twenty to one.** The useful case is a held acceptable reading below an unexplained first one (a gain); the harmful one is a held unexplained reading below an acceptable first one (a loss). Just outside the margin, gains are 2% to 7% as many as losses in every relation: another key 0.053, another root 0.028, the same root 0.019, an applied chord 0.021, the parallel key 0.068, and about the same in every corpus (0.004 to 0.051). Among the places where `chord.ornamental_dissonance` alone keeps the reading out, gains are 21,000 frames and losses 630,000. No feature of the notes outside either chord at the moment, as the ornamental rule hears them (accented, in the bass, followed by a step, a single line), separates them by more than about four to one. With round 35's budgeted search (`--near-copies 1 --beam 120 --chord-hypotheses 60`) the ratios are the same within a few hundredths.

So the rules as they stand rank the held readings about as well as their evidence allows: loosening any of them lifts many more unexplained readings than acceptable ones. The trials below confirm it.

## Forms tried

Each form was written down before it was benched, and benched with `bench --set tune --set agreement-tune` against the start of the round (`r36-base`, commit 73f10ca). Figures are changes on `tune`, in points or per moment, with 95% intervals; "best offered unexplained" is figure 1, "alternatives unexplained" figure 2, and "two to one" the change in acceptable alternatives per moment less twice the change in unexplained ones.

| form | best offered unexplained | alternatives unexplained | readings offered | two to one (whole) | order | verdict |
|---|---|---|---|---|---|---|
| A1: a nonchord tone's step looked for where the note is released, not in the next slice | +0.2 [+0.1, +0.3] | +0.8 [+0.5, +1.1] | +0.02 | −0.0164 [−0.0209, −0.0121] | +0.2 [+0.2, +0.3] | worse |
| B: A1 or the next slice | +0.2 [+0.1, +0.3] | +0.8 [+0.5, +1.2] | +0.02 | −0.0169 [−0.0212, −0.0127] | +0.3 [+0.2, +0.4] | worse |
| L0.75: nonchord tones of a single line cost 0.75 | 0.0 [−0.1, 0.0] | 0.0 [−0.3, +0.3] | +0.00 | −0.0011 [−0.0047, +0.0037] | +0.1 [0.0, +0.1] | no gain |
| L0.5: the same at 0.5, the weight `chord.compatibility` gives a line | −0.1 [−0.2, 0.0] | +0.5 [0.0, +1.0] | +0.01 | −0.0100 [−0.0167, −0.0028] | +0.2 [+0.1, +0.3] | fails two to one |
| L0.25: the same at 0.25 | −0.1 [−0.3, 0.0] | +1.0 [+0.3, +1.6] | +0.02 | −0.0185 [−0.0282, −0.0085] | +0.3 [+0.2, +0.4] | fails two to one |
| M0.5: a change of mode charged half a modulation | 0.0 [0.0, +0.1] | +0.1 [−0.1, +0.3] | 0.00 | −0.0003 [−0.0026, +0.0018] | 0.0 | no gain; key right −0.2 |
| M0: a change of mode not charged | +0.1 [0.0, +0.2] | 0.0 [−0.3, +0.3] | 0.00 | +0.0011 [−0.0023, +0.0047] | 0.0 | no gain; key right −0.3 [−0.5, −0.2] |
| P1: round 28's pedal form F5 (a held bass set aside at half, begun as a chord tone, not under its own chord as root) | 0.0 [0.0, 0.0] | 0.0 [−0.1, 0.0] | 0.00 | +0.0007 [−0.0002, +0.0017] | 0.0 | no gain |
| P2: the same, set aside fully (F4) | +0.1 [0.0, +0.1] | +0.1 [−0.1, +0.3] | 0.00 | −0.0016 [−0.0042, +0.0007] | 0.0 [0.0, +0.1] | no gain |
| D1, a diagnostic: `key.modulation` at 0.875 | +0.1 [0.0, +0.1] | +0.3 [+0.1, +0.5] | −0.01 | −0.0012 [−0.0040, +0.0015] | −0.1 [−0.2, 0.0] | worse |

The order figures are from the unpaired check that applied when the forms were run; the order check is now paired by moment ([check-changes.md](../check-changes.md)), but no form is rejected on order alone.

- **A1 and B** follow Temperley's measure of an ornamental tone, the time from its onset to the next note a step away (2001, pp. 151, 155), and Kostka, Payne and Almén's classing of nonchord tones by how they are left (2023, p. 186). The rule asks only whether the next slice attacks a note a step away, so a melody note still sounding there never counts as resolved. Looking where the note is released makes every such note cheaper under every chord: more readings that absorb notes as embellishments win, and they are as often wrong as right.
- **L** retries round 25's line weight for `chord.ornamental_dissonance` ([single-lines.md](single-lines.md)), with the same sources (Temperley 2001, p. 160; Kostka, Payne and Almén 2023, p. 213; Caplin, p. 468). Round 25 rejected it on Stability, which is no longer a check. Under the present checks it lowers the unexplained best offered by about 0.1 point at 0.5 and 0.25, but the readings it adds are mostly unexplained, most of all in Bach's solo chaconne (Variations and grounds: alternatives unexplained +8.1 at 0.5, +13.7 at 0.25), where the implied harmony of a single line is what the experts label.
- **M** follows Kostka, Payne and Almén: parallel keys share a tonic, so "we do not use the term modulation" for a move between them, but change of mode or mode mixture (2023, p. 298; also pp. 300, 362). The parallel key is the one relation where the probe found acceptable readings kept out more often than unexplained ones. Charging a change of mode less does not offer them more often: the reading ranked first moves to the parallel key where the expert keeps the key and writes mixture, so the key alone falls from right to defensible.
- **P** retries the pedal of round 28 ([pedal.md](pedal.md)) under the present checks. It changes almost nothing: the pedals it would read are too few, and the held roots it misreads offset them.

## Round 35's budgeted search, measured again

With no rule change kept, the combination asked for is round 35's budgeted form on its own, against this round's base (merged with the paired order check of 73c4ade): best offered unexplained −1.3 [−1.4, −1.2] and right +2.2 [+2.1, +2.4]; both views offered +3.8 [+2.4, +5.6] for the key and +1.2 [+0.6, +1.8] for the chord; 0.13 more readings offered, whose alternatives are unexplained +0.2 [−0.3, +0.7]; two to one −0.0437 [−0.0516, −0.0359]; order, now paired, +0.6 [+0.5, +0.7] (+0.6 [+0.4, +0.8] on `agreement-tune`). It still fails two to one and order.

## Next

The probe says where not to look: no existing rule, loosened or tightened in one kind of place, separates the held acceptable readings from the held unexplained ones. A fix has to bring evidence the rules do not use yet, and it should be judged first with `probe-ranked-low --contrast`, by whether its gains outnumber its losses, before it is benched. Two leads from the places read: a melody note that resolves only once it is released, judged together with what the accompaniment does meanwhile, rather than every note held over a moving texture; and a single line whose implied harmony continues the chord before it, judged by whether the line outlines that chord on its beats, since the chaconne shows that a line weight alone cannot tell where the line names new chords.

# Round 37: the two leads tried

Round 37 took the two leads above as its target. Neither gave a change that the checks keep, and the engine is as it was at its start (f0fade7). The trial forms are in commit 91e3ed8, off by default, and were removed after it.

## Screening a trial before benching it

`harmo probe-ranked-low --contrast --form FILE` ([commands.md](../commands.md#probes)) gives each reading held but not offered its gap under a trial's rules as well as under the engine's: the gap less the rules' differences between the two hypotheses plus those under the trial. `ranked_low.py --form` counts the frames of the held readings that the trial would bring inside the offer margin of 1.75, as gains (an acceptable reading below an unexplained one ranked first) and losses (an unexplained reading below an acceptable one), and all the acceptable and unexplained readings it lifts, whatever is ranked first. The search runs under the engine's rules, so the screen sees only what the trial does to the readings already held, not the readings offered that it would push out or a change in the reading ranked first. Lifting readings at random gives gains about 5% as many as losses, the rate round 36 found in the margin's band.

## The forms

Each form was written down before it was run. All are in `chord.ornamental_dissonance` or `chord.implied_harmony`, the chord rules that decide a nonchord tone's cost and a single line's implied chord.

**Lead 1, a melody note held over a moving accompaniment.** Round 36's A1 found the step of every held note where it is released and made all of them cheaper. These forms judge the note against what the accompaniment does meanwhile, so that they favour only the chord that the accompaniment sounds. An upper note outside the chord that is still sounding in the next slice is costed as a note resolved by step (`step_resolution`, 0.3) when it is released within two quarter notes of the slice and moves by step to a member of the chord, and:
- **H1:** every other note sounding until then is a member of the chord, and another note is struck meanwhile;
- **H2** (a control): another note is struck meanwhile, whatever it is;
- **H3:** as H1, judging only the notes struck meanwhile;
- **H4:** as H1, for a note of the melody voice, where the accompaniment strikes two or more pitch classes meanwhile and sounds the chord's root and third;
- **H5:** as H1, where the accompaniment sounds the chord's root and third.

The sources: a suspension is held while the other parts move to the chord it belongs to (Kostka, Payne and Almén 2023, p. 195), and appoggiaturas of the nineteenth century can last longer than a beat over a slow harmonic rhythm in a homophonic texture (p. 206).

**Lead 2, a single line's beats.** Where every note of a line is followed by a step, the root is chosen so that the chord tones fall on the strong beats and the ornamental tones on the weak ones (Temperley 2001, p. 154); the nonchord tones of an unaccompanied line are recognised from the harmonies it implies (Kostka, Payne and Almén 2023, p. 213).
- **S0.5, S0.25:** in a single line, a nonchord tone off the beat costs 0.5 or 0.25 of its cost where the line's notes struck on the beats, from the last beat at or before the slice to the last within two quarter notes after it, are all members of the chord and sound two or more of its pitch classes. Unlike round 36's L forms, the weight applies only to the chords the beats outline.
- **T:** `chord.implied_harmony`, which charges a new chord opening on a single line and repays it by how much better the line's first two quarter notes fit the new chord than the old, counts only the line's notes struck on a beat (all of them where none is). **T05** is T at twice the rule's weight (0.5), and **T2** counts the notes on a beat at twice their time instead of only them.

## Results

The screen is on `tune`, in frames of held readings lifted into the margin. The bench figures are changes on `tune` against the base run of the round (`r37-base`, f0fade7), with 95% intervals: "best offered unexplained" is figure 1, "alternatives unexplained" figure 2, "unexplained per moment" the alternatives of figure 4 by layer, "two to one" the change in acceptable alternatives per moment less twice the change in unexplained ones, and order the paired order check.

| form | screen: gains / losses | screen: acceptable / unexplained lifted | best offered unexplained | alternatives unexplained | readings offered | unexplained per moment, chord | unexplained per moment, key | two to one (whole) | order | verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| H1 | 267 / 4,920 | 1,396 / 6,228 | 0.0 [0.0, 0.0] | +0.1 [0.0, +0.2] | 0.00 | +0.0009 [+0.0003, +0.0015] | +0.0001 [−0.0002, +0.0005] | −0.0016 [−0.0033, −0.0001] | 0.0 [0.0, 0.0] | worse (chord alternatives) |
| H2 | 2,108 / 53,014 | 18,916 / 62,489 | 0.0 [−0.1, 0.0] | +0.4 [+0.2, +0.6] | +0.01 | +0.0066 [+0.0052, +0.0081] | +0.0002 [−0.0006, +0.0009] | −0.0086 [−0.0115, −0.0052] | +0.1 [+0.1, +0.2] | worse |
| H3 | 302 / 5,713 | 1,704 / 7,334 | 0.0 [0.0, 0.0] | +0.1 [0.0, +0.2] | 0.00 | +0.0010 [+0.0003, +0.0017] | +0.0002 [−0.0002, +0.0006] | −0.0015 [−0.0032, +0.0001] | 0.0 [0.0, 0.0] | worse (chord alternatives) |
| H4 | 20 / 188 | 79 / 288 | 0.0 [0.0, 0.0] | 0.0 [0.0, 0.0] | 0.00 | −0.0001 [−0.0002, 0.0000] | 0.0000 [−0.0001, +0.0001] | +0.0001 [0.0000, +0.0003] | 0.0 [0.0, 0.0] | no gain |
| H5 | 140 / 1,703 | 672 / 2,185 | 0.0 [0.0, 0.0] | 0.0 [−0.1, 0.0] | 0.00 | 0.0000 [−0.0003, +0.0003] | 0.0000 [−0.0003, +0.0002] | +0.0003 [−0.0006, +0.0013] | 0.0 [0.0, 0.0] | no gain |
| S0.5 | 56 / 1,223 | 234 / 2,062 | 0.0 [0.0, 0.0] | 0.0 [−0.1, +0.1] | 0.00 | 0.0000 [−0.0007, +0.0009] | +0.0002 [−0.0001, +0.0006] | +0.0001 [−0.0014, +0.0016] | 0.0 [0.0, 0.0] | no gain; Other keyboard +0.029 chord unexplained per moment |
| S0.25 | 80 / 1,699 | 318 / 2,673 | 0.0 [0.0, 0.0] | 0.0 [−0.2, +0.1] | 0.00 | 0.0000 [−0.0009, +0.0008] | +0.0003 [0.0000, +0.0006] | +0.0003 [−0.0014, +0.0021] | 0.0 [0.0, 0.0] | no gain |
| T | 175 / 1,562 | 775 / 2,143 | 0.0 [0.0, +0.1] | −0.1 [−0.3, 0.0] | 0.00 | −0.0015 [−0.0023, −0.0006] | +0.0002 [−0.0002, +0.0006] | +0.0021 [+0.0002, +0.0039] | 0.0 [0.0, 0.0] | worse: both chords offered −0.3 [−0.6, −0.1]; Variations and grounds +1.3 best offered unexplained |
| T05 | 916 / 15,427 | 6,498 / 18,825 | +0.1 [0.0, +0.1] | −0.2 [−0.5, +0.2] | 0.00 | −0.0007 [−0.0037, +0.0014] | −0.0002 [−0.0008, +0.0003] | +0.0017 [−0.0029, +0.0069] | 0.0 [0.0, +0.1] | no gain; Variations and grounds −1.6, Other keyboard −3.5 right or written differently |
| T2 | 37 / 479 | 227 / 705 | 0.0 [0.0, 0.0] | 0.0 [−0.1, +0.1] | 0.00 | 0.0000 [−0.0004, +0.0005] | +0.0001 [−0.0002, +0.0004] | −0.0003 [−0.0015, +0.0008] | 0.0 [0.0, 0.0] | no gain |

H4, H5, T, T05 and T2 were benched before they were screened, since a bench of `tune` and `agreement-tune` takes about forty seconds; each was screened afterwards, and none would have passed.

- **No form passes the screen.** The best ratio of gains to losses is 0.11 (H4 and T), about twice the rate of lifting at random and a tenth of what the screen asks; counted over every reading lifted, acceptable ones are at most 0.36 as many as unexplained ones (T05), where the two-to-one rule asks for 2.
- **Judging the held note against its accompaniment narrows the change but does not make it better.** H1 lifts a tenth as many readings as H2, its control, but no larger a share of acceptable ones (0.22 acceptable per unexplained one lifted, against 0.30), and its gains are as rare (0.05 of its losses, against 0.04). What it lifts are mostly other readings of the same notes: a seventh chord or another inversion that takes in the accompaniment's moving note (in a sample of the readings lifted, IV43 where the experts read I, most often in the chorales), and the same chord in another key, which the chord rules cannot tell apart. Asking the accompaniment to sound the chord's root and third, or the note to be the melody's (H4, H5), leaves too few places to move any figure.
- **The beats of a single line do not tell its chords apart either.** S lifts readings that differ from the reading ranked first only in inversion (I against I64, I6 against I) or in key (V in B-flat against I in F), since the beats outline every inversion of a chord in every key. T, which reads the line's implied chord from its beats, makes the chord alternatives better (unexplained per moment −0.0015) but offers both experts' chords less often and loses most in the collection it was meant for: in Variations and grounds, the chaconne and three other grounds, the unexplained best offered rises by 1.3 points. Counting the beats twice rather than alone (T2) changes nothing, so the beat is no better evidence of a line's chord than the time each note sounds.

## Next

The two leads add evidence the rules did not use, and the screen shows it is evidence of the wrong kind: both are judgments of the chord layer, which sees a chord and its notes but no key and no function, and the readings they lift are mostly the same chord in another key or inversion, or a seventh chord that takes in a moving note. Two directions remain. One is to look for evidence that separates readings of the same notes: the bass that a held note sounds over, for inversions, and the key context for the same chord in another key, which belongs to the key layer. The other is to stop trying to lift held readings: round 36 and this round find no rule change that brings in more acceptable readings than unexplained ones, so the readings offered may be improved more by leaving out poor alternatives than by adding good ones.

# Round 38: what the offer margin leaves out

Round 38 took the offer margin itself as its target: it leaves out every reading whose hypothesis falls more than 1.75 below the best, as a calibration set it ([search.md](../search.md#how-each-value-was-set)), whatever the reason the reading ranks low. The question was whether the score gap is good evidence against the readings it leaves out, and where it is not, what to do instead. Figures are on `tune` at commit c0896ec, two bars after each moment (`--offer-lag 8`) unless stated.

## What the margin leaves out

- **Two bars on, the margin leaves out few expert readings; the search has dropped most of them.** Where nothing offered two bars after a moment is acceptable, the search holds only 3.8% of the expert labels left out there (5,909 of 157,199 frames, both experts counted), and `harmo probe-lost` finds that for 9.1% of the music no hypothesis held two bars on reads the moment acceptably, against 10.0% where nothing offered is. Widening the margin can therefore lift figure 1 by at most about 0.9 points.
- **The gap tells acceptable alternatives from unexplained ones only weakly.** `harmo probe-ranked-low --contrast --offer-margin 0 --related-key-offers 0` lists the four best readings held beside the first at each moment, offered or not. Over those within a gap of 6, the gap alone separates acceptable readings from unexplained ones with an area under the ROC curve of 0.57, where 0.5 is chance; 45% of the alternatives within a gap of 1 are unexplained and 51% of those beyond 4.
- **What separates them is how the reading differs from the first.** The probe now gives, for each reading, whether it differs from the first in key, in chord or in both, and how (`differs_in`, `relation`, as `probe-offers` names them). `tools/inspection/ranked_low.py --by-gap` gives the share acceptable by gap:

| differs from the first in | gap 0–1 | 1–1.75 | 1.75–2.5 | 2.5–4 | 4 and more |
|---|---|---|---|---|---|
| chord (the same key) | 0.44 | 0.30 | 0.31 | 0.27 | 0.20 |
| key and chord | 0.31 | 0.18 | 0.20 | 0.16 | 0.11 |
| key: a fifth apart | 0.71 | 0.62 | 0.51 | 0.46 | 0.36 |
| key: tonicization against modulation | 0.79 | 0.77 | 0.76 | 0.79 | 0.83 |
| key: relative | 0.74 | 0.70 | 0.68 | 0.71 | 0.71 |
| key: parallel | 0.82 | 0.74 | 0.76 | 0.77 | 0.75 |
| key: another | 0.65 | 0.58 | 0.51 | 0.42 | 0.40 |

  Where the reading differs in chord, the gap is evidence: the further below, the more often unexplained. Where it reads the first reading's chord in a closely related key, one that one reading tonicizes where the other modulates to it, the relative key or the parallel key, about three in four are acceptable at every gap, and as many beyond a gap of 4 as within 1. Two quarter notes after the moment the table is the same (0.79 to 0.89 for these three relations at every gap). For these readings the margin's cut is arbitrary: it leaves out readings as good as those it keeps.
- **Why they rank low.** The rules that separate them from the first are the key rules (`key.segment_profile`, `key.context_profile`, `key.signature`, `key.modulation`) and `function.diatonic_preference`, and they push acceptable and unexplained readings of this kind down alike (`key.segment_profile` by 0.71 against 0.66 beyond the margin). These rules weigh how readily a listener changes key, and on that the sources leave the analyst a choice: the line between tonicization and modulation "is not clearly defined" (Kostka, Payne and Almén 2023, p. 298), a move to the parallel key is a change of mode rather than a modulation (p. 298), and the relative key shares the signature, and so the chords, toward which minor-mode music has "a decided tendency to drift" (p. 105). Round 36's mode forms (M0, M0.5) found that charging such moves less moves the reading ranked first to the other key without offering both. `harmo explain` gives the same account at a single place: at Mozart's K. 330/iii, m. 124, it reads the C7 chord as V7/IV in C or V7 in F, weighs that "music tends to stay in the key it is in" (Temperley, p. 188) and that no cadence in F has confirmed the key (Kostka, Payne and Almén, p. 316) against the B-flat, and concludes that "so far the music leaves the question open". So the round left the rules as they are and changed what the score gap is used for: it still ranks the readings, but no longer decides alone whether such a reading is offered.
- **How the verdicts credit them.** Beyond the margin, where the first is offered alone, the tonicized-against-modulated readings are mostly right or written differently (2,603 of 3,581 frames), credited where the expert tonicizes or modulates nearby. The relative and parallel readings are mostly defensible (3,065 of 5,376), which the practical verdict grants by the relation alone wherever the chord is the expert's ([practical-measures.md](practical-measures.md)). Read in the score, some of these are poor alternatives: for the opening tonic of Mozart's K. 330/iii in C major, `analyze` then offers III in A minor (−2.7), and VII in A minor for its first dominants.

## Forms tried

Each form was written down before it was benched; all leave the search, the reading ranked first and the reading at the time unchanged. A reading is **related** when it has the first reading's chord and inversion in a key that one reading tonicizes where the other modulates, or the relative or parallel key. The forms were trial values of `--related-key-offers` and `--related-key-layer` in commit 19262b2 and were removed after it, except K11, the default (`--related-key-offers 1`), and K9 (`--related-key-offers 2`).

- **K1:** every related reading the search holds is offered, whatever its gap, in the order of the scores, within the offer count.
- **K5:** K1, the related readings listed right after the first, ahead of the other alternatives, which the count may then leave out.
- **K7:** K5, the related readings beyond the margin taking only the places the readings within it leave free.
- **K8:** K1, only at moments where nothing is offered within the margin beside the first, so that nothing is reordered.
- **K9:** K8, adding only the best-scoring related reading.
- **K10a, K10b, K10c:** the readings offered by layer, which figure 3 judges: a key held by a related reading is offered whatever its shortfall, in the places the keys within the key margin leave free (a); the same, with the related reading among the numerals (b); only the best such key, where the key layer offers one key alone (c).
- **K11:** K9 for a key that one reading tonicizes where the other modulates to it only, leaving out the relative and parallel keys, whose credit rests on the relation alone.

Figures are changes on `tune` against the start of the round (`r38-base`), with 95% intervals.

| form | best offered unexplained | alternatives unexplained | readings offered | unexplained per moment, key | unexplained per moment, chord | two to one (whole / key / chord) | order | verdict |
|---|---|---|---|---|---|---|---|---|
| K1 | −0.1 [−0.1, −0.1] | −3.2 [−3.5, −2.8] | +0.07 | +0.0051 | +0.0067 | +0.023 / +0.055 / +0.050 | +0.5 [+0.4, +0.6] | worse order |
| K5 | 0.0 [−0.1, 0.0] | −5.0 [−5.6, −4.5] | +0.09 | +0.0080 | −0.0005 | +0.047 / +0.061 / +0.087 | 0.0 [−0.1, +0.1] | no gain in figure 1; best offered chord unexplained +0.1 [0.0, +0.1]; Textbooks right −1.4, order +1.1 |
| K7 | −0.1 [−0.1, −0.1] | −4.0 [−4.3, −3.6] | +0.09 | +0.0077 | +0.0074 | +0.031 / +0.066 / +0.066 | +0.1 [+0.1, +0.2] | worse order |
| K8 | −0.1 [−0.1, −0.1] | −3.0 [−3.3, −2.7] | +0.05 | +0.0024 | +0.0031 | +0.025 / +0.042 / +0.040 | 0.0 [0.0, 0.0] | Textbooks order +1.2 [+0.6, +1.9] |
| K9 | −0.1 [−0.1, −0.1] | −2.3 [−2.5, −2.1] | +0.04 | +0.0016 | +0.0027 | +0.018 / +0.033 / +0.030 | 0.0 [0.0, 0.0] | passes, with Textbooks key alternatives +0.0136 per moment (earned); not chosen |
| K11 | 0.0 [0.0, 0.0] | −1.0 [−1.1, −0.9] | +0.01 | +0.0001 | +0.0010 | +0.008 / +0.013 / +0.011 | 0.0 [0.0, 0.0] | kept |

The K10 forms change only the readings offered by layer. Against K9, both experts' keys are offered by layer 1.6 points more often [+0.6, +2.9] on `tune` with K10a, at 2.24 keys offered rather than 2.03, and 0.6 [+0.2, +1.0] with K10c, at 2.12; K10b adds 0.2 [0.0, +0.4] for whole numerals. Widening the key margin from 2.5 to 3.0 gives 1.8 [+1.0, +2.7] at 2.29 keys, so at an equal number offered the related keys are no better than the next keys by shortfall, and none of the K10 forms was kept.

- **The order check decides among them.** A related reading added behind an unexplained alternative counts against order, since an acceptable reading is then listed behind an unexplained one; that is K1's loss. Listing related readings right after the first (K5, K7) moves unexplained related readings ahead of acceptable chord alternatives instead. At a moment where the first reading is offered alone, one related reading after it cannot put an unexplained reading ahead of an acceptable one where the run without it offered one, and K9 keeps to that; K8, adding up to three, lists an unexplained one ahead of an acceptable one in the textbook examples.
- **K9 and K11 both pass the checks.** K9 lowers the unexplained best offered on `tune` by 0.1 [−0.1, −0.1] (right +0.3 [+0.3, +0.4]) and the alternatives' unexplained share by 2.3 points; on `agreement-tune` the alternatives' share falls 2.0 [−2.4, −1.6]. In the textbook examples it adds 0.21 readings per moment and their unexplained key alternatives rise 0.0136 per moment [+0.0038, +0.0259], above the guide of 0.01, though their two-to-one figure for keys rises 0.169 [+0.127, +0.211]. K11 leaves the best offered unexplained as it is (right +0.1 [+0.1, +0.1]) and lowers the alternatives' unexplained share by 1.0 point [−1.1, −0.9] on `tune` and 0.8 [−1.1, −0.6] on `agreement-tune`, earns its readings two to one in every layer, leaves the order unchanged and moves no collection by more than the guide (Textbooks right among the alternatives −0.5, unexplained key alternatives +0.0052 per moment). Both experts' views (figure 3) move under neither, since they are judged on the readings offered by layer.
- **K11 was kept.** Most of what K9 adds beyond K11 is the relative and parallel readings, credited as defensible by their relation alone, and some of them, as in K. 330/iii above, are not readings a teacher would put forward. The readings K11 adds are mostly ones the experts write: V7 in F beside V7/IV in C, where the expert modulates. The target of the round was expert readings left out by the margin, and these are the ones it brings back.

## Next

The relative and parallel readings beyond the margin are acceptable as often as the tonicized ones by the verdicts, but by a rule of the verdicts that the judged sample checked only on the reading ranked first; a judged sample of them as alternatives would say whether they should be offered too (K9). In the layers, the related keys are no better than the next keys by shortfall (K10), so the key margin there is not arbitrary in the same way. Beyond that, the search, not the margin, is what loses most expert readings within two bars (96% of those left out where nothing offered is acceptable); round 35's budgeted search holds more of them but offers what it adds no better than now, so it is worth retrying with offers chosen by how a reading differs from the first rather than by its gap alone.
