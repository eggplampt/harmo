# Missed chords: what holds them back

This record describes why the engine misses chords that analysts hear, and the changes that were tested in round 14. Figures are on `tune` with the round 13 rules (commit f3e6bee) unless stated.

## The errors

- **The engine misses chords rather than mishearing them.** A missed chord is a change of root in the main analysis where the top reading has no change of root within a sixteenth note. `harmo diagnose` reports them: 8,561 missed chords over 72,118 frames, 5.4% of `tune`, where the analysts agree. 78% of those frames have the right key.
- **Most are brief.** 34% last an eighth note or less, 29% up to a quarter, 21% up to a half note.
- **The existing error kinds hide them.** Their frames fall under a root a fifth away (25%), a third away (24%), timing (11%) and a step away (11%), so no earlier round targeted them.

## Where they are in the search

- **The finer segmentation is proposed.** At the slice where the analyst's chord begins, a chord hypothesis opens a segment there on 95% of these frames, and 65% hold the analyst's chord itself.
- **It falls behind and is pruned.** Two quarter notes later, in the beam that offered readings come from, the analyst's chord is held on only 41% of the frames, with a mean shortfall of 1.26 where it is held. Where it is gone, it was pruned on 33 points of 59, by the limit on chord hypotheses (19) and the beam width (14).
- **Chord rules hold it back.** Two thirds of the score gap come from the chord layer, led by `chord.ornamental_dissonance` (a third of the gap): the engine hears the brief chord's notes as non-chord tones over the chord before.

## What perfect segmentation would buy

`bench --oracle boundary` rewards opening a segment wherever the main analyst changes root, without naming the chord. The bound is +2.1 full and about +2.8 chord, with offered readings falling as the oracle pushes rival segmentations below the margin. Even with the boundary given, the new segment holds the analyst's chord on only 57–60% of its frames. Charging every change the analyst does not make (`boundary-both`) gains no more: the engine's extra changes are mostly not chord errors.

## Expectation of chord succession does not tell them apart

Analysts may hear brief chords because they expect idiomatic successions (Caplin 2024, pp. 21–22; Temperley 2001, p. 164). `harmo probe-succession` tested this both ways, with the top reading against the main analyst, on frames with the key right:
- **On Kostka, Payne and Almén's chart of normal progressions** (2023, ch. 7, p. 105), the analyst's sequence scores higher at 59% of missed chords, and the engine's at 66% of the engine's own extra chords. 84% of missed chords and 87% of extra chords are entered by a normal move. The chart rewards having a change, not having the right one.
- **Counting retrogressions alone, or root motion without a key,** gives the same balance.
- **A profile of embellishing chords** (`--embellish`: bass entering and leaving by step, a weak onset, the same chord or function on both sides; Kostka, Payne and Almén 2023, pp. 106, 118–119, 137) fits the engine's extra chords more often than the missed ones (all four together: 4.6% of missed, 8.6% of extra). It marks where the analyst and the engine disagree, not which is right.
- **Metric position does separate them.** 27% of missed chords begin on a downbeat, against 13% of extra chords.

## What was changed

- **Kept: a struck bass outside the chord on a strong beat.** In 73% of missed chords on a downbeat the bass moves, and the engine holds the chord from before the barline, hearing the upper voices' suspensions and appoggiaturas as the old chord. `chord.ornamental_dissonance` now charges a non-chord tone in the bass, attacked at the half bar or downbeat, 1.5 times more (Kostka, Payne and Almén 2023, pp. 195–196, 211). Chord +0.11 [+0.05, +0.17], full +0.07 [−0.00, +0.15], coverage unchanged at an equal number offered. Where the bass is common to both chords, which covers most downbeat misses, no rule of the bass can help.
- **Not kept in round 14: a segmentation rival in the beam.** `chord.segmentation_rival` (branch `r14-seg-rival`, switched off) lets a new chord open after the best hypothesis whose last chord is recent and after the best whose last chord is older, so that the finer and the coarser segmentation both continue, as `chord.seventh_rival` does for a triad and its seventh chord. It offers more of the analysts' chords where they disagree (chords by layer on `agreement-tune` +2.7 [+1.4, +4.0] at an equal number offered, full on the joint list +1.4 [+0.6, +2.1]), and the analyst's chord is offered on 33.5% of missed-chord frames against 29.7%. But full on `tune` falls −0.09 [−0.18, −0.01] at a cost of 0.5, and more without a cost. A wider beam does not remove the loss, so it comes from the final reading choosing the newly reachable fine segmentations, which the rules score higher but which are often wrong.

