# Figures inside a harmony

This record tests the first proposal of [cognitive-review.md](cognitive-review.md): splitting the chord layer's unit into a **harmony** (a root and triad in a key, over a span) and a **figure** that may change inside it (which chord member is in the bass, and whether the seventh sounds). It asks, before any engine change, whether reading the figure beat by beat inside the final reading's harmonies would turn more frames right than wrong, and whether a second figure held beside the present one would offer both experts' chords where they differ in figure. Figures are on `tune` and `agreement-tune` at round 30's base (commit 52671f7; tune full 59.9, full eq 73.7), from branch `r30-figures`.

## What was measured

`harmo probe-figures` ([commands.md](../commands.md)) takes the final reading and cuts it into **harmonies**: runs of frames with one key, one applied key, one root and one triad (a seventh chord counts as its triad), so that two segments of one chord that differ only in bass make one harmony. It keeps each harmony's key, root and triad and re-reads only the figure, beat by beat:

- **The bass** of a beat is the lowest chord tone sounding at the beat's onset, struck there or held into it. If no chord tone sounds there, it is the lowest chord tone of the first moment in the beat that has one; if the beat has none, the figure before it stays.
- **The seventh** is read in one of two ways (below).
- **Only music heard by the beat and at most two quarter notes after it** is used, so each beat's figure is one a listener could hold. The harmony itself is the final reading's, which was chosen with the whole piece heard; the probe tests the figure, not the harmony.

Three forms were specified before any was run, and all three are reported:

| form | beat | seventh |
|---|---|---|
| A | the beat of the time signature (a dotted quarter in 6/8, a half in 2/2) | only a harmony that the final reading reads as a seventh chord somewhere has one, from the beat in which the seventh first sounds |
| B | the quarter note | as A |
| C | the beat of the time signature | any harmony has a seventh in each beat in which one sounds, and none in the others |

Each frame is scored against the main expert before and after, in full and in full eq. The frames are split by how the final reading's figure stands against the expert's:
- **right now**: the final reading has the expert's label;
- **expert changes figure inside the engine's label**: the same harmony and another figure, and within the final reading's label the expert writes more than one figure of that harmony (the review's 3.3%);
- **one figure each**: the same harmony and another figure, and neither changes figure inside the other's label (the review's 3.5%);
- **engine changes figure inside the expert's label**, and **both change**;
- **another harmony**: the key, applied key, root or triad differ, so re-reading the figure cannot turn the frame right.

The review counted any frame with the same key and root, whatever the triad; this probe requires the same triad, and finds 137.5k frames (10.2% of `tune`) with the same harmony and another figure, against the review's 10.9%. The expert changes figure inside the engine's label on 53.1k (4.0%), the two give one figure each on 64.9k (4.8%), the engine changes inside the expert's on 17.1k (1.3%), and both change on 2.4k.

## Re-reading the figure beat by beat loses

Net frames on `tune` (1,342,046 frames), with the net in points of the set:

| form | full gained | full lost | full net | full eq gained | full eq lost | full eq net |
|---|---:|---:|---:|---:|---:|---:|
| A: metric beat, seventh from its entry | 47,026 | 105,872 | −58,846 (−4.38) | 21,484 | 93,389 | −71,905 (−5.36) |
| B: quarter note | 46,944 | 118,122 | −71,178 (−5.30) | 22,299 | 108,617 | −86,318 (−6.43) |
| C: metric beat, seventh in each beat | 53,566 | 163,001 | −109,435 (−8.15) | 25,350 | 113,832 | −88,482 (−6.59) |

On `agreement-tune` (173,883 frames) form A loses 6.14 points of full and 6.77 of full eq.

**The gains are where the review expected them, but the losses are larger.** Form A by class, on `tune`:

| class | frames | full net | full eq net |
|---|---:|---:|---:|
| right now | 804,413 | −105,872 | −68,034 |
| expert changes figure inside the engine's label | 53,115 | +27,777 | +2,161 |
| one figure each | 64,862 | +15,037 | +3,951 |
| engine changes figure inside the expert's label | 17,074 | +3,304 | +1,001 |
| both change | 2,438 | +860 | −228 |
| another harmony | 400,144 | +48 | −10,756 |

The probe turns right more than half of the frames where the expert changes figure inside the engine's label, but it breaks 13.2% of the frames now right. Under full eq the gains nearly vanish (+2.2k on the 53.1k), since full eq already credits most of these frames as a matter of bass or seventh practice, while the losses stay.

**By corpus, every collection loses.** Form A, full net and full eq net in points of each collection: early choral music and the chorales −0.28 and −1.20, textbooks −0.36 and −1.15, the Beethoven quartets (`abc_dcml`) −1.95 and −4.31, the When in Rome pieces outside the other modules (`wir`) −2.66 and −3.50, Haydn −3.95 and −5.50, lieder −5.62 and −6.49, the Mozart sonatas −7.91 and −8.20, the Beethoven sonatas −8.48 and −8.39, the Well-Tempered Clavier −9.22 and −8.90, TAVERN −9.31 and −9.32. The more the bass moves through chord tones, the more is lost; chordal four-part music loses least. On `agreement-tune` only its `wir` pieces gain full (+1.24), and they still lose full eq (−0.68).

## The bass causes the loss; the seventh's entry gains a little

Form A, split by what re-reading changed, on `tune`:

| change | frames | full net | full eq net |
|---|---:|---:|---:|
| the bass moved | 242,168 | −59,738 | −71,596 |
| the seventh dropped before it enters | 14,462 | +1,270 | +930 |
| the seventh dropped, and the bass moved | 4,648 | +402 | −151 |
| the seventh kept where the final reading has a triad in the same harmony | 5,124 | −780 | −990 |

**Dropping the seventh until it sounds** turns 5.1k frames right and 3.8k wrong (+1.3k full, +0.9k full eq; on `agreement-tune` +580 and +336): a small gain, since experts write V7 from the dominant's onset nearly as often as from where the seventh enters. **Adding a seventh wherever one sounds** (form C) loses 40.9k frames of full net on its own: most sevenths that sound over a triad are passing tones that experts leave out of the label.

**Where the bass moved,** the frames split by whether the final reading's bass still sounds at the moment:

| the final reading's bass at the moment | frames | full net | full eq net |
|---|---:|---:|---:|
| silent | 143,246 | −41,616 | −49,815 |
| sounds, and is the lowest note | 44,474 | −20,061 | −13,013 |
| sounds above a lower chord tone | 60,146 | +2,217 | −9,369 |

The largest loss is where the bass has moved on to another chord tone and the first one has stopped sounding: a walking or broken-chord bass, an Alberti figure, a bass that rests. The expert keeps one figure across it. The second loss is where the final reading's bass is the lowest note at the moment but another chord tone was lowest at the beat's onset, such as a bass that arrives after the beat. Only where a lower chord tone sounds under the final reading's bass do gains and losses balance in full, and there full eq loses.

## How this differs from round 17, and the same failure

[bass.md](bass.md) records two rules of round 17. **The struck bass over a later, lower chord tone** gained 11.5k uncredited frames and lost 40.8k right ones. **The bass as heard so far** gave each slice the lowest chord tone of its segment heard up to two quarter notes later: since the lowest note only falls as a segment goes on, it changes the label only before a lower note arrives, and it moved few frames (3.6k right against 2.5k wrong). Rerun at this round's base with `harmo probe-bass --progressive`, it turns 3,740 frames right and 2,388 wrong on `tune`, where the experts agree and the key, root and quality are right; on `agreement-tune`, 280 and 118. That probe measures a cumulative bass inside one segment; it does not measure a bass that can rise again, nor the seventh, nor merged segments of one harmony, so it could not be reused for this question.

