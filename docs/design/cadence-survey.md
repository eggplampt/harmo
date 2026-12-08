# A survey of false and missed cadences and phrase endings

This document records a visual survey of where the cadence detector and the phrase reader disagree with the expert labels, the patterns found, the changes proposed in order of promise, and one change that was prototyped and measured. It follows [cadence-accuracy.md](cadence-accuracy.md), which records the earlier work on the detector and the forms that were rejected there.

## The detector's weak points before the survey

On the `tune` split, in the top reading, the detector names about four IACs for each one the experts label in the Mozart sonatas (MPS), finds no evaded cadence, finds half cadences with an F1 near 46, and the phrase reader's endings reach an F1 near 54 in MPS and 45 in the Beethoven sonatas (BPS). RESULTS.md gives the current figures. The survey asks what the listener lacked at the places behind these figures.

## How the places were sampled and read

`harmo probe-cadences --set tune` lists every expert label with what the detector heard there, and every detection without a label. `tools/inspection/cadence_sample.py` draws a fixed number of places of each kind from that list, with a fixed seed, so that the sample is not chosen by eye. It drew 52 places in 40 pieces: 34 in MPS, 8 in BPS, 6 in the Bach chorales and 4 in TAVERN, spread over false and missed cadences of each type, cadences heard as another type, and false and missed phrase endings.

Each piece was rendered with `harmo view --expert`, and `viewer/e2e/cadenceShots.mjs` took one screenshot per place with the playhead on it, the final reading shown and the detector's own explanation opened. The screenshots are in `runs/cadence-survey/shots/S01.png` to `S52.png`, with the list of places in `runs/cadence-survey/places.json`. The `runs` directory is not kept in git, so the commands under [Reproducing the survey](#reproducing-the-survey) regenerate them.

Forty-one places were read from the screenshot, as a musician reads a score: where the phrase begins and ends, what formal function the bars have in Caplin's terms, and whether the expert's label or the detector's reading is the better one. Eleven places (S28, S38, S39, S41, S42, S44, S45, S47, S48, S50, S52) were judged from the probe's chords, labels and rejection alone, and their verdicts are less certain.

## What the 52 places show

| Pattern | Places | Count |
| --- | --- | ---: |
| The harmony or key reading is wrong, so the cadence rules never see the cadence | S04, S05, S06, S10, S12, S21, S23, S32, S37, S39, S51 | 11 |
| A dominant that is prolonged after a half cadence: the detector hears further half cadences on it, or an authentic cadence when the tonic begins the next theme, or misses the labeled re-arrival | S01, S02, S07, S18, S29, S33, S34 | 7 |
| The label is misplaced or missing and the detection is right | S08, S09, S14, S16, S43 | 5 |
| A period: the antecedent ends on V and the tonic that follows restates the opening | S03, S17, S20 | 3 |
| A cadence that is repeated in a codetta or closing section, of which the expert labels one | S11, S35, S49 | 3 |
| `cadence.prolonged_tonic` rejects I–V–I that does end a phrase, or i–V7–VI | S40, S46, S47 | 3 |
| `cadence.arrival_meter` rejects a tonic that arrives on a weaker beat than its dominant | S13, S22, S48 | 3 |
| An evaded cadence that the detector reads as an IAC or does not read | S24, S25, S26 | 3 |
| A deceptive cadence reached through an applied chord of vi, with no root-position V | S27, S28 | 2 |
| A dominant that the detector reads with its seventh from the start, where the expert hears a triad | S19, S52 | 2 |
| An IAC with an inverted dominant (V65–I) | S41, S42 | 2 |
| A false phrase ending at a fermata inside a cadenza (S30) or on a deceptive cadence (S31) | S30, S31 | 2 |
| A chorale cadence detected one or two beats before the labeled phrase end | S44, S45 | 2 |
| A false half cadence on I–V with no nearby label, cause not determined | S38, S50 | 2 |
| The melody rests at the arrival, so the highest note sounding is an accompaniment note and a PAC is heard as an IAC | S15 | 1 |
| A tonic after IV–V that begins a new theme, heard as an IAC | S36 | 1 |

Three observations follow from the table.