## Round 15: two levels of detail

Round 15 kept the segmentation rival and changed where its segmentations are held. A chord that began within the last two quarter notes and a chord held longer are now two **levels of detail** of the same music, and a new segment opened after the rival of the other kind is held beside the beam rather than in it, with the hypotheses descending from it: the best 8, reading at most 4 chord hypotheses. They never enter the beam or lead into a hypothesis of the beam, and they take no part in the final ranking or the reading at the moment, so every accuracy figure, the stability and key status figures and the revision window are unchanged by construction. Readings are offered from them beside the beam's, with gaps measured from the beam's best hypothesis, and `analyze` marks such a reading as finer or coarser than the top reading.

Against round 14's end (figures on `agreement-tune` at an equal number offered, with the offer margin lowered to 1.6 and the chord margin to 2.3 to match the number offered):
- **Coverage:** both analysts' chords offered by layer +2.3 [+1.3, +3.3], keys by layer +0.7 [+0.2, +1.2], full on the joint list +1.8 [+1.1, +2.4]. On `tune-tavern`, chords +2.8 [+2.2, +3.6] and full +1.9 [+1.3, +2.9], keys unchanged.
- **Missed chords:** the analyst's chord is offered by layer on 34.0% of missed-chord frames on `tune`, against 29.7%, and 33.6% at the lowered margins.
- **Cost:** about 15% more search time.

Variants measured:
- **The rival's cost** now changes only the offered readings. 0 offers more than 0.5 or 1 at an equal number offered (chords by layer +2.3, against +1.8 at 0.5), so it is 0.
- **The quota** matters little: 4, 8, 16 and 32 hypotheses all gave chords by layer +2.3 to +2.6 at an equal number offered, at 12% to 35% more search time.
- **Nesting**, letting the hypotheses at the other level of detail open segments after their own rivals of detail, changed nothing outside the noise. They always open segments after the best of themselves, which lets the finer segmentation leave its brief chord on time.
- **Measuring gaps from the best of all the hypotheses** rather than the beam's best changed nothing: a hypothesis at the other level of detail never scored above the beam's best on these sets, since each opens after a parent that leads into its reading no better than the beam's.

## Round 15: the brief chord's notes are not misjudged

Round 15 asked whether `chord.ornamental_dissonance` charges the brief chord's notes as dissonances that the analyst's chord would not charge. A probe (branch `r15-ornamental`, not merged) recomputed the rule's charge note by note over each missed chord's first two quarter notes, under the analyst's chord and under the top reading's, on `tune`:
- **Within the brief chord, the rule favours the analyst's chord.** Where the chord was held at its first slice and pruned within two quarter notes (2,319 chords), it favours the analyst's chord on 72% of them and the top reading's on 18%, by 0.17 on average. Of about 7.2 notes per chord, 4.6 belong to both chords, so these passages are ambiguous.
- **It favours the finer chord more where the analyst has none.** Over the engine's extra chords it favours the finer chord by 0.97, so a rule friendlier to brief chords would mostly add extra chords.
- **The gap arises after the brief chord ends.** Where the analyst's chord is held but behind, the rule's share of the gap is −0.22 within the chord and +0.51 after it, of which +0.46 comes from the holder keeping the brief chord over the next chord's notes. On 78% of the chords where the holder overstays, no hypothesis in the beam both holds the analyst's chord and leaves it on time.

The rule correctly charges a segmentation that runs past the analyst's change, so no change was made to it. The fault lies in which segmentations the search keeps, which is why the hypotheses at the other level of detail open new segments after the best of themselves.

## Round 16: the full attack as a level of detail