This probe reads the bass of each beat afresh, so the bass can move up as well as down, and it reads one figure per beat rather than one per slice. That is what a figure track would do. The failure is the one round 17 found, larger: **experts keep one figure across a bass that moves through chord tones, and change it only where the change is structural**, and the notes alone, beat by beat, do not tell the two apart.

## A second figure would offer both experts' chords much more often

On `agreement-tune`, where the two experts differ in inversion only (5,857 frames) or in seventh against triad only (4,894 frames), the probe asks whether both experts' chords (root, quality and inversion) are held. The engine's chords offered by layer at the time are the bench's own measure; "or re-read" adds the probe's figure at the frame as one more chord where it is not already offered.

| experts differ in | form | final reading or re-read figure | offered by layer (chords per frame) | offered or re-read (chords per frame) |
|---|---|---:|---:|---:|
| inversion | A | 23.3% | 24.7% (3.12) | **40.6%** (3.42) |
| inversion | B | 24.7% | 24.7% (3.12) | 41.2% (3.42) |
| inversion | C | 20.8% | 24.7% (3.12) | 39.5% (3.46) |
| seventh against triad | A | 4.9% | 57.6% (3.07) | 58.9% (3.27) |
| seventh against triad | C | 20.8% | 57.6% (3.07) | **64.8%** (3.38) |

The final reading and the re-read figure alone, as the two best figures of a beat, hold both experts' chords no more often than the beam does now (23.3% against 24.7% for inversion). But added to the beam, the re-read figure raises inversion from 24.7% to 40.6% at 0.30 more chords per frame. Offering more from the beam does far less: with `--chord-offer-margin 4 --offer-count 5` the beam offers 0.58 more chords per frame and inversion rises only to 28.1% (seventh against triad to 61.4%). The re-read figure supplies exactly the reading the beam lacks, because the beam's rival basses are mostly pruned or never formed ([cognitive-review.md](cognitive-review.md)). For the seventh, reading it in each beat (form C) adds 7.2 points where the beam already does well.

One caution: the offers by layer are the beam's at the time, while the re-read figure sits in the final reading's harmony, which was chosen with the whole piece heard. Where the harmony at the time differs from the final one the gain may be smaller.

## What hearing every change of figure would buy at most

Round 14's oracles were rerun at this round's base on `tune`, each with `probe.oracle_boundary` at weight 1, the weight of round 14 ([missed-chords.md](missed-chords.md)). `--oracle boundary` rewards opening a new chord segment within a sixteenth of each change of the main expert's root; `--oracle boundary-chord` at each change of root, quality or inversion. Against the base:

| oracle | full | full eq | chord | offered |
|---|---|---|---|---|
| boundary | +2.36 (+2.11 to +2.60) | +1.44 (+1.21 to +1.66) | +2.84 (+2.59 to +3.05) | +0.49 (+0.28 to +0.68) |
| boundary-chord | +4.45 (+4.08 to +4.77) | +1.58 (+1.31 to +1.81) | +5.24 (+4.91 to +5.54) | +1.20 (+0.98 to +1.41) |
| boundary-chord against boundary | +2.08 (+1.86 to +2.29) | +0.13 (−0.00 to +0.28) | +2.40 (+2.21 to +2.60) | +0.71 (+0.58 to +0.86) |

**Hearing every change of figure where the expert makes it, beyond every change of root, would buy about two points of full and almost nothing of full eq.** The frames it gains are ones full eq already credits as bass or seventh practice. `probe-oracle` agrees: boundary-chord gains 52.9k frames of full away from missed chords against 20.8k for boundary, and the two gain alike under missed chords (26.5k and 24.4k). Both oracles read the expert's labels, so this is an upper bound for any figure rule's effect on the final reading.

## Rebuilding the figures