**Most errors come from grouping, not from chords.** In 14 of the 52 places (the dominant prolonged after a half cadence, the period, the repeated cadence and the tonic that begins a theme) the detector reads every chord as the expert does and errs about which chord ends a group. A V–I progression is not a cadence when the I begins something, and a dominant that has already ended a phrase does not end another one each time it returns.

**A fifth of the sample is the harmonic reading.** Eleven places fail because the chord or the key under the cadence is wrong: an arpeggiated dominant read as inverted (S32), a tonicized IV read as a key (S04), a six-four read as a root-position chord (S37). These belong to the harmonic search, and a cadence rule cannot repair them.

**A tenth of the sample is the labels.** In five places the detector is right by the expert's own chords: a cadence label one bar before the chord that completes it (S08), a cadence that ends a variation at a double bar and has a phrase label but no cadence label (S09), the final chord of a chorale with no phrase label (S43).

## Counts over the whole split

The probe's list for `tune` gives the size of each pattern beyond the sample. All counts are in the top reading, before the prototype below.

- **Period and return.** Of 168 half cadences that the detector misses in MPS, 58 are rejected because the dominant resolves to the tonic within what is heard, and 31 further half cadences are heard as an authentic cadence on that tonic. A comparison of the notes shows that in 31 of the 58 and 12 of the 31 the tonic restates music heard 2, 4, 8 or 16 bars earlier or at the opening of the piece, against 21 of 361 correctly detected authentic cadences. Of the 144 false IACs in MPS, 32 arrive on such a restatement, and 17 of the 96 false PACs.
- **Dominant read with a seventh.** 38 missed half cadences in MPS are rejected because the dominant is read as a seventh chord from its arrival, and 13 because it gains a seventh soon after.
- **Prolonged tonic.** `cadence.prolonged_tonic` rejects 31 labeled cadences in MPS (22 PAC, 9 IAC), 27 in BPS, 67 phrase endings in TAVERN and 175 in the chorales. In 10 of those in TAVERN and the chorales the arrival is the submediant, which does not return to the tonic.
- **Arrival meter.** `cadence.arrival_meter` rejects 8 labeled PACs in MPS and 67 labeled phrase endings in the chorales.
- **Deceptive cadences.** 13 of the 27 missed deceptive cadences in MPS are approached through an applied chord of vi.
- **Evaded cadences.** That a cadence follows within four bars does not tell an evaded cadence from an IAC: of the detected IACs in MPS that a PAC follows within four bars, 9 are labeled EC, 15 IAC, 10 HC, 3 PAC and 31 have no label.
- **Labels.** 46 of the 1141 typed cadence labels in the two sonata corpora sit on a chord that, by the expert's own numeral, cannot end that cadence. They are concentrated in four movements: Op. 2 No. 2/i (11 of 23), K. 310/ii (7 of 12), K. 570/iii (6 of 15) and Op. 109/i (4 of 7). In the chorales 48 false detections fall on the last chord of a piece, where the corpus has no phrase label, and 107 fall one or two quarter notes from a label.

## Proposed changes, in order of promise

Each change is stated as what the listener should hear, with its source and with how it stays within what a listener knows at the time.