`chord.full_attack` favoured a chord change where every sounding note, three or more, starts together (Kostka, Payne and Almén 2023, p. 200). In the beam it matches a convention: at a weight of 0.25 on `tune`, full +0.48 [+0.31, +0.65] but full eq +0.01 [−0.16, +0.17], and keys by layer −1.4 [−2.4, −0.6] at an equal number offered, because the gain is the same chord relabelled at a full attack (I6 then I, V then V7) while timing errors grow. Round 16 tried it as a level of detail instead (branch `r16-full-attack`, off by default): a chord held over a full attack and a chord opened on one became two levels of detail, as a brief and a held chord are for `chord.segmentation_rival`.
- **The top reading is unchanged,** as for any level of detail.
- **Coverage rises a little:** on `agreement-tune` at an equal number offered, full on the joint list +0.30 [+0.12, +0.53], chords by layer +0.29 [−0.02, +0.62], keys +0.22 [−0.02, +0.66]. Larger quotas give about the same, and search time does not change.
- **The gain is not where it was aimed.** Where analysts disagree on the inversion or the seventh of the same chord, both readings are offered no more often than before (`diagnose`: 21.2% to 21.0% and 56.2% to 56.2% on `agreement-tune`). Where the other reading is missing, it was most often never held (for the inversion, 2,142 of 6,085 frames), which is a question of the bass rather than of where the chord changes, or it is held about 2.4 to 2.9 below the best, a gap that a hypothesis held beside the beam cannot close.

It was therefore not kept. The convention gain in the beam came from reordering readings the beam already holds, not from holding new ones.

## Conclusion

A single segmentation is close to what the chord rules can decide. The evidence that would favour the analyst's brief chords, other than a moving bass on a strong beat, is shared equally by the engine's extra chords. The finer and coarser segmentations are better treated as two levels of detail, both offered. Held in the beam, as in round 14, the segmentation rival cost full; held beside it, as since round 15, it offers both at no cost to the top reading.

## Round 21: the rules, not the search, hold missed chords back

Round 21 asked again whether missed chords are lost by the search or by the rules, with a cleaner comparison than the one `diagnose` gives. `diagnose` compares the top reading with the best hypothesis in the beam that holds the analyst's chord, which is usually one that holds it too long (round 15). `harmo probe-splice` instead rescores the top reading's own path with the analyst's chord put in for its span, in the top reading's key, and compares the two scores. Figures are on `tune` with round 21's starting rules (commit d475481).
- **The rules prefer the top reading at most missed chords.** The spliced path scores lower on 89% of the frames of missed chords on `tune` (60,879 of 68,381) and 85% on `agreement-tune`, by a median of 1.14. It scores higher, so the search lost a reading the rules prefer, on only 4,011 frames on `tune` (0.3% of its frames). Of those, most are chords not proposed at their onset, where the notes on the beat do not yet spell them; pruning removed few.
- **No single rule decides.** The deficit is spread over `chord.completeness` (+0.53 of a mean −1.70), `function.diatonic_preference` (+0.32), `chord.strong_beat` (+0.22) and others. Brief chords lose mostly because they sound incomplete and change off the beat, longer ones because of `chord.ornamental_dissonance`.
- **Rivals of detail in the beam still cost accuracy.** With `--detail 0`, which puts the segmentation rivals back in the beam as in round 14, full on `tune` falls by 0.20 [−0.30, −0.09].
- **Perfect segmentation is still worth about two points.** `bench --oracle boundary`, rewarding a new segment at each of the analyst's changes of root, gains full +2.13 [+1.88, +2.36] and full eq +1.18 [+0.96, +1.38] at a weight of 1.

Since the rules decide, the round looked for patterns in which the sources say a listener hears the change and the evidence for it does not also mark the engine's extra chords. Reading 25 missed chords in the scores found one, a bass arriving on a strong beat under suspensions (below). Passing and neighbour chords on weak beats, chromatic chords on weak beats, and harmonies implied over a pedal or by a single line are, by Burstein and Straus (2016, p. 331) and Kostka, Payne and Almén (2023, pp. 105, 118–119, 210–213), a choice of level of detail or ambiguous, and their marks fire on the engine's extra chords or where no one changes chord as often as on missed ones, so they were left to the readings offered at the other level of detail.

## Round 21: key and function rules on brief chords

Round 21 asked whether the key and function rules reward absorbing a brief chord: charging a segmentation for having more segments, or rewarding a long tonic or dominant for what it was opened by rather than for what is heard. `harmo probe-splice` (branch `r21-absorbed-probe`) puts the analyst's chord into the top reading's path, in the top reading's key and in its best function there, and splits the score difference by rule. Figures are on `tune` with round 21's rules (commit d475481) unless stated; a share is positive where the rule favours the top reading.