```
harmo probe-figures                                  # form A, on tune and agreement-tune
harmo probe-figures --beat quarter                   # form B
harmo probe-figures --seventh beat                   # form C
harmo probe-figures --set agreement-tune --chord-offer-margin 4 --offer-count 5
harmo probe-bass --progressive --set tune            # and --set agreement-tune
echo '{"probe.oracle_boundary": 1.0}' > oracle.json
harmo bench --set tune --oracle boundary --weights oracle.json --compare runs/round30/base.json
cp runs/latest.json oracle-boundary.json
harmo bench --set tune --oracle boundary-chord --weights oracle.json --compare oracle-boundary.json
harmo probe-oracle --set tune --oracle boundary --weights oracle.json   # and boundary-chord
```

## Conclusion

- **For the final reading, a figure track does not pay** in the form tested. Reading the figure from the notes beat by beat loses 4.4 to 8.2 points of full and 5.4 to 6.6 of full eq, in every collection, and the bound for hearing every figure change perfectly is +2.1 full and +0.1 full eq. The problem is not the unit but the choice: experts keep one figure across most moves of the bass, and nothing in the notes beat by beat separates the moves they write from those they do not.
- **For offers, it plausibly pays.** A second figure, read from the beat, held inside the harmony beside the figure of the whole span, would raise both experts' inversions offered on `agreement-tune` from 24.7% to about 40% at 0.3 more chords per frame, where widening the beam's offers gains about 3 points for twice the cost. This is the review's claim ("a gain of ten points or more in chords both offered"), now measured outside the engine.
- **The first form was then built for offers only** (below): it raises chords both offered by about 5 points at an equal mean number offered, with the final reading unchanged.

## Offering the figure heard at the beat

### The gain survives at the time

The figures above re-read the figure inside the final reading's harmony. A listener has only the harmony of the reading at the time: the hypothesis that leads two quarter notes after the moment. `probe-figures` now also re-reads the figure inside that harmony and adds it to the chords offered by layer. On `agreement-tune`:

| experts differ in | offered by layer | with the figure in the final reading's harmony | with the figure in the harmony at the time |
|---|---:|---:|---:|
| inversion only (form A) | 24.7% (3.12) | 40.6% (3.42) | **40.0%** (3.42) |
| inversion only (form C) | 24.7% (3.12) | 39.5% (3.46) | 39.0% (3.46) |
| seventh against triad (form C) | 57.6% (3.07) | 64.8% (3.38) | 64.1% (3.37) |
| any chord (form C) | 33.2% (3.28) | 39.6% (3.62) | 39.3% (3.61) |

Mean chords offered per frame of each class are in brackets. Almost nothing is lost: the reading at the time already has the expert's harmony where the experts differ only in figure.

### The rule

`--figure-offers` ([commands.md](../commands.md)) adds to the chords offered by layer at a moment the figure heard at its beat, inside the harmony of a hypothesis the offers are drawn from: the lowest chord tone sounding at the beat's onset, or the first struck in the beat, as the bass, and a seventh if one sounds in the beat (form C's reading). The beat runs from the last slice that starts on a beat, or the segment's start if later, to the next one, cut at two quarter notes after its onset and at the end of the music heard when the offers are made. The figure takes no place in the beam and changes no reading. Kostka, Payne and Almén describe one harmony whose bass arpeggiates through its inversions (2023, p. 115), and say the real bass depends on "metric placement, duration, and register" (p. 134); offering the figure of the beat beside the figure of the span is offering both of the practices [bass.md](bass.md) found the experts follow.

Three forms were specified before benching, and all three were run:
1. **Leader:** the figure inside the leading hypothesis's harmony, added beyond the limit of four chords.
2. **Two harmonies:** the figures inside the two best distinct harmonies within the chord margin, beyond the limit.
3. **Leader within the limit:** the leader's figure, taking the last place when four chords are already offered.

### Judged

Against a bench at round 30's head with the forms off (`runs/round30/figures/base-head.json`), `bench --set tune --set agreement-tune`. Intervals are 95% from `bench --compare`.

