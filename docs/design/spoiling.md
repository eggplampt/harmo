# What later listening spoils

Round 24 followed idea 2 of [inspection.md](inspection.md#2-measure-what-later-listening-spoils-and-find-the-rules-that-do-it): measure apart the music that later listening corrects and the music it spoils, and find what in the engine spoils a reading the listener had right. Nothing in the engine was changed. The figures are on `tune`, from branch `r24-flows`. Round 27 measured where the top's path wins and which charges decide it ([below](#round-27-what-makes-the-top-reading-win)).

## Summary

- **Later listening spoils 3.2% of `tune` and corrects 7.5%,** under full; under full eq, 3.2% and 6.6%. `diagnose` and RESULTS.md now report both (see [measures.md](../measures.md#listener-measures)).
- **The spoiled music is spread thinly.** By how the top reading differs: another chord in the right key 0.73%, another key 0.63%, the next key taken early 0.56%, only the inversion 0.52%, the key on both sides (the expert's short area not taken) 0.50%, the previous key kept late 0.24%. Full eq credits the top reading on 20% to 43% of each.
- **A span that grows and renames its own beginning is a small part of it.** In 7% of the spoiled music the leading hypothesis's own segment grew and was renamed; in 92% a rival hypothesis took the lead. Only the inversion has a large share of growth: 35% of its spoiled music, 0.18% of `tune`.
- **It is not the search.** A beam four times as wide (`--beam 320`) or no limit on chord hypotheses (`--chord-hypotheses 0`) leaves the spoiled share at 3.19% and 3.20%. The rules prefer the rival once more music is heard.
- **The final ranking spoils 0.61% of `tune` and is still worth keeping.** In 19% of the spoiled music the top reading does not lead the beam at the last slice, and the closing charges of the last segment put it first. Ranking by the beam's order at the last slice instead would lose 0.29 points of full on `tune`.
- **No clear case outside the bass was found.** The key kinds turn on the known trade-off between a short modulation and applied chords. The chord kinds turn on how the music that follows is segmented, not on one rule.

## How it was measured

`harmo probe-spoils --set tune` lists every slice whose frames are right at the moment and wrong in the top reading, as JSON lines; `tools/inspection/spoils.py` sums them by shape or by `diagnose` kind. For each slice it records:

- **The cause:** whether the top reading extends the hypothesis that led at the moment (`grew`), or extends a rival that leads the beam at the last slice (`overtook`), or a rival that only the closing charges put first (`final ranking`); and whether that rival already read the slice as the top reading does.
- **The first change:** the first slice after the moment whose leading hypothesis reads the slice otherwise, how long after the slice's start, whether that leader extends the previous leader (its segment grew and was renamed) or is a rival, and each rule's share of the gap there between the new leader and the best hypothesis of the same beam that keeps the moment's reading. The gap is split between the segments the two do not share that begin by the slice (`then`) and those that begin after it (`since`), as `probe-evidence` splits a gap.
- **Against the final ranking:** where the top reading does not lead the beam at the last slice, each rule's share of the final gap between them, and the closing charges by rule.

`harmo probe-spoils --final` gives, for each piece, the frames right in the top reading and in the hypothesis that leads the beam at the last slice.

## What it found

### Most of the spoiling is a rival taking the lead within a bar

| | share of the spoiled music |
|---|---:|
| a rival took the lead | 92.0% |
| the leading hypothesis's segment grew and was renamed | 6.8% |
| the leader kept the reading to the end; only the final ranking changed it | 1.2% |

The first change comes within 4 quarter notes of the slice's start for 59% of the spoiled music, which is within 2 quarter notes after the moment the bench scores, and within 8 for 89%. The chord kinds change sooner (65% to 75% within 4) than the key kinds (about 50%). The rival usually held the top reading already at the moment (75% to 95% by shape).

### The chord kinds turn on the music that follows

Where a rival takes the lead and the key is right, the rival reads the moment's own segment worse than the moment's reading does and wins on what follows. For another chord, the rules over the segments that begin by the slice favour the moment's reading by 1.25 on average (`chord.compatibility` −0.73, `key.context_profile` −0.44, against `chord.ornamental_dissonance` +0.62 for the rival), and those over the segments after it favour the rival by 2.01 (`chord.compatibility` +1.01, `key.context_profile` +0.45, `key.segment_profile` +0.33). Only the inversion is the same, with larger figures. The two hypotheses segment the following music differently, and the rival's segmentation fits it better; the beam does not hold the moment's reading of the slice with the rival's reading of what follows. Since a wider beam does not change the spoiled share, the rules themselves tie the two together, through the segment boundaries and the profiles that look back over the segment. No single rule carries it.

### The key kinds are the trade-off between a short modulation and applied chords

Where the key is spoiled, the rival that takes the lead is favoured by `key.modulation`, `key.signature` and `function.applied_resolution` and opposed by `function.diatonic_preference`, `function.dominant_resolution` and `key.segment_profile`, in every key shape. For the key on both sides: +0.54, +0.36, +0.32 against −0.70, −0.38, −0.40 over the segments that begin by the slice. This is the balance of R08 and R09 in the inspection. The collections write such areas both ways ([inspection.md](inspection.md#what-not-to-pursue)), so one weight cannot serve both, and full eq credits 20% to 31% of these frames.

### The closing charges put a rival first, and gain more than they spoil

In 174 of the 975 pieces of `tune`, the top reading is not the hypothesis that leads the beam at the last slice. The closing charges of the last segment decide it: `key.phrase_close` +0.48, `function.picardy_third` +0.48, `chord.bass_change` +0.33 and `chord.completeness` +0.12 on average over the spoiled frames, while the other rules favour the leader. Over those 174 pieces, the top reading has 3,926 more frames right than the last slice's leader would (0.29 points of `tune`); 121 pieces are better with the top reading and 20 worse. The final ranking spoils 0.61% of `tune` and corrects more. R08 (Monteverdi, m. 42) is of this kind.

### The bass: growth renames the beginning, and an upper-voice texture opens a new bass

Of the 0.52% of `tune` spoiled in the inversion alone:

- **0.18% is growth:** the leader's segment grows over a lower chord tone and the span's bass changes back to its start. Full eq credits 60% of it, leaving 0.07%. At the change the rival keeping the old bass is opposed by `chord.bass_rivals` (+0.18 for the leader), which charges the opening-bass rival as "a little less likely". Examples: Op. 31 No. 2/i, m. 217 (T01: i becomes i6 when the arpeggio reaches the low F); K. 570/i, mm. 1, 41, 133, 171 (the opening tonic arpeggio in octaves, F3–C3–A2–C3–F3, becomes I6 when it reaches A2, where the first note struck is the bass, Kostka, Payne and Almén 2023, p. 115).
- **0.34% is a rival taking the lead,** 0.22% of `tune` with full eq not crediting it. A common case: Op. 2 No. 3/i, mm. 13–14 and 17–18, where the bass strikes C2 on the downbeat and the right hand alone figures the tonic above E4; a hypothesis that opens a new segment at the bar's last beat, with E4 as its bass, overtakes the one that keeps the C2. The moment's reading I wins on the segment's own scores (`chord.compatibility` +2.76 against I6), and loses on the segmentation of what follows.

R12 (K. 533/i, m. 59) of the inspection is no longer spoiled.

## Cases to fix

- **The bass, growth (inversion, 0.18% of `tune` spoiled, 0.07% not credited by full eq).** The rules being built on branches `r24-bass-*` ("a lone line after a chord gives it no new bass"; "a bass restruck on each strong beat is not replaced by a lower tone between beats") address it. K. 570/i suggests that the first rule should also cover a lone line that is the chord, with no chord before it: the note struck first is the bass of an arpeggiation (Kostka, Payne and Almén 2023, p. 115).
- **The bass, an upper-voice texture (inversion, about 0.2% of `tune`).** Where the bass voice falls silent after striking a chord tone and the upper voices go on figuring the chord, the chord keeps the bass that was struck (Kostka, Payne and Almén 2023, p. 21: the bass is the lowest voice; p. 115: the bass note struck with the chord is the primary one). The same bass rules can be judged on it.

These are judged on the spoiled inversion figure: `diagnose --json` gives it under `flows.spoiled_shapes["in the key: only the inversion"]` and, by `diagnose` kind, `flows.spoiled_kinds["inversion"]`, in frames, for each set. `probe-spoils` with `spoils.py` splits it into growth and rival.

## Rejected directions

- **Rank the final hypotheses by their order in the beam at the last slice, without the closing charges.** It would undo 0.61% of spoiled music but lose 0.29 points of full on `tune` net (probe, not built).
- **A wider beam or no chord limit.** The spoiled share does not move (3.19%, 3.20%).

## Round 27: what makes the top reading win

Round 27 followed each spoiled stretch from the path that held the right reading at the moment to the point where the top's path wins, and split the gap there by rule and by where and when the charges fall. It did the same for the corrected music, where later listening fixes a wrong reading, so that the two can be compared. Nothing in the engine's scoring was changed. The figures are on `tune`, from branch `r27-spoil-blame`.

### Summary

- **The reading of a stretch is decided at the merge, usually within 4 quarter notes after it.** A new segment opens only after the hypothesis that leads into it best ([search.md](../search.md), step 3). Where the top's path opens a segment whose reading of the following music both paths would share, the path that kept the moment's reading of the stretch loses that choice, and with it any continuation that reads the following music as the top does. In 95% of the spoiled music no such continuation outlasted the merge, and in 99% of those it was never proposed.
- **What decides the merge is a cost on later music that both paths read alike, not hindsight.** At the merge, charges on later music read alike make up +1.18 of the summed gap, near evidence read differently +0.20, the stretch's own music −0.39, and music read differently further on 0.00. By stretch, 67.5% of the spoiled frames are decided by the alike charges, 16.1% by near evidence, 4.0% by the stretch itself and 0.2% by later music read differently.
- **In the key shapes, the alike charges are the cost of changing key into the following music.** `key.modulation` (+0.77 per frame of the class) and `key.unconfirmed_departure` (+0.24) on the transition into a later segment: a path that reads the stretch in another key must change key to read what follows as the top does, and the top's path, which read the stretch in the key that follows, does not.
- **The same charges correct twice as much music as they spoil.** Per frame of each flow, the alike `key.modulation` charge is +0.525 in spoiled and +0.523 in corrected music, and `key.unconfirmed_departure` +0.193 and +0.205. What sets the spoiled music apart is the stretch's own music, which opposes the top much more there: `function.diatonic_preference` −0.170 per spoiled frame against −0.012 per corrected frame, `key.segment_profile` −0.114 against −0.008, `function.dominant_resolution` −0.087 against −0.025.
- **The chord shapes are corrected by near evidence more than they are spoiled by it.** Close charges of the stretch's own segment, heard within 2 quarter notes after it, decide 50.0% of the corrected "another chord" frames (`chord.seventh_sonority` +0.152 per corrected frame against +0.029 per spoiled frame, `chord.seventh_evidence` +0.067 against +0.021, `chord.bass_change` +0.104 against +0.064).

### How it was measured

`harmo probe-spoils --set tune --blame` lists every **stretch**: a run of contiguous slices with the same reading at the moment and the same top reading, where one of them is right (spoiled when the moment's is, corrected when the top's is). `tools/inspection/blame.py` sums it. For each stretch:

- **The moment's path** is the best hypothesis in the search (in the beam, or held beside it) that reads every slice of the stretch as it was read at the moment, followed slice by slice from the moment of the stretch's last slice. It is lost where no stored hypothesis reads the stretch so: by pruning, by renaming (a hypothesis extends one that did, but its segment over the stretch grew and was renamed), or at the end, by the final ranking. **The top's path** is the top reading's ancestor at the same slice. The two **part** after their last common ancestor.
- **The hybrid** is the best hypothesis that reads the stretch as the moment's path does and the music after the near window (below) as the top reading does. The probe records the last slice where one was held, and whether the hypothesis that would have extended it there was pruned or never proposed.
- **The merge** is the slice where the top's path opened its segment over the slice where the hybrid was lost. The probe rebuilds the hypothesis that would have opened the same segment after the best hybrid of the slice before, and compares the top's path with it. In 97.6% of the spoiled and 99.2% of the corrected merges the top's path is ahead, as the search's choice of the best lead-in requires; in the rest the top's segment opened after another kind of parent (a rival, or a parent in a second key).
- **The split.** Each gap is split by rule and hook over the segments the two paths do not share. Each charge is placed in time: a slice charge at its slice, a close at its segment's last slice, a transition or departure at its segment's first slice. It falls in the stretch (by the stretch's end), near (within 2 quarter notes after the end, the lag that offered readings and look-ahead rules already allow) or later. After the stretch, a charge is alike where the other path reads the same slice the same way (in a segment with the same or other boundaries), and otherwise differs. The four parts are:
  - **stretch**: charges for music up to the stretch's end;
  - **alike** (*unrelated later costs*): charges for later music that both paths read the same way, such as a key change into it or a profile charged in another context;
  - **near** (*genuine later evidence*): charges for music read differently within 2 quarter notes after the stretch, such as the close of the stretch's own segment once its extent is known;
  - **far** (*hindsight*): charges for music read differently and heard more than 2 quarter notes after the stretch.

  A stretch's class is its largest positive part at the merge. Frames are weighted equally; every figure is a share of the spoiled frames (42,973 in 4,218 stretches, 3.20% of `tune`) or the corrected frames (100,912 in 10,315 stretches, 7.52%).

### Where the paths part and the moment's path is lost

| | spoiled | corrected |
|---|---:|---:|
| the paths part before the stretch | 56.6% | 61.3% |
| inside it | 32.0% | 30.4% |
| after it (a segment over it grew and was renamed) | 10.5% | 7.3% |
| the moment's path is pruned | 90.6% | 89.7% |
| lost by the final ranking | 4.9% | 6.2% |
| held at the end only beside the beam, and not ranked | 4.0% | 1.1% |
| renamed | 0.4% | 3.0% |
| the merge is within 2 quarter notes after the stretch | 35.7% | 50.4% |
| the merge is later than that | 54.5% | 37.1% |
| no merge (the top's segment over the stretch runs on, or a hybrid lasted to the end) | 9.9% | 12.4% |

The moment's path lasts well beyond the merge. Of the spoiled music where it is pruned or renamed, 11.4% loses it within 4 quarter notes after the stretch, 33.9% within 4 to 8 and 54.7% later. At that point the gap between the two paths (2.30 on average) is almost all charges on music read differently more than 2 quarter notes after the stretch (+1.04 of the summed gap). This is a consequence of the merge, not its cause: after the merge, the moment's path cannot take up the top's reading of the music that follows, so it keeps worse readings of it until it falls out of the beam.

### What decides the merge

| class at the merge | spoiled | corrected |
|---|---:|---:|
| stretch | 4.0% | 4.5% |
| alike (unrelated later costs) | 67.5% | 60.5% |
| near (genuine later evidence) | 16.1% | 21.6% |
| far (hindsight) | 0.2% | 0.1% |
| no gap (the top's path was not ahead) | 2.3% | 0.8% |
| no merge | 9.9% | 12.4% |

By shape (spoiled, with corrected in brackets), the alike share is: another chord 38.4% (21.4%), only the inversion 47.7% (51.1%), another key 81.7% (81.5%), the next key taken early 83.3% (84.7%), the key on both sides 88.8% (81.2%), the previous key kept late 86.3% (79.3%). The near share is: another chord 33.7% (50.0%), only the inversion 22.5% (22.9%), and 3.9% to 13.0% in the key shapes.

The mean gap at the merge is 1.06 for spoiled and 1.41 for corrected music. By hook, the alike part of the spoiled gap is the transition into the later segment (+0.43 of the summed gap where it is more than 2 quarter notes after the stretch, +0.33 within 2) and its departure (+0.30). The stretch part is the slice charges, which favour the moment's reading on the stretch's own segment (−0.63) and the top's on the segments before it (+0.54), as the two paths segment the music around the stretch differently.

The rules of each class, as the mean charge per frame of the class (with the share of the class's summed gap for the first):

| class | spoiled | corrected |
|---|---|---|
| alike | `key.modulation` +0.77 (71%), `function.diatonic_preference` −0.24, `key.unconfirmed_departure` +0.24, `function.applied_resolution` +0.20, `key.segment_profile` −0.14, `key.signature` +0.13 | `key.modulation` +0.64 (48%), `key.unconfirmed_departure` +0.25, `key.absent_tonic` +0.14, `chord.bass_change` +0.10, `key.context_profile` −0.08 |
| near | `chord.bass_change` +0.26 (24%), `chord.completeness` +0.24, `chord.seventh_sonority` +0.13, `key.modulation` +0.13, `chord.ornamental_dissonance` +0.11, `chord.seventh_evidence` +0.10 | `chord.seventh_sonority` +0.58 (35%), `chord.bass_change` +0.32, `chord.seventh_evidence` +0.25, `chord.strong_beat` −0.16, `function.dominant_resolution` +0.14 |
| stretch | `chord.bass_change` +0.27 (45%), `chord.completeness` +0.08, `chord.seventh_evidence` +0.08, `chord.seventh_sonority` +0.07 | `chord.seventh_sonority` +0.31 (25%), `chord.bass_change` +0.24, `chord.seventh_evidence` +0.19, `chord.completeness` +0.16 |

`chord.bass_change`, `chord.completeness` and the seventh rules are close hooks: they charge the stretch's own segment once its extent is known, which is often within the near window.

### Spoiling against correcting

Per frame of each flow, the charges at the merge that differ most between them, with the two largest for comparison (positive favours the top):

| rule [part] | per spoiled frame | per corrected frame |
|---|---:|---:|
| `function.diatonic_preference` [stretch] | −0.170 | −0.012 |
| `key.segment_profile` [stretch] | −0.114 | −0.008 |
| `function.dominant_resolution` [stretch] | −0.087 | −0.025 |
| `key.modulation` [stretch] | +0.017 | −0.110 |
| `function.applied_resolution` [stretch] | +0.079 | +0.009 |
| `key.signature` [stretch] | +0.080 | +0.028 |
| `chord.seventh_sonority` [near] | +0.029 | +0.152 |
| `chord.seventh_evidence` [near] | +0.021 | +0.067 |
| `chord.bass_change` [near] | +0.064 | +0.104 |
| `key.modulation` [alike] | +0.525 | +0.523 |
| `key.unconfirmed_departure` [alike] | +0.193 | +0.205 |

The largest charge, the key change into the later music, weighs the same in both flows. In corrected music the top's path pays a key change of its own within the stretch (−0.110), and the stretch's other evidence is nearly neutral. In spoiled music the stretch's own key evidence favours the moment's reading, and the later key change outweighs it.

### Examples

Spoiled stretches to inspect with `harmo view <score> --expert`, with the playhead before and after the merge (given in quarter notes after the stretch's end):

| piece | m. | time | moment → top | shape | class | merge | main charges at the merge |
|---|---|---:|---|---|---|---:|---|
| quartets-beethoven-ludwig-van-op131-7 | 362 | 1450 | c♯: viio7 → f♯: viio7/V | another key | alike | +0 | `key.segment_profile`, `key.signature` for the moment's reading; `key.modulation` |
| quartets-haydn-franz-joseph-op20-no4-1 | 204 | 609 | e: V → G: V/vi | next key early | alike | +0 | `key.modulation` into the later segment, `function.diatonic_preference` |
| early-choral-monteverdi-claudio-madrigals-book-4-03 | 35 | 136 | G: I → C: V | previous key late | alike | +5 | `key.modulation` into the later segment |
| openscore-liedercorpus-brahms-johannes-marienlieder-op-22-5-ruf-zur-maria | 23 | 136 | E♭: I → B♭: IV | key on both sides | alike | +3 | `key.modulation` into the later segment |
| quartets-beethoven-ludwig-van-op018-no3-4 | 214 | 640 | D: V7 → D: V2 | only the inversion | alike | +2.5 | `chord.completeness` on the later segment |
| quartets-beethoven-ludwig-van-op131-5 | 29 | 116 | E: i6 → E: ♭III | another chord | near | +40 | `chord.completeness` closing the stretch's segment |
| quartets-haydn-franz-joseph-op20-no6-1 | 19 | 54 | A: V7/V → E: V7 | next key early | near | +1.5 | `key.segment_profile`, `chord.seventh_delay` |
| quartets-beethoven-ludwig-van-op074-1 | 230 | 916 | E♭: viio65/ii → f: viio2 | another key | near | +2 | `chord.bass_change` closing the stretch's segment (+3.50) |
| piano-sonatas-beethoven-ludwig-van-op106-hammerklavier-1 | 394 | 1574.5 | B♭: I64 → B♭: I | only the inversion | near | +2 | `chord.bass_change` closing the stretch's segment |
| early-choral-monteverdi-claudio-madrigals-book-3-19 | 17 | 64 | g: i → d: iv | key on both sides | near | +2 | `chord.completeness` on the later segment |
| keyboard-other-chopin-frederic-etudes-op-10-1 | 45 | 176 | C: viiø7 → C: viio | another chord | stretch | +0 | `chord.seventh_sonority` closing the stretch's segment |
| quartets-beethoven-ludwig-van-op018-no3-1 | 170 | 676 | D: V2/IV → D: V65/IV | only the inversion | stretch | +4 | `chord.bass_rivals` |
| piano-sonatas-mozart-wolfgang-amadeus-k311-3 | 191 | 590.75 | D: V2/IV → G: ii6 | previous key late | stretch | +0 | `chord.compatibility`, `key.context_profile` |
| quartets-beethoven-ludwig-van-op018-no5-4 | 6 | 21.5 | A: V → E: I | next key early | stretch | +0 | `function.applied_resolution`, `key.modulation` |
| quartets-beethoven-ludwig-van-op127-3 | 160 | 476 | e♭: V7/VII → D♭: V7 | next key early | far | +8 | `chord.compatibility`, `key.modulation` |
| early-choral-monteverdi-claudio-madrigals-book-3-01 | 37 | 146 | B♭: V → g: VII | key on both sides | far | +4 | `key.modulation` into the later segment |

### What it points to

- **The decision falls where the paths merge, and it trades a key change against the stretch's own evidence.** Spoiling and correcting come from the same comparison: the history that reaches the following music without a key change wins its lead-in. The key-change charges weigh the same per frame in both flows, so lowering them would cut correcting in proportion. What differs is how strongly the stretch's own music supports the moment's reading. A change that lets that evidence count for more when a merge revises an earlier reading would bear on the spoiled music decided at the merge by the alike charges (29,004 frames, 2.16% of `tune`), against 61,091 corrected frames decided the same way.
- **Hindsight in the sense measured here is negligible.** Music read differently more than 2 quarter notes after a stretch decides 0.2% of the spoiled frames. But the merge itself is more than 2 quarter notes after the stretch for 54.5% of the spoiled frames (23,405) and 37.1% of the corrected ones (37,485), so requiring the revising music to fall within 2 quarter notes would put more corrected frames at stake than spoiled ones.
- **In the chord shapes, near evidence corrects more than it spoils.** The close charges of the stretch's segment, heard within 2 quarter notes, are evidence a listener would also use, and they are the main reason the corrected "another chord" music is fixed.

### What the places show

Twenty spoiled places and four corrected ones were read in the viewer (`harmo view --expert`), with the playhead in the stretch, just after the merge and at the end. Eight are the first eight examples above; twelve spoiled and four corrected stretches were drawn from the probe's output with a chance proportional to their frames (seed 27). The screenshots, the viewer pages and each place's verdict are in `runs/round27/inspect/` (`places.json`), which is not part of the repository. The verdicts are those of [inspection.md](inspection.md#how-the-places-were-chosen-and-judged), with "justified" for a revision a listener would also make on the music heard.

| sample | practice | justified | wrong |
|---|---:|---:|---:|
| spoiled, 20 places | 11 | 3 | 6 |
| spoiled, 12 drawn at random | 6 | 3 | 3 |
| corrected, 4 drawn at random | 0 | 4 | 0 |

- **Most spoiled key places are the same hearing written another way.** Nine of the twelve key places set a tonicization against a short modulation or place a pivot elsewhere, which Kostka, Payne and Almén leave to the analyst (2023, pp. 298–299, 304). The moment's reading matched the expert partly because the expert's modulation is heard first.
- **A cadence test sorts the key places, but the experts do not follow it consistently.** Counting an area as a key only if a cadence (a root-position V–I, a cadential six-four or a half cadence) confirms it before it is left (Burstein and Straus 2014, p. 374), the top reading goes against the test in seven places, dropping a confirmed area or adding an unconfirmed one, and follows it in four where the expert does not. Over all of `tune`, the moment's key is favoured at the merge by `key.cadential_confirmation` or `function.dominant_resolution` in about 9,600 spoiled frames and 15,000 corrected ones, so the test alone does not separate the two flows.
- **The wrong in-key places are all the bass:** a struck pedal ignored for a lower note between its strikes (Op. 18 no. 3/iv, m. 214; Op. 106/i, m. 394), and a bass that arrives later renaming the music before it (Op. 131/vii, m. 22; Op. 22 no. 1, m. 22). These are the practices that [bass.md](bass.md) found analysts follow both ways.
- **The evidence behind the justified revisions comes 1 to 6 quarter notes after the stretch:** a root or seventh entering within the same harmony, or a cadence in the new key. It is music a listener would use.

### Probes of the trade-off (rejected)

Seven settings were tried with `diagnose` on `tune`, each touching a charge that the merge weighs, to see whether any moves the spoiled share more than the corrected one. None was built into a variant or benched with intervals. Changes are in points of `tune`, against round 27's base (full 59.91, spoiled 3.20, corrected 7.52):

| setting | full | spoiled | corrected |
|---|---:|---:|---:|
| `key.area_duration` off | +0.03 | −0.06 | −0.11 |
| `key.modulation` 0.75 (from 1) | −0.05 | −0.16 | −0.29 |
| `key.unconfirmed_departure.provisional_share` 1 (from 0.5) | −0.15 | +0.13 | +0.12 |
| `key.unconfirmed_departure.provisional_share` 0 | +0.02 | −0.06 | −0.03 |
| `key.cadential_confirmation` 0.75 (from 0.375) | −0.06 | −0.08 | −0.09 |
| `key.cadential_confirmation` 0.5625 | +0.02 | −0.05 | −0.05 |
| `chord.bass_restruck` 1 (off by default) | +0.05 | −0.02 | +0.02 |

Each moves spoiling and correcting together, as the probe predicts: the charges that decide the merge are the same in both flows. Charging an unconfirmed area's whole cost as it opens raises spoiling, so the share of the cost deferred to the departure does not cause it. The only setting that lowers spoiling more than correcting, a provisional share of 0, gains 0.02 points and gives up the reading held at the moment that the share was set to raise (`key now`, +0.47 at 0.5 when it was measured). `chord.bass_restruck` was rejected in round 24 ([bass.md](bass.md#a-bass-restruck-on-each-strong-beat-round-24)).

### Conclusion

Later listening spoils right readings by the same comparison that corrects twice as much wrong music: a reading that needs one key change fewer for the music that follows, set against the stretch's own evidence. The charges that decide it are known when they are scored, so this is the revision Temperley's model describes (2001, pp. 18–19, 206–207), not hindsight. Most of the spoiled key music differs from the expert only in practice, and the wrong places are the bass practices of [bass.md](bass.md). No change of where a charge lands, or of how much a confirmed area counts, separates the two flows.

### What was not measured

- The rule split of the step at which the moment's path was pruned: pruned hypotheses are not kept for tracing, so the gap is split at the last slice the path was held. Likewise, why the hybrid's continuation was never proposed (it won no lead-in, and was neither a parent in a second key nor a rival) is inferred from how the search opens segments, not traced.
- The merge compares the top's path with a rebuilt hypothesis that the search never scored; its trace sums the same rules as the search would.
- Each charge is placed at one slice: a close at its segment's last slice and a transition at its first, though a close also reads the slice after its segment.