**The key layer's share is mostly the cost of the brief chord's own chromaticism.** Of the key layer's +0.46 on the 7,327 missed chords where the top reading scores higher, `function.diatonic_preference` gives +0.32, and 0.31 of that falls on the spliced chord itself. The charged chords are:
- **applied chords in the right key** (1,262 chords, 9,192 frames), such as vii°7/V, vii°6/V and V7/V, which the analyst also reads as applied;
- **chords foreign to a wrong key** (693 chords, 5,808 frames), whose charge comes from the key error rather than from the chord;
- **mixture and other altered chords in the right key** (466 chords, 4,020 frames), such as augmented sixths, the Neapolitan and vii°7 borrowed into major.

These are the altered chords that the rule charges by design: an altered chord holds a tone foreign to the key as a chord tone, where the held chord hears the same tone as a chromatic non-chord tone (Kostka, Payne and Almén 2023, p. 255). The charge is for naming the altered chord, once, and not for the number of segments. The one charge that does depend on segmentation, an altered chord charged again where it resumes after the brief chord, covers 390 chords (3,009 frames), and removing it would turn 46 chords (325 frames). That is too little to act on, and hearing an altered chord again after another chord is a second chromatic event.

**The resolution and cadence rules do not reward holding the tonic.** `function.dominant_resolution` favours the spliced path on balance (−0.006; 452 chords favour the top reading and 556 the spliced path), and `key.cadential_confirmation` is near zero (+0.004). Their credits on a held tonic, seen in the traces of Bach chorales such as 078 m. 4, are earned by the V–I that opened the tonic, which the spliced path keeps, so they do not count against the brief chord. In the four chorales read for pattern D (023 m. 3, 035 m. 7, 049 m. 3, 078 m. 4), the difference comes from the chord layer, chiefly `chord.strong_beat` and `chord.harmonic_variance`, except in 078 m. 4, where `chord.bass_change` and `key.raised_fourth` give 0.5 each.

**Two rules did depend on how the music is segmented,** and each was tried as a fix. Before benching, the frames at stake were written down from the probe.
- **`key.raised_fourth` repaid its charge only if the fourth degree sounded inside the tonic's own segment.** A tonic cut short by a chord that brings the fourth degree, such as I–IV in 078 m. 4, kept the charge, while a tonic held through the same notes had it repaid. It favoured the top reading at 131 missed chords (1,154 frames), and removing it would turn 28 (188 frames). Repaying the charge whenever the fourth degree sounds within the two quarter notes after the tonic, inside the segment or not, changed nothing: full +0.00 [−0.02, +0.02], with keys offered by layer on `agreement-tune` −0.14 [−0.38, +0.00]. It was not kept, since it fails the accuracy check.
- **`function.applied_resolution` charged a chord applied to V that moves to a cadential six-four as unresolved.** Kostka, Payne and Almén say this is not an irregular resolution, since the I64 delays the V and stands for it (2023, pp. 261, 276). Among missed chords it charged 124 brief applied chords before a tonic six-four (808 frames), turning 27 of them (180 frames), and it acts wherever the progression occurs. The rule now credits a chord applied to V that moves to the tonic six-four of its key as resolved. It was kept.