- **The final reading does not move.** Every accuracy figure, full eq, key eq and the joint list are +0.0 in all three forms.
- **Coverage by layer, `agreement-tune`, chords both offered** (33.2% at 3.018 chords per frame at base):

  | form | chord margin | chords per frame | chords both offered |
  |---|---:|---:|---|
  | 1 | 2.5 (default) | 3.257 | +6.15 (+5.15 to +7.62) |
  | 1 | **2.0** | **3.031** | **+4.86 (+3.82 to +6.30)** |
  | 2 | 2.5 | 3.500 | +7.65 (+6.56 to +9.22) |
  | 2 | 1.5 | 2.902 | +3.94 (+2.71 to +5.48) |
  | 3 | 2.5 | 3.123 | +4.40 (+3.13 to +6.14) |
  | 3 | 2.2 | 3.009 | +3.70 (+2.41 to +5.40) |
  | off | 3.5 | 3.249 | +1.22 (+0.81 to +1.68) |
  | off | 5.0 | 3.330 | +1.33 (+0.88 to +1.83) |

  At an equal mean number offered, form 1 gains 4.9 points; offering more of the beam's own chords at the same cost gains 1.2. The pieces of `tune` with a second expert give the same picture (form 1 at margin 2.0: +4.30, +3.35 to +5.28, at 3.052 against 3.020). Keys by layer are +0.00 in every form. Numerals by layer are built from the chords within the margin, so at a chord margin of 1.5 they fall (−0.99, −1.39 to −0.68, for form 2); at 2.0 they are unchanged.
- **Mechanism: the gain is in the classes aimed at.** On `agreement-tune`, form 1 at margin 2.0 against the default: chords both offered where the experts differ in inversion only 24.7% → 38.2% (5,857 frames), in seventh against triad only 57.6% → 62.5% (4,894), and in any other way 26.6% → 26.6% (10,650). These account for the whole gain of 4.8 points over the 21,401 frames where the experts' chords differ. Widening the beam's margin to 3.5 instead raises inversion only to 26.4%.
- **Offer delay.** Chords offered within a beat of the expert's onset, on `tune`: form 1 +0.55 (+0.48 to +0.62), and not offered within the window −0.45 (−0.51 to −0.40); at margin 2.0 +0.51 and −0.38; form 2 +0.90 and −0.70; form 3 +0.14 and −0.16. Full and key are unchanged.
- **Causality.** The figure reads only music heard when the offers are made. The chords offered with beat figures (form 2, which covers form 1's figure) are added to `tests/prefix_invariance_test.rs`; `HARMO_PREFIX_SET=tune cargo test --release --test prefix_invariance_test` passes.

Form 1 is the simplest and, at an equal mean, the strongest per chord offered; form 2 gains more only by offering more.

### Kept

Form 1 is on by default, with the chord margin narrowed from 2.5 to 2.0 so that the mean number of chords offered stays where it was (3.031 per frame on `agreement-tune`, against 3.018). Against round 30's base (`runs/round30/base.json`), `bench --set tune --set agreement-tune`:
- **Accuracy:** every figure +0.00, full eq and key eq included.
- **Coverage:** chords by layer on `agreement-tune` +4.86 (+3.82 to +6.30); on the pieces of `tune` with a second expert +4.30 (+3.35 to +5.28). Keys and numerals by layer, and key, chord, full and full eq on the joint list, +0.00.
- **Offer delay:** chords offered within a beat +0.51 (+0.45 to +0.58) on `tune` and +0.42 (+0.29 to +0.54) on `agreement-tune`; not offered −0.38 and −0.32.
- **Cost:** offering by layer takes 4.0 CPU seconds over both sets instead of 3.5, under 0.2% of the evaluation.

`analyze --json` marks the figure among the chords offered (`heard_at_beat`) and names as its holder the best hypothesis holding its harmony. Form 0 (`--figure-offers 0 --chord-offer-margin 2.5`) restores the earlier offers.