1. **A tonic on which a beginning returns begins a phrase.** After a root-position dominant triad, a tonic that restates the opening of the phrase before, or of the piece, begins a consequent or a returning theme: the dominant ends its phrase with a half cadence and no authentic cadence arrives. Caplin (2024, p. 29) describes the consequent as bringing back "the same basic pitches" as the antecedent after its half cadence, and (p. 119) takes the return of the basic idea as the mark of a new unit; Kostka, Payne and Almén (2023, p. 155) define the parallel period by phrases that "begin with similar or identical material"; Temperley (2001, p. 70) prefers groups that begin at parallel points. The restatement is heard after the tonic arrives, so the half cadence is heard by revision, and the listener compares only music already heard. This differs from the melody gap and the lone-note forms rejected earlier, which sought the grouping in silence and texture: it uses what returns. It is prototyped below.
2. **A dominant that is prolonged after a half cadence makes no further cadence.** After a half cadence, while the music only alternates the dominant with its six-four or its neighbors, the passage is a standing on the dominant (Caplin 2024, p. 38): its returns to V are not new half cadences, and the tonic that ends it begins the next unit and makes no authentic cadence unless a cadential progression leads to it. The listener knows the half cadence and the harmonies since it, so the judgment needs nothing later. Seven of the 52 places are of this kind (S01, S02, S07, S18, S29, S33, S34).
3. **A narrower `cadence.prolonged_tonic`.** The rule rejects 300 labeled endings on `tune`. Two exemptions are worth measuring: an arrival on the submediant, which leaves the tonic and so cannot prolong it (S46; 10 labels), and I–V–I that closes a group whose last cadence lies a phrase length back (S40, S47), where Caplin's prolongational reading (2024, p. 24) competes with a cadence that the phrase has been waiting for. The second needs care, because the rule exists to prevent cadences inside a basic idea.
4. **A half cadence on a dominant that stays.** Where the dominant is read with its seventh from the start but the seventh is a passing or ornamental note, and the dominant then holds for a bar or more, the listener hears an arrival on the dominant by revision (S19, S33, S52; 38 missed half cadences in MPS). Caplin (2024, p. 23, n. 70) allows the seventh after the arrival; the open question is a seventh that sounds briefly at it. The earlier rejected form counted every dominant seventh as a triad; this one asks that the seventh not persist.
5. **The melody's closure read from the melody.** Where the upper voice rests at the arrival and re-enters on the tonic within the listener's allowance, the highest note sounding is an accompaniment note, and the cadence is perfect (S15; 17 PACs heard as IACs in MPS).
6. **Arrivals after the beat.** A tonic that resolves on the second beat after a dominant held over the bar line (S22), and a tonic on the second half of a 6/8 bar (S13), are rejected by `cadence.arrival_meter`. The rule compares beat strength alone; a dominant that occupies the strong beat as a suspension or appoggiatura chord over the tonic's bass would be the exception to measure.
7. **Deceptive and evaded cadences in their common forms.** A deceptive cadence reached through vii°7/vi or V/vi has no root-position V (S27, S28; 13 of 27 missed). An evaded cadence often runs cadential six-four, V2, I6 (S24), where the bass leaves the dominant by step before the tonic; this differs from the rejected form that called every I6 after a dominant an evasion, because it asks for the cadential six-four first. S25 and S26, where the melody leaps away from a root-position tonic and the cadence is repeated, cannot be told from an IAC by what follows, as the count above shows.
8. **Fermatas inside a cadenza** end no phrase (S30). A fermata is strong evidence in the chorales and weak elsewhere; the weight could depend on whether a cadence accompanies it.
9. **Deceptive cadences as phrase endings.** Setting the phrase reader's weight for a deceptive cadence to zero was measured and changes nothing of note: MPS phrase endings +0.2 [+0.0, +0.4], other corpora within ±0.1. It is not worth a change.

Two matters concern the data and not the listener: the 46 misaligned cadence labels in four movements, and the missing phrase label on the last chord of the chorales. Correcting or excluding them would move the figures by more than several of the changes above, and would make the false-detection counts easier to read.

## Prototype: `cadence.restated_beginning`

The first proposal is implemented on this branch in `src/cadence/restatement.rs`, with the rule's text and citations in `src/cadence/rules.rs`.

**What the rule hears.** The music from a tonic's arrival, for two quarter notes or as far as the listener has heard, is compared with the music 2, 4, 8 and 16 bars earlier at the same point in the bar, and with the opening of the piece. It is a restatement when at least 60% of the note onsets of the two stretches, taken together, have the same pitch at the same time, with at least three notes of three pitches. The earlier music must have begun a phrase: it lies at the start of the piece or within four quarter notes after a cadence, and not on a cadence's arrival. The two quarter notes before the tonic must not restate what came before the earlier music, which excludes a passage repeated whole with its cadence. A tonic under a fermata begins nothing. Where these hold after a root-position dominant triad, the dominant is not penultimate, so the half cadence stands, and no authentic cadence arrives.