**What the kept change measured.** On `tune` against round 21's base: full +0.12 [+0.08, +0.17], full eq +0.10 [+0.06, +0.14], chord +0.08 [+0.04, +0.12], key +0.05 [+0.00, +0.10]. On `agreement-tune`, full +0.30 [+0.11, +0.50]. No corpus of `tune` loses full. Coverage at an equal number offered on `agreement-tune`, with the base's key margin lowered to 2.485 to match: keys by layer −0.08 [−0.29, +0.00], chords by layer −0.01 [−0.12, +0.11] and full on the joint list +0.02 [−0.07, +0.10], at the default margins, where the change offers slightly fewer. Stability: settled key changes per bar move away from the analysts' rate by +0.0003 [−0.0001, +0.0006], and the share open falls by 0.20 points. The disagreement classes of `agreement-tune` are unchanged within 0.2 points.
- **Where the gain comes from.** Wrong frames fall from 546,045 to 544,451. The largest reductions are where the analyst writes V7/V and the top reading had ii7 or iiø7 (the function kind falls by 246 frames), where the analyst writes I at the six-four and the top reading had V (root a fifth away, −251), and where the top reading had moved to the dominant key over the progression (subdominant key errors, sustained, −306).
- **Missed chords** fall from 8,215 chords (68,381 frames) to 8,150 (67,714). Applied chords before a tonic six-four fall from 124 missed chords (808 frames) to 90 (576), and the rule now favours the top reading at 23 of them, against 108. Chord changes per bar are unchanged (1.65 against the analysts' 1.80).
- **Side effects.** The top reading now reads a chord as applied to V where the analyst does not on 512 more frames, and extra sevenths rise by 192 frames.

**Conclusion.** The key layer does not systematically charge a segmentation for its number of segments. Its share of the deficit at missed chords is the cost of naming an altered chord, a judgment the sources support. The faults it did hold were small: one rule repaid a charge only inside the tonic's segment, and another treated a chord applied to V moving to the cadential six-four as unresolved. Fixing the second gained accuracy, mostly outside the missed chords.

## Round 21: a bass arriving under suspensions

Reading missed chords in the scores found one pattern with textbook backing: the bass arrives on a downbeat or half bar on a note outside the chord held so far, while the upper voices hold or strike notes of the old chord that then move by step into the new one, as in Mozart's K. 333/ii, m. 75 (E♭ under A♭, D and F, which resolve to I a beat later) or K. 330/i, m. 95. Kostka, Payne and Almén (2023, pp. 195, 211) and Burstein and Straus (2016, p. 285) hear the change of harmony at the bass's arrival and the upper notes as suspensions or appoggiaturas of the new chord. The engine held the old chord there.

**What was at stake.** A scratch count on `tune`, before benching, took the missed chords (as `diagnose` defines them) whose onset is on a downbeat or half bar where the bass is struck on a new pitch class belonging to the analyst's chord and at least one upper note outside it moves by step to a member of it within two quarter notes. There were 603 such chords (5,800 frames, 0.43% of `tune`), mostly in the kinds "root: fifth", "root: third" and "timing". By how the bass moved, they were 257 by step, 100 by a third and 237 by a fourth or fifth (2,351 frames), against 40, 15 and 13 extra chords of the top reading with the same marks. `probe-splice` put 75 of the 237 leaps on the search side, 49 of them because the analyst's chord was never proposed at the onset: the notes on the beat do not spell it. On the 160 on the scoring side, `chord.ornamental_dissonance` gave the largest share of the deficit (+1.0 of a mean −1.65).

**What changed.** Two rules, both looking no further ahead than ornamental figures already may (two quarter notes):
- **`chord.propose_resolution` (new).** On a beat, it also proposes the chords that the bass makes with the notes above it once each note that moves by step within two quarter notes has moved: the chord into which a suspension or appoggiatura resolves (Kostka, Payne and Almén 2023, pp. 195, 205, 211). To allow this, chord proposers now see the slices around the one where a segment opens.
- **`chord.ornamental_dissonance`.** An upper note outside the chord that has sounded since a strong beat where the bass arrived as a member of the chord, and that moves by step to a member of the chord within two quarter notes, now costs as a note resolved in the next slice does. Before, such a note cost the full accented charge unless its resolution came in the very next slice. The old chord still pays the existing surcharge for a struck bass outside it.

**Variants.** Measured on `tune` against round 21's base:
- The proposal alone gave full +0.28 [+0.20, +0.37]; the cost change alone +0.04 [−0.02, +0.10]; both together +0.37 [+0.27, +0.48].
- Proposing only where the bass leaps by a fourth or fifth gave +0.16; by any interval +0.28; on beats as well as strong beats +0.34 to +0.35. Requiring a new bass at all made no difference, and proposing below the beat added nothing, so the rule proposes on every beat.
- For the cost change, limiting it to basses that leap by a fourth or fifth, as the first count suggested, gave less than allowing any new bass (+0.34 against +0.35 with the proposal). Its cost was kept equal to that of a resolved note, so no new constant was added; lower costs scored about the same with wider intervals.

**Result, against round 21's head after the applied-chord change (base2).**
- **Accuracy on `tune`:** full +0.38 [+0.27, +0.48] (59.8), full eq +0.33 [+0.22, +0.43] (72.6), chord +0.41 [+0.31, +0.52], key +0.00 [−0.11, +0.10]. On `agreement-tune`, full +1.15 [+0.80, +1.56].
- **By corpus:** the Mozart sonatas gain most (+1.45), then TAVERN and BPS (+0.61 each). The largest losses, within their intervals, are the Well-Tempered Clavier pieces (−0.42 [−0.98, +0.13]) and the chorales (−0.10 [−0.27, +0.04]).
- **Coverage on `agreement-tune`:** chords by layer +0.52 [+0.08, +0.99] at 2.966 offered (2.952 before), full on the joint list +0.36 [+0.04, +0.72] at 2.874 (2.871). Keys by layer −0.39 [−1.54, +0.69], with the change offering fewer keys (2.030 against 2.050); with the base's key margin lowered to 2.47 to offer as many (2.034), −0.32 [−1.45, +0.74].
- **Stability:** settled key changes per bar move away from the analysts' rate by +0.0001 [−0.0004, +0.0007], and the share open falls by 0.12 points.

**Where the gain comes from** (`diagnose` before the merge, against round 21's base). Wrong frames on `tune` fall from 546,045 to 541,013, and 80% of that is in the targeted kinds: timing −1,958, root a fifth away −1,142, a third −713, a step −232. Missed chords fall from 8,215 (68,381 frames) to 7,844 (65,672), of which the pattern above accounts for 270 chords (2,127 frames). The analyst's chord is now never held on 14.9% of missed-chord frames, against 17.7%. The top reading's extra chords fall too, from 7,129 (72,815 frames) to 6,936 (71,125), though those with the pattern's marks rise from 68 to 112. Chord changes per bar stay at 1.64 against the analysts' 1.80. On `agreement-tune`, both readings are offered as often as before in each class of disagreement, within 0.5 points, except tonicization against modulation, which falls from 81.9% to 80.4% of its 2,728 frames.

**Verdict.** It passes every check of "Keeping a change" and was kept: full and full eq gain with intervals above zero, no corpus loses a point, coverage does not fall at an equal number offered, most of the gain comes from the missed chords and timing errors it targets, and the stability figures do not move away.

## Round 21: both kept changes under the second-analyst check

After the two changes above were kept, "Keeping a change" gained the second-analyst check ([measures.md](../measures.md#keeping-a-change)). Each change was measured again by benching round 21's code with that change reverted against the same code with it in place. The departures below are those of `tune` with the change reverted, which is the engine before it, and the gains are under full eq on `tune`, from the `third analyst` line of `bench --compare`.
- **The applied chord resolving to the cadential six-four falls under the check, and passes.** It aims at the kind "function: applied or not", where the analyst writes V7/V and the engine had ii7. The engine departs that way at 1.15% against the analysts' 1.08%, a ratio of 1.1 whose interval, 0.5 to 3.3, reaches 1. Agreement with the second analyst rises by 0.14 [+0.04, +0.24] points, as with the main analyst (+0.14 [+0.04, +0.23]), and the main less the second is +0.00 [−0.02, +0.02], so the gain is not a fit to the main analyst. Its other gains, in "root: a fifth away", lie in a kind whose ratio is 3.8 (2.9 to 5.1). It is kept.
- **The bass arriving under suspensions does not fall under the check.** It aims at roots a fifth, a third and a step away, with ratios of 4.1 (3.1 to 5.5), 3.5 (2.9 to 4.7) and 7.1 (5.0 to 11.1): the engine departs in each of these ways more often than the analysts do. It would pass anyway. Agreement with the second analyst rises by 0.82 [+0.57, +1.09] points against 0.85 [+0.62, +1.09] with the main analyst, and the main less the second is +0.02 [−0.05, +0.10]. It is kept.

## Round 22: rivals of detail in the final ranking

Round 22 asked whether a rival of detail could become the preferred reading without changing the listener's beam. Ranking the rivals in the beam failed again in round 22, as in round 14: with `--detail 0`, full on `tune` fell by 0.17 [−0.27, −0.06], and with `--key-parent-detail 0` alone the key was marked open more often than key now gained. The remaining form ranks them only at the end of the piece. With `--detail-ranked 1` (branch `r22-rivals-ranked`, off by default), the hypotheses held beside the beam after the last slice compete with the beam's in the final ranking. The top reading is traced back from the end, which may use hindsight, while the beam, the reading at the moment, key status and the offered readings stay as they were. A lineage that keeps its level of detail to the end and scores best there becomes the top reading.

It targeted the missed chords (65,055 frames on `tune`, 4.8%), the disagreement classes "root a third apart" and "other" where the brief chord is the difference, and the key classes for the segments opened after a parent in another key.

**Side lineages are alive at the end of every piece, but rarely ahead.** On `tune`, hypotheses are held beside the beam at the end of all 974 pieces with a final ranking. The best of them trails the beam's best by a median of 0.07, lies within 0.5 in 883 pieces and ties it in 179. It scores above the beam's best in 76 pieces, which hold 8.4% of the slices, so the bound is not negligible. But where it wins, it changes only the stretch since its lineage left the beam.

**The top reading gets no better.** Against round 22's base, on `tune`:
- **Accuracy:** full −0.02 [−0.05, +0.01], full eq −0.01 [−0.04, +0.01], key −0.01 [−0.05, +0.02], chord −0.01 [−0.02, +0.00]. On `agreement-tune`, full −0.05 [−0.23, +0.11].
- **Corpora:** `tune-textbooks` loses most, full −0.41 [−0.92, −0.09], less than a point.
- **Coverage, key now and stability** are unchanged by construction: both readings offered moved by +0.00 at the same number offered, and settled key changes and the open share by +0.0000 and +0.00.
- **Mechanism:** missed-chord frames fall from 65,055 to 64,983, but wrong frames rise from 539,407 to 539,635.
- **Second analyst:** under full eq on `tune`, main −0.01 [−0.08, +0.06], second +0.00 [−0.07, +0.07], main less second −0.02 [−0.05, +0.01].
- **Revision window:** the median grows from 7.0 to 22.8 quarter notes, because the side lineages left the beam's history long before the end.

**Verdict.** It fails the accuracy check, so the setting stays off. Where a lineage held beside the beam outscores the beam at the end, it is slightly more often wrong than right, as round 14 found for the fine segmentations that the beam made reachable. Holding the rivals beside the beam and offering them remains the better use of them.

## Round 32: a whole triad struck over a new bass

**Where it falls short.** Judged two bars on, the best reading offered is unexplained on 7.7% of `tune`, 5.0 points of it in the chord. On about a third of those frames (23,649 of 70,048 where the first reading's chord is unexplained) the engine holds its chord across a change of chord that the expert writes. Read in the scores, many of these are a bass struck on a new note on a strong beat with a complete triad above it, which the engine hears as a passing or neighbouring bass under the chord before: Bach's chorale 220, m. 10, beat 3, where D3, A3 and F4 are struck together under F major held from the bar before, or chorale 206, m. 5, beat 2. `probe-splice` finds the rules, not the search, holding such chords back: the change costs `chord.strong_beat` and `chord.harmonic_variance` about 0.4, while the notes give the new chord almost nothing, since a short bass note resolved by step costs little as an ornament.

**The rule.** `chord.struck_triad` (weight 1): where the bass is struck on a new pitch class on a downbeat or half bar and the notes sounding are exactly a major or minor triad in root position or first inversion, a chord that leaves out one of them costs the slice's duration, up to a quarter note. Ornamental tones are preferably metrically weak (Temperley 2001, pp. 153–154), and the real bass depends on metric placement (Kostka, Payne and Almén 2023, p. 134). A triad sounding as a six-four is left out: the six-four is unstable and not a substitute for root position or first inversion (p. 133), and the cadential six-four stands for the dominant (p. 135). The rule reads only the slice and the one before it.

**Forms tried,** against c577f40 on `tune` and `agreement-tune` (changes in points, 95% intervals; figure numbers as in [Keeping a change](../measures.md#keeping-a-change)):

| form | weight | best offered unexplained, `tune` | both experts' views offered |
|---|---|---|---|
| every beat; a chord that leaves out the bass; a fixed cost | 0.5, 1 | −0.1 [−0.1, 0.0] | chord −0.2 [−0.4, −0.1] and −0.4 [−0.7, −0.2] |
| every beat; a chord that leaves out any note of the triad | 0.25, 0.5, 1 | −0.2 [−0.2, −0.1] at each | key −0.3 [−0.7, −0.1] to −0.7 [−1.7, −0.1]; chord down to −0.8 [−1.3, −0.5] |
| as above, only where every note is struck together | 0.5, 1 | −0.2 [−0.2, −0.2] | chord −0.5 [−0.9, −0.3] and −0.8 [−1.3, −0.5] |
| as above, costed by duration up to a quarter | 0.5 | −0.2 [−0.2, −0.1] | key −0.4 [−0.8, −0.1] |
| and the six-four left out | 0.25 to 1 | −0.1 to −0.2 | chord on `agreement-tune` −0.2 [−0.4, −0.1] at each weight |
| and `chord.full_attack` at weight 1 | 0.5, 1 | −0.2 [−0.2, −0.2] | key −0.5 [−1.0, −0.1] and −0.9 [−1.8, −0.2] |
| and only on the half bar and downbeat | 0.25 | −0.04 [−0.06, −0.02] | chord on `agreement-tune` −0.06 [−0.14, 0.00] |
| | 0.5 | −0.07 [−0.10, −0.05] | chord on `agreement-tune` −0.08 [−0.17, −0.02] |
| | **1 (kept)** | −0.09 [−0.11, −0.06] | see below |

On every beat the rule hears the change that the main expert writes, but where two experts part, one of them often holds the chord over the bass, and the rule pushed that reading out of the offers. Kept to the half bar and downbeat, where `chord.ornamental_dissonance` already treats an arriving bass as harmonic (round 14), it leaves those offers nearly alone. At weight 0.5 four places of one eighth note each on `agreement-tune` (chorales 22 and 42, where V7 dropped from the chords offered beside V, and K. 282/i and K. 545/iii) took both experts' chords out of the offers, with nothing gained elsewhere, so that figure fell; at weight 1 they balance.

**The kept form under the checks** (`bench --compare` against c577f40, intervals at more decimals than `bench` prints):
1. Best offered unexplained: `tune` 7.665 → 7.580, −0.085 [−0.114, −0.058]; `agreement-tune` −0.109 [−0.192, −0.039]. Right +0.094 [+0.056, +0.137] on `tune`.
2. Alternatives unexplained: `tune` −0.141 [−0.236, −0.041] points of the share, with 0.0038 fewer readings offered per moment [−0.0049, −0.0027]; `agreement-tune` −0.124 [−0.403, +0.276].
3. Both views offered: `tune` key +0.04 [−0.14, +0.27], chord −0.16 [−0.34, 0.00], both −0.08 [−0.26, +0.09]; `agreement-tune` key +0.04 [−0.14, +0.29], chord −0.14 [−0.38, +0.08]. The `tune` chord interval reaches zero but does not pass it.
4. Chord alone: best offered unexplained −0.086 [−0.111, −0.062] on `tune`, −0.109 [−0.186, −0.044] on `agreement-tune`; unexplained chord alternatives per moment −0.0022 [−0.0027, −0.0017] and −0.0016 [−0.0025, −0.0007]. Key alone: best offered unchanged; unexplained key alternatives per moment −0.00004 [−0.0004, +0.0003] on `tune` and +0.00009 [0.00000, +0.00032] on `agreement-tune`, whose interval also reaches zero.
- Order: −0.061 [−0.101, −0.025] on `tune`, −0.063 [−0.123, −0.014] on `agreement-tune`.
- Collections: `bench` finds none more than a point worse; the largest change is both chords offered in the early choral pieces, −1.1 points of their 708 frames where the experts' chords differ.
- Key changes: settled key changes per bar 0.090 → 0.091 on `tune`, toward the experts' 0.105.
- Cause: the frames whose best reading offered is unexplained fall from 12,751 to 11,607 within expert labels whose span holds such a slice, and stay at 90,133 to 90,135 elsewhere. Missed chords fall from 7,909 (65,734 frames) to 7,875 (65,390), mostly on downbeats and half bars.

**Verdict.** Kept. Two figures that must not fall have intervals that end at zero, so the gain on the deciding figures rests on a small margin there.