**Causality.** The top reading hears the restatement after the tonic and so revises the dominant into a half cadence up to two quarter notes after the tonic arrives. The reading held at the moment compares only what has sounded two quarter notes after the dominant, which is why its gain is smaller. Every comparison is with earlier music and earlier cadences.

**Forms tried.** Five forms were measured against the same base (`runs/1796750275-survey-base.json`, main at 1bb7d81). The comparison alone, without the conditions on the earlier music, raised MPS half cadences by 6.1 points but lowered BPS cadences of any type by 3.9 [−6.8, −0.7] and the chorales' by 1.4 [−2.0, −0.8], because cadences in repeated passages were rejected. The conditions on the earlier music removed most of that loss. The last loss was nine labeled cadences in which a dominant seventh resolves into a tonic that both ends one phrase and begins the returning theme (K. 570/i mm. 19 and 151, Op. 2 No. 3/i mm. 138, 212 and 232). Limiting the rule to a dominant triad, as Caplin's distinction between the two dominants suggests (2024, p. 102), keeps all nine.

**Result.** Changes in F1 on `tune` against the base, with 95% intervals (`runs/1796751743-survey-restated-beginning.json`):

| Corpus | Figure | Top reading | Held at the moment |
| --- | --- | --- | --- |
| MPS | HC | +5.3 [+2.3, +9.5] | +1.5 [+0.2, +3.3] |
| MPS | IAC | +1.5 [−0.4, +3.5] | +1.2 [−0.5, +2.9] |
| MPS | PAC | +0.2 [+0.0, +0.6] | +0.3 [+0.1, +0.7] |
| MPS | any type | +1.6 [+0.5, +3.1] | +0.4 [−0.1, +1.0] |
| MPS | phrase endings | +2.1 [+1.1, +3.3] | +1.0 [+0.4, +1.8] |
| BPS | every figure | +0.0 [+0.0, +0.0] | +0.0 [+0.0, +0.0] |
| Bach chorales | any type | +0.0 [−0.1, +0.2] | −0.1 [−0.3, +0.0] |
| Bach chorales | phrase endings, fermatas not weighed | +0.0 [−0.2, +0.2] | −0.1 [−0.3, +0.0] |
| TAVERN | any type | +1.2 [+0.1, +2.4] | +0.7 [+0.1, +1.5] |
| TAVERN | phrase endings | +1.0 [+0.1, +2.1] | +0.6 [+0.1, +1.3] |

The change passes the cadence checks of [measures.md](../measures.md): the F1 of the targeted type, half cadences in MPS, improves with an interval that excludes zero, and no corpus's cadences of any type or phrase endings fall. The harmonic layers are untouched, since the rule reads the search's result.

**Mechanism.** The probe confirms that the gain comes from the places the rule was written for. In MPS, 15 half cadences that were missed are now heard and 8 that were heard as IACs are now heard as half cadences; false IACs fall from 144 to 128 and false PACs from 96 to 93; one labeled IAC is lost. In TAVERN, 12 labeled phrase endings gain a half cadence. No labeled cadence is rejected by the new rule. Of the three periods in the sample, S17 is corrected; S03 and S20 are not, because the consequent there is varied beyond the 60% threshold or its antecedent does not begin within a bar of a detected cadence.

**Status.** The rule is on the branch `cadence-survey` and is not merged. Before it is kept, it needs a detector test at the level of the cadence rules, the generated RESULTS.md, and a look at whether the strict conditions can be relaxed without losing the BPS cadences: the offline count suggests that about twice as many half cadences before a restatement are within reach.

## Reproducing the survey

```
harmo probe-cadences --set tune > probe.jsonl
harmo probe-cadences --set tune --lone > lone.jsonl
python3 tools/inspection/cadence_sample.py probe.jsonl lone.jsonl > runs/cadence-survey/places.json
harmo view data/<score> --expert --out runs/cadence-survey/pages/<piece>.html
cd viewer && node e2e/cadenceShots.mjs ../runs/cadence-survey/places.json ../runs/cadence-survey/pages ../runs/cadence-survey/shots
harmo bench --set tune --cadences --compare runs/1796750275-survey-base.json
```

The screenshot script needs `HARMO_BROWSER` set to a Chromium binary.
