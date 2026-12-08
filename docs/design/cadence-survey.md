# A survey of false and missed cadences and phrase endings

This document records a visual survey of where the cadence detector and the phrase reader disagree with the expert labels, the patterns found, the changes proposed in order of promise, and one change that was prototyped, reviewed for causality and measured. It follows [cadence-accuracy.md](cadence-accuracy.md), which records the earlier work on the detector and the forms that were rejected there.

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

1. **A tonic on which a beginning returns begins a phrase.** After a root-position dominant triad, a tonic that restates the opening of the phrase before, or of the piece, begins a consequent or a returning theme: the dominant ends its phrase with a half cadence and no authentic cadence arrives. Caplin (2024, p. 29) describes the consequent as bringing back "the same basic pitches" as the antecedent after its half cadence, and (p. 119) takes the return of the basic idea as the mark of a new unit; Kostka, Payne and Almén (2023, p. 155) define the parallel period by phrases that "begin with similar or identical material"; Temperley (2001, p. 70) prefers groups that begin at parallel points in the metrical structure. The restatement is heard after the tonic arrives, so the half cadence is heard by revision, and the listener compares only music already heard. This differs from the melody gap and the lone-note forms rejected earlier, which sought the grouping in silence and texture: it uses what returns. It is prototyped and measured [below](#the-rule-cadencerestated_beginning).
2. **A dominant that is prolonged after a half cadence makes no further cadence.** After a half cadence, while the music only alternates the dominant with its six-four or its neighbors, the passage is a standing on the dominant (Caplin 2024, p. 38): its returns to V are not new half cadences, and the tonic that ends it begins the next unit and makes no authentic cadence unless a cadential progression leads to it. The listener knows the half cadence and the harmonies since it, so the judgment needs nothing later. Seven of the 52 places are of this kind (S01, S02, S07, S18, S29, S33, S34).
3. **A narrower `cadence.prolonged_tonic`.** The rule rejects 300 labeled endings on `tune`. Two exemptions are worth measuring: an arrival on the submediant, which leaves the tonic and so cannot prolong it (S46; 10 labels), and I–V–I that closes a group whose last cadence lies a phrase length back (S40, S47), where Caplin's prolongational reading (2024, p. 24) competes with a cadence that the phrase has been waiting for. The second needs care, because the rule exists to prevent cadences inside a basic idea.
4. **A half cadence on a dominant that stays.** Where the dominant is read with its seventh from the start but the seventh is a passing or ornamental note, and the dominant then holds for a bar or more, the listener hears an arrival on the dominant by revision (S19, S33, S52; 38 missed half cadences in MPS). Caplin (2024, p. 23, n. 70) allows the seventh after the arrival; the open question is a seventh that sounds briefly at it. The earlier rejected form counted every dominant seventh as a triad; this one asks that the seventh not persist.
5. **The melody's closure read from the melody.** Where the upper voice rests at the arrival and re-enters on the tonic within the listener's allowance, the highest note sounding is an accompaniment note, and the cadence is perfect (S15; 17 PACs heard as IACs in MPS).
6. **Arrivals after the beat.** A tonic that resolves on the second beat after a dominant held over the bar line (S22), and a tonic on the second half of a 6/8 bar (S13), are rejected by `cadence.arrival_meter`. The rule compares beat strength alone; a dominant that occupies the strong beat as a suspension or appoggiatura chord over the tonic's bass would be the exception to measure.
7. **Deceptive and evaded cadences in their common forms.** A deceptive cadence reached through vii°7/vi or V/vi has no root-position V (S27, S28; 13 of 27 missed). An evaded cadence often runs cadential six-four, V2, I6 (S24), where the bass leaves the dominant by step before the tonic; this differs from the rejected form that called every I6 after a dominant an evasion, because it asks for the cadential six-four first. S25 and S26, where the melody leaps away from a root-position tonic and the cadence is repeated, cannot be told from an IAC by what follows, as the count above shows.
8. **Fermatas inside a cadenza** end no phrase (S30). A fermata is strong evidence in the chorales and weak elsewhere; the weight could depend on whether a cadence accompanies it.
9. **Deceptive cadences as phrase endings.** Setting the phrase reader's weight for a deceptive cadence to zero was measured and changes nothing of note: MPS phrase endings +0.2 [+0.0, +0.4], other corpora within ±0.1. It is not worth a change.

Two matters concern the data and not the listener: the 46 misaligned cadence labels in four movements, and the missing phrase label on the last chord of the chorales. Correcting or excluding them would move the figures by more than several of the changes above, and would make the false-detection counts easier to read.

Round 28 traced both ([check-changes.md](../check-changes.md)). The count of 46 compared BPS's labels with another analyst's chords; against the labels' own numerals, 15 labels in K. 310/ii and K. 570/iii sat on a chord of the cadential progression, mostly a bar before the arrival, and were moved to it, and one first-ending label that the score lacks was removed. Labels in second endings had been read onto the first ending's chord, and the chorale analyses leave the phrase ending unmarked at the last chord and write `:||` in its place at a repeat; both are now read.

## The rule `cadence.restated_beginning`

The first proposal was prototyped on the branch `cadence-survey`, then reviewed, corrected and measured again in round 28 on the branch `r28-restated-beginning`. It lives in `src/cadence/restatement.rs`, with its text and citations in `src/cadence/rules.rs`.

**What the rule hears.** The music from a tonic's arrival, for two quarter notes or as far as the listener has heard, is compared with the music 2, 4, 8 and 16 bars earlier at the same point in the bar, and with the opening of the piece. It is a restatement when at least 60% of the note onsets of the two stretches, taken together, have the same pitch at the same time, with at least three notes of three pitches. The earlier music must have begun a phrase: it lies at the start of the piece or within four quarter notes after the arrival of a cadence heard by then, and not within a quarter note of one. The two quarter notes before the tonic must not restate what came before the earlier music, which excludes a passage repeated whole with its cadence. A tonic under a fermata begins nothing. Where these hold after a root-position dominant triad, the dominant is not penultimate, so the half cadence stands, and no authentic cadence arrives. The half cadence's trace names the tonic that begins the next phrase, and `analyze` and the viewer list it among the cadence's chords as its `beginning`.

**Causality.** The restatement is heard after the tonic, which comes after the dominant's own moment, so the half cadence can only be heard by revision. The two readings hear it as follows.
- **The reading held at the moment** judges the dominant on what has sounded two quarter notes after it. The restatement is compared only over the part of it that has sounded by then, so a tonic that arrives on the beat after the dominant is heard to restate only from what one beat of it shows, and a tonic that arrives later is not compared at all. This is why the gain held at the moment is smaller.
- **The top reading** is the reading kept once the piece has been heard, and it revises the dominant into a half cadence once two quarter notes of the restatement have sounded: the tonic must arrive within two quarter notes of the dominant, as for any half cadence, and the comparison then runs two quarter notes past the tonic. That is the look-ahead that a judgment at the tonic's own moment has, and no more.
- **Every comparison is with earlier music.** The earlier stretches end at least two bars before the tonic, and the stretch before the tonic ends at it.

The review found two leaks in the prototype, both now fixed.
- **Cadences not yet heard.** Whether the earlier music began a phrase was read from the reading's cadences after `cadence.goal_of_passage` had run over the whole piece. That rule lets a stronger cadence within two bars replace the one before it, so a cadence could already be missing because of one that had not yet sounded. The rule now keeps only the cadences heard by the time the restatement is compared, each two quarter notes after it arrives, and applies `cadence.goal_of_passage` to those alone.
- **A fermata not yet heard.** The test for a fermata looked two quarter notes past the tonic even where the reading held at the moment had heard less. It now looks only as far as the music compared.

Two further corrections concern what the rule reports, not what it hears. The prototype's half cadence said that the dominant was "neither resolved nor given a seventh in what is heard", which is false where the tonic follows; the trace now says that the dominant goes on to a tonic that begins a phrase, and cites `cadence.restated_beginning`. The alternatives that other hypotheses imply, and the cadence probe, judged with no cadences at all, so that the rule almost never applied there; they now judge with the same cadences as the reading they describe.

**Sources.** The citations were checked against the texts in `references/`. Caplin (2024, p. 29) says that the consequent's opening "brings back the same basic pitches of the antecedent" after the half cadence that closes it. On p. 119 he takes the return of the basic idea as the start of the next unit, and names "the appearance of a final dominant triad" among the features that make a listener sense a half cadence rather than an IAC; on p. 102 a half cadence needs a root-position dominant and, traditionally, a triad, while an authentic cadence's dominant can be a consonant triad, though not typically. Kostka, Payne and Almén (2023, p. 155) call a period parallel when "both phrases begin with similar or identical material". Temperley's PSPR 3 (2001, p. 70) prefers "to begin successive groups at parallel points in the metrical structure", which is why the rule compares at the same point in the bar; the prototype's citation added "with parallel material", which Temperley leaves out of his model, and it is corrected.

**Forms tried.** Eight forms have been measured in all.
- **Five in the survey,** against the base `runs/1796750275-survey-base.json` (main at 1bb7d81). The comparison alone, without the conditions on the earlier music, raised MPS half cadences by 6.1 points but lowered BPS cadences of any type by 3.9 [−6.8, −0.7] and the chorales' by 1.4 [−2.0, −0.8], because cadences in repeated passages were rejected. The conditions on the earlier music removed most of that loss. The last loss was nine labeled cadences in which a dominant seventh resolves into a tonic that both ends one phrase and begins the returning theme (K. 570/i mm. 19 and 151, Op. 2 No. 3/i mm. 138, 212 and 232). Limiting the rule to a dominant triad, as Caplin's distinction between the two dominants suggests (2024, pp. 102, 119), keeps all nine.
- **The causal form,** the fifth with the two leaks fixed. Against the prototype on round 28's base it differs in one chorale, by +0.02 [+0.00, +0.06] in the chorales' phrase endings held at the moment; every other cadence figure is unchanged.
- **Two relaxations,** each fixed before measuring and measured against the causal form, aimed at the half cadences that the offline count put within reach. Sharing 50% of the onsets in place of 60%, for consequents varied beyond the threshold (S03), changed MPS half cadences by +0.23 [−1.41, +1.91] and BPS cadences of any type by −0.31 [−0.98, +0.00]. Letting the earlier music begin within eight quarter notes after a cadence in place of four, for antecedents that begin later than a bar after one (S20), changed MPS half cadences by +0.23 [+0.00, +0.64] and BPS half cadences by −0.24 [−0.68, +0.00]. Neither gains anything that the intervals can show, and both are rejected. The half cadences that the offline count found but the rule misses are mostly restatements that the conditions on the earlier music exclude, and those conditions are what keeps the cadences of repeated passages.

**Result.** Changes in F1 on `tune` against round 28's base (`runs/round28/base.json`), with 95% intervals, for the causal form (`runs/round28/restated-beginning/1796752719-r28-restated-causal.json`, with the runs of the other round 28 forms beside it):

| Corpus | Figure | Top reading | Held at the moment |
| --- | --- | --- | --- |
| MPS | HC | +5.28 [+2.34, +9.48] | +1.46 [+0.22, +3.25] |
| MPS | IAC | +1.51 [−0.37, +3.52] | +1.22 [−0.52, +2.89] |
| MPS | PAC | +0.25 [+0.00, +0.58] | +0.34 [+0.08, +0.71] |
| MPS | any type | +1.55 [+0.50, +3.11] | +0.37 [−0.10, +0.98] |
| MPS | phrase endings | +2.08 [+1.06, +3.30] | +1.02 [+0.41, +1.79] |
| BPS | every figure | +0.00 [+0.00, +0.00] | +0.00 [+0.00, +0.00] |
| Bach chorales | any type | +0.04 [−0.10, +0.22] | −0.10 [−0.27, +0.02] |
| Bach chorales | phrase endings | +0.02 [+0.00, +0.06] | −0.06 [−0.17, +0.04] |
| Bach chorales | phrase endings, fermatas not weighed | +0.00 [−0.18, +0.20] | −0.11 [−0.27, +0.02] |
| TAVERN | any type | +1.20 [+0.15, +2.45] | +0.71 [+0.12, +1.47] |
| TAVERN | phrase endings | +1.03 [+0.13, +2.12] | +0.62 [+0.11, +1.28] |

The F1 of MPS half cadences in the top reading goes from 46.2 to 51.5 [44.4, 57.1], and held at the moment to 46.4 [36.7, 53.8]. Every harmonic figure of every piece is identical to the base's, since the rule reads the search's result and changes nothing in it.

**The checks.** The change passes the cadence checks of [measures.md](../measures.md#keeping-a-change).
- **Accuracy:** the F1 of the targeted type, half cadences in MPS, improves in both readings with intervals that exclude zero.
- **No corpus harmed:** no corpus's cadences of any type or phrase endings fall; the largest drop, the chorales' phrase endings held at the moment without fermatas, has an interval that reaches above zero.
- **Mechanism:** the gain comes from the places the rule was written for. The survey's probe of the prototype, whose cadences in MPS, BPS and TAVERN are the same as this form's, found the following. In MPS, 15 half cadences that were missed are now heard and 8 that were heard as IACs are now heard as half cadences; false IACs fall from 144 to 128 and false PACs from 96 to 93; one labeled IAC is lost. In TAVERN, 12 labeled phrase endings gain a half cadence. In the round 28 probe no labeled cadence is rejected by the rule. Of the three periods in the sample, S17 is corrected; S03 and S20 are not, because the consequent there is varied beyond the threshold or its antecedent does not begin soon enough after a detected cadence.

**The viewer.** In K. 570/iii the top reading now hears a half cadence in m. 4, whose trace names the tonic of m. 5 that restates m. 1, and the same half cadence in m. 18, before the theme returns in m. 19 (`runs/round28/restated-beginning/shots/`). The grouping is the expert's, but the timing is not: harmo hears the dominant on beat 3, where the expert reads ii6, then a cadential six-four on beat 4 and the dominant half a beat later. harmo's half cadence lies a beat and a half before the expert's, outside the matching tolerance, so these two count as false detections. The cause is the harmonic reading of the cadential six-four, which no cadence rule can repair.

**Status.** Recommended for merging in round 28, in the causal form.

## The rule `cadence.standing_on_dominant`

The second proposal was built in round 28 on the branch `r28-standing-dominant`. It lives in `src/cadence/standing.rs`, with its text and citations in `src/cadence/rules.rs`.

**What the sources say.** Caplin (2024, p. 38) calls the passage that follows a half cadence a standing on the dominant: it "prolongs dominant harmony" and is postcadential, not cadential, in function. On p. 52 he discusses a dominant that ended a half cadence and was then prolonged until it resolved to a root-position tonic. Hearing an authentic cadence there "would require a massive retrospective reinterpretation", since "the ultimate dominant" would have to become "a penultimate one". He adds that "normally, a standing on the dominant progresses to a tonic that initiates a new formal process".

**What the rule hears.** Take a half cadence that the reading has heard by the time a later chord arrives. If every chord from that half cadence up to the later chord prolongs its dominant, the later chord lies within a standing on the dominant. A chord prolongs the dominant when it is the dominant triad or seventh chord in any position, or any chord of the key over the dominant in the bass, such as the six-four or a neighbor above a dominant pedal. In a standing on the dominant:
- **a return of the dominant** is no new half cadence;
- **the tonic or submediant** that the dominant goes to makes no authentic or deceptive cadence.

A chord that leaves the dominant ends the standing, such as a pre-dominant with its own bass. A cadential progression that follows can then close a cadence as before.

**Causality.** The rule reads only the half cadences that the reading has heard by the time the later chord arrives, each heard two quarter notes after its own arrival, and among them only those that `cadence.goal_of_passage` keeps when only they have been heard. It reads only the chords before the later chord. So it needs nothing that sounds after the moment it judges. The reading held at each moment kept only the three segments before a slice, which can stop short of the half cadence. It now goes further back while the segments prolong a dominant, and so does the probe's `hearing_at`.

**What was at stake.** This was counted with `probe-cadences --set tune` on the top reading, comparing the probe with the rule against the probe without it. The detector's error kinds that the rule targets are false IACs and PACs on the tonic that ends a standing, and false half cadences on returns of the dominant.
- **MPS:** 27 false detections in such passages: 11 IACs, 8 PACs, 6 HCs and 2 DCs. 2 labeled PACs are at risk.
- **BPS:** 13 false detections: 7 IACs, 1 PAC and 5 HCs. No labeled cadence is at risk.
- **TAVERN:** 46 false detections: 30 IACs, 10 PACs, 3 HCs and 3 DCs. 4 labeled phrase endings are at risk.
- **Chorales:** 3 false IACs.

**Forms.** Three forms were fixed before any bench, and each was measured once.
- **A**, the rule as described.
- **B**, only its first effect: returns of the dominant make no half cadence, and the tonic is judged as before. This form shows how the two effects divide the result.
- **C**, form A, but with a root-position tonic also counted as a neighbor between returns of the dominant, for the half cadences only. It was aimed at S07, where a development alternates i and V a bar each.

**Results.** Changes in F1 on `tune`, with 95% intervals. Forms A, B and C were measured against `runs/round28/base3.json`. After the corpus's cadence labels were corrected in round 28, form A was measured again against `runs/round28/base4.json`, and its changes differ from those against base3 by at most 0.04. The table gives form A against base4 (`runs/round28/standing-dominant/1796753654-sod-A-base4.json`) and forms B and C against base3. Every run is kept in `runs/round28/standing-dominant/`.

| Corpus | Figure | A, top | A, now | B, top | C, top |
| --- | --- | --- | --- | --- | --- |
| MPS | IAC | **+1.08 [+0.45, +1.78]** | **+0.90 [+0.31, +1.57]** | +0.00 | +1.08 [+0.45, +1.78] |
| MPS | HC | +0.49 [+0.00, +1.29] | +0.22 [+0.00, +0.59] | +0.48 [+0.00, +1.25] | +0.80 [+0.18, +1.62] |
| MPS | PAC | +0.37 [−0.28, +1.19] | +0.59 [+0.00, +1.34] | +0.00 | +0.37 [−0.29, +1.18] |
| MPS | any type | +0.74 [+0.25, +1.26] | +0.64 [+0.28, +1.11] | +0.19 [+0.00, +0.51] | +0.86 [+0.39, +1.35] |
| MPS | phrase endings | −0.02 [−0.77, +0.59] | +0.14 [−0.51, +0.70] | −0.14 [−0.39, +0.00] | +0.06 [−0.70, +0.68] |
| BPS | IAC | +2.10 [+0.31, +4.22] | +1.23 [+0.00, +2.68] | +0.00 | +2.10 [+0.31, +4.22] |
| BPS | HC | +1.27 [+0.00, +3.23] | −0.33 [−3.23, +1.55] | +1.27 [+0.00, +3.23] | −3.25 [−11.37, +3.74] |
| BPS | any type | +1.43 [+0.44, +2.74] | +0.69 [−0.58, +1.92] | +0.54 [+0.00, +1.49] | +0.29 [−2.27, +2.94] |
| BPS | phrase endings | +1.73 [−0.34, +4.81] | +0.87 [−0.48, +2.87] | +0.31 [+0.00, +0.78] | +1.27 [−1.61, +4.36] |
| Bach chorales | any type | +0.13 [+0.00, +0.32] | +0.13 [+0.00, +0.32] | +0.00 | +0.11 [+0.02, +0.26] |
| Bach chorales | phrase endings, fermatas not weighed | +0.13 [+0.00, +0.31] | +0.12 [+0.00, +0.30] | +0.00 | +0.11 [+0.02, +0.26] |
| TAVERN | any type | +0.76 [+0.32, +1.20] | +0.44 [+0.05, +0.84] | −0.08 [−0.37, +0.14] | +0.48 [−0.46, +1.32] |
| TAVERN | phrase endings | +0.96 [+0.31, +1.63] | +0.31 [−0.07, +0.66] | −0.00 [−0.31, +0.33] | +0.63 [−0.15, +1.55] |

With form A, the F1 of MPS IACs in the top reading becomes 26.8 [17.4, 35.0], and the F1 of MPS cadences of any type 63.0 [60.5, 65.4]. Every harmonic figure of every set is identical to the base's, since the rule reads the search's result and changes nothing in it.

**Form A passes the cadence checks** of [measures.md](../measures.md#keeping-a-change).
- **Accuracy:** the targeted type is the IAC, since most of the false authentic cadences after a standing are IACs. Its F1 in MPS rises in both readings with intervals that exclude zero, and in BPS in the top reading. The half cadences, the rule's second target, rise too, but their intervals reach zero, so the gain on them is not shown.
- **No corpus harmed:** no corpus's F1 of any type or of phrase endings falls. The only decline, MPS phrase endings in the top reading, is −0.02 [−0.77, +0.59].
- **Mechanism:** the rule removes only cadences within a standing on the dominant, and the probe lists them. In MPS it removes 27 false detections and 2 labeled PACs, and loses no labeled IAC. In K. 333/iii, m. 164 the lost PAC follows a dominant in m. 158 that harmo reads where the six-four of the cadenza begins, so an error of the harmonic reading makes the half cadence that the rule then follows. Of the seven places in the sample, the rule corrects S01 (K. 281/i, m. 87) and S02 (K. 570/ii, m. 44): the half cadence stays and the false IAC is gone. S07 needs form C. S18 and S33 are missed half cadences on a dominant read with its seventh, and S34 is a missed phrase ending, which a rule that only removes cadences cannot supply. S29 is a false half cadence on a dominant reached from a diminished chord that is not over the pedal, so it ends no standing.

**Forms B and C are rejected.** B gains nothing that the intervals can show, which means the gain of A comes from the tonic that ends a standing. C corrects S07 and raises MPS half cadences to +0.80 [+0.18, +1.62]. But in BPS and TAVERN a root-position tonic between dominants is often where a new phrase begins. C loses 5 labeled half cadences in BPS (HC −3.25 [−11.37, +3.74]) and 10 labeled phrase endings in TAVERN. With the tonic a neighbor, the passage cannot be told from a tonic prolongation that begins a theme.

**The viewer.** No Chromium binary was available in the worktree's environment, so no screenshots were taken. `harmo analyze` shows the change: in K. 281/i the top reading keeps the half cadence of m. 85 and no longer hears an IAC in m. 87, and in K. 570/ii it keeps the half cadence of m. 41 and no longer hears the IAC of m. 44.

**Status.** Form A is recommended for merging in round 28.

## A narrower `cadence.prolonged_tonic`

The third proposal was measured in round 28 on the branch `r28-prolonged-tonic`. The rule rejects a cadence when its dominant follows the root-position tonic, since I–V–I is then a neighboring dominant within a prolonged tonic. It exists to keep the detector from hearing a cadence inside a basic idea, and [cadence-accuracy.md](cadence-accuracy.md) records forms of other rules that failed when they let I–V–I through.

**What the sources say.** Caplin (2024, p. 24) calls I–V–I ambiguous between an incomplete cadential progression and a prolongation, and lets the formal context decide: at the end of a thematic unit, "in conjunction with an appropriately closing melodic configuration", it is likely heard as cadential; at the beginning of one, as prolongational. On p. 23 a root-position tonic "is normally prolonged from the very beginning of a thematic unit". The deceptive progression replaces the final tonic, most often by VI (p. 23), so the ambiguity of p. 24 concerns I–V–I only. Schultz et al. (2018, p. 69) take a phrase of a Bach chorale to end where the voices reach a fermata.

**What was at stake.** `probe-cadences --set tune`, on the top reading against `runs/round28/base4.json`, lists the labels that the rule rejects:
- **MPS:** 33 (24 PACs and 9 IACs);
- **BPS:** 27 (19 of them PACs);
- **TAVERN:** 67 phrase endings, 1 of them on the submediant;
- **Chorales:** 211 phrase endings, 10 of them on the submediant.

The chorales hold more than before the survey because round 28 began to read their final chords and second endings ([check-changes.md](../check-changes.md)).

**Forms.** Four forms were fixed before any count or bench, and combinations of the forms that passed were to follow.
- **sub:** an arrival on the root-position submediant is exempt, and makes a deceptive cadence (S46).
- **b4:** I–V–I is exempt when the arrival lies at least four bars after the last cadence heard by then, or after the first bar of the piece (S40). The cadences are those the reading hears before `cadence.restated_beginning` applies, kept as `cadence.goal_of_passage` keeps them when only they have been heard; the pass that first finds them applies the rule unchanged, so the exemption reads no cadence of its own making.
- **b4c:** b4, when the melody also closes on the tonic degree, after Caplin's "closing melodic configuration".
- **fermata:** I–V–I is exempt when a fermata ends within two quarter notes of the arrival.

**Counts.** The probe with each form against the probe without it, on the top reading:

| Form | Labels gained | Labels lost | False detections added |
| --- | --- | --- | --- |
| sub | 4 (3 chorales, 1 TAVERN) | 1 | 19 (chorales 17, MPS 1, TAVERN 1) |
| b4 | 112 (MPS 15, BPS 12, TAVERN 40, chorales 45) | 16 | 251 (MPS 66, BPS 43, TAVERN 126, chorales 16) |
| b4c | 91 (MPS 8, BPS 12, TAVERN 34, chorales 37) | 9 | 143 (MPS 30, BPS 33, TAVERN 75, chorales 5) |
| fermata | 112, all chorales | 2 | −13 (chorales −15, TAVERN 2) |

**Results.** Changes in F1 on `tune`, with 95% intervals. sub, b4 and b4c were measured against `runs/round28/base4.json`. The fermata form was measured against base4 and again, after `cadence.standing_on_dominant` was merged, against `runs/round28/base5.json`; the two differ by at most 0.01, and the table gives the second. The runs are in `runs/round28/prolonged-tonic/`.

| Corpus | Figure | fermata, top | fermata, now | sub, top | b4, top | b4c, top |
| --- | --- | --- | --- | --- | --- | --- |
| MPS | PAC | +0.00 | +0.00 | +0.00 | −1.45 [−2.89, +0.18] | −1.38 [−2.88, +0.26] |
| MPS | any type | +0.00 | +0.00 | −0.03 [−0.10, +0.00] | **−1.36 [−2.34, −0.31]** | −0.46 [−1.10, +0.28] |
| MPS | phrase endings | +0.00 | +0.00 | +0.00 | −0.37 [−1.37, +0.68] | +0.02 [−0.76, +0.91] |
| BPS | PAC | +0.00 | +0.00 | +0.00 | −2.99 [−11.16, +5.17] | −2.99 [−11.16, +5.17] |
| BPS | any type | +0.00 | +0.00 | +0.00 | −1.37 [−6.03, +3.07] | −0.14 [−3.26, +3.36] |
| BPS | phrase endings | +0.00 | +0.00 | +0.00 | +0.23 [−3.46, +3.73] | +0.52 [−2.04, +3.36] |
| Bach chorales | any type | **+4.59 [+3.65, +5.53]** | **+4.77 [+3.82, +5.74]** | −0.20 [−0.42, +0.01] | +1.34 [+0.73, +1.98] | +1.25 [+0.69, +1.78] |
| Bach chorales | phrase endings | −0.03 [−0.14, +0.09] | +0.46 [+0.26, +0.68] | +0.04 [+0.00, +0.18] | **−0.13 [−0.28, −0.01]** | **−0.09 [−0.18, −0.02]** |
| Bach chorales | phrase endings, fermatas not weighed | +4.16 [+3.31, +5.01] | +4.31 [+3.43, +5.17] | −0.00 [−0.10, +0.07] | +0.59 [+0.06, +1.13] | +0.64 [+0.21, +1.06] |
| TAVERN | any type | −0.05 [−0.12, +0.00] | −0.05 [−0.11, +0.00] | +0.05 [+0.00, +0.17] | −0.26 [−1.69, +1.71] | +0.55 [−1.00, +2.57] |
| TAVERN | phrase endings | +0.09 [+0.00, +0.30] | −0.07 [−0.23, +0.00] | +0.00 [−0.06, +0.07] | −0.37 [−1.59, +1.09] | +0.18 [−1.02, +1.77] |

With the fermata form, the F1 of the chorales' cadences of any type goes from 57.8 to 62.4 [60.3, 64.6] in the top reading and to 62.6 [60.4, 64.8] held at the moment. Every harmonic figure is identical to the base's.

**Why sub, b4 and b4c fail.**
- **sub** adds 17 false deceptive cadences in the chorales for 3 labels. In a chorale, i–V–VI is mostly a passing motion within a line.
- **b4** lowers MPS cadences of any type and the chorales' phrase endings. Four bars without a cadence do not show that a thematic unit is ending: most of what it adds are I–V–I alternations later in a theme or in a transition, and in BPS it adds 34 false PACs for 11 labels.
- **b4c** asks for the closing melody too, which removes the false IACs but not the false PACs, and still lowers the chorales' phrase endings in the top reading. Neither form can tell the end of a thematic unit from its middle, which is the distinction Caplin draws, from what has been heard alone.

**The fermata form passes the cadence checks** of [measures.md](../measures.md#keeping-a-change).
- **Accuracy:** the chorales' F1 of any type rises by 4.6 points in the top reading and 4.8 held at the moment, with intervals that exclude zero.
- **No corpus harmed:** no interval lies entirely below zero. The TAVERN figures that decline, −0.05 of any type and −0.07 of phrase endings held at the moment, have intervals that reach zero; they come from two PACs heard at fermatas in variation sets (K. 354, m. 263; K. 398, m. 85), whose labeled phrase endings lie two and six quarter notes away. The chorales' phrase endings in the top reading change by −0.03 [−0.14, +0.09], because the phrase reader already weighs the fermata.
- **Mechanism:** the probe shows the gain where the form was written for. In the chorales 112 phrase endings that the rule rejected are now cadences (95 PACs, 16 IACs and 1 HC), 2 labeled half cadences are lost, and false detections fall by 15: 11 more PACs, but 26 fewer half, imperfect and deceptive cadences near the fermatas. The chorales' labels that the rule still rejects fall from 211 to 73.

**Causality.** The fermata is part of the arrival's notation, and the form asks only that it end within two quarter notes of the arrival, the look-ahead that every judgment of an arrival already has. It reads the same fermatas as the phrase reader's `phrase.fermata`.

**Of the three places.** S40 (Op. 31 No. 3/i, m. 26) is not corrected; it needs the end of a thematic unit to be told from its middle, which b4 and b4c failed to do. S46 (chorale 241, m. 21) is not corrected, since sub was rejected. S47 (chorale 170, m. 1) is no longer rejected by `cadence.prolonged_tonic`, but falls within the first two bars of the piece, where `cadence.goal_of_passage` hears none.

**The viewer.** No Chromium binary was available in the worktree's environment, so no screenshots were taken.

**Status.** The fermata form is recommended for merging in round 28. sub, b4 and b4c are rejected.

## A half cadence on a dominant whose seventh is brief

The fourth proposal was measured in round 29 on the branch `r29-hc-brief-seventh`. It asked whether a dominant that the reading hears with a seventh, from its arrival or soon after, still makes a half cadence when the seventh is only a passing or ornamental note. Every form measured lowers the half cadences in MPS, so the proposal is rejected and the branch keeps only this record.

**What the sources say.** Caplin (2024, p. 102) asks that a half cadence's dominant be a root-position consonant triad, and notes (p. 102, n. 141) that the penultimate dominant of an authentic cadence "typically includes a dissonant seventh precisely to emphasize the harmony's need for tonic resolution". A seventh added after the arrival does not weaken the half cadence (p. 23, n. 70), and a "passing seventh" is "frequently found following the dominant triad of an HC" (p. 191); where the seventh is heard as passing, "the implied dominant triad on the downbeat would project a classical HC" (p. 437, n. 22). Kostka, Payne and Almén (2023, p. 219) say that where "the 7th of a chord occupies only a portion of the chord's duration", the chord may be labeled "either as a 7th chord or as a triad with an NCT", and that the seventh "originated in music as a downward-resolving suspension or descending passing tone".

**What was at stake.** `probe-cadences --set tune`, on the final reading before any change, lists 51 labeled half cadences in MPS that `cadence.half_arrival` rejects for a seventh (39 because the dominant is read with one as it arrives, 12 because it gains one within two quarter notes), and 9 in BPS. The notes under these 60 sonata labels show where the seventh actually sounds (`runs/round29/hc-brief-seventh/sevenths-at-missed-labels.txt`):
- **28** have no seventh at all in the two quarter notes after the arrival; the reading takes it from later in the bar. These are the dominants that gain a seventh after arriving, the case of Caplin's note 70, and the form of [cadence-accuracy.md](cadence-accuracy.md) that counted such a dominant as a triad was rejected for the false half cadences it added.
- **22** have a seventh that sounds and stops within the two quarter notes: in 12 it then stays away for two quarter notes, in 10 it returns, as in a figuration that passes through it on every beat.
- **3** have a seventh still sounding two quarter notes after the arrival, and **7** have no root-position dominant seventh at the label (an inverted dominant, or another chord).

So the brief seventh this proposal is about stands behind at most 22 of the labels, and 12 in the form that the seventh then stays away.

**Forms.** All are causal in the same way as `cadence.restated_beginning`: the seventh must stop within the two quarter notes heard after the arrival, and the time it is then heard to stay away runs two quarter notes from where it stops, or only as far as the moment is heard in the reading at the time. Three forms were fixed and counted with the probe, and counted again with their condition on the bass relaxed; after the places were looked at, three revised forms were fixed and benched. Nine forms were counted in all and three were benched.
- **The first three, counted only** (one as described, one asking that the seventh sound a quarter note at most, one only for a dominant read with its seventh as it arrives), asked that after the seventh stops (or from the arrival, where no seventh sounds) the bass stay on a member of the dominant triad for two quarter notes. The probe showed the bass condition failing on lower neighbors in the bass, such as G♯ under an A-major dominant (K. 284/i, m. 16), and on dominants whose seventh enters only after two quarter notes. With the bass relaxed to "not the tonic or the submediant", the form gained 12 labeled half cadences in MPS for 28 false ones, and 3 in BPS for 21.
- **A,** benched: the seventh sounds within the two quarter notes after the arrival, stops before their end and does not sound again for two quarter notes; the dominant is then judged as a triad by the rest of `cadence.half_arrival`. A dominant on which no seventh sounds in that time is left as before, since that is the rejected form.
- **B,** benched: A, and the bass reaches neither the tonic nor the submediant while the seventh stays away.
- **C,** benched: A, and the seventh sounds for no more than a quarter note in all.

**Counts.** The probe with each benched form against the probe without it, on the final reading:

| Form | MPS labels gained | MPS false half cadences added | BPS | TAVERN | Chorales |
| --- | --- | --- | --- | --- | --- |
| A | 7 HC, 6 PAC heard as HC, 2 EC | 49 (8 false IACs and PACs removed) | 1 HC gained, 15 false added | 6 endings gained, 44 false added | 51 endings gained, 17 false added |
| B | 1 HC, 2 EC | 20 | 1 gained, 11 false added | 3 gained, 29 false added | none gained, 4 false added |
| C | as A | 37 | 1 gained, 14 false added | as A, 39 false added | as A |

**Results.** Changes in F1 on `tune` against round 29's base (`runs/round29/base.json`), with 95% intervals; the runs are in `runs/round29/hc-brief-seventh/`. "Final" is the final reading, "at the time" the reading at the time.

| Corpus | Figure | A, final | A, at the time | B, final | B, at the time | C, final | C, at the time |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MPS | HC | −2.79 [−5.87, +0.06] | **−4.91 [−8.04, −1.21]** | **−1.52 [−3.05, −0.37]** | −2.52 [−5.33, +0.55] | −1.93 [−4.25, +0.55] | **−4.11 [−6.88, −0.67]** |
| MPS | any type | −0.41 [−1.61, +0.84] | −0.99 [−2.62, +0.82] | −0.45 [−0.99, +0.15] | −1.18 [−2.40, +0.06] | −0.02 [−0.93, +1.05] | −0.68 [−2.24, +1.07] |
| MPS | phrase endings | **−0.73 [−1.54, −0.03]** | −1.43 [−3.01, +0.23] | **−0.45 [−0.84, −0.09]** | **−1.21 [−2.10, −0.41]** | −0.42 [−0.98, +0.16] | −0.90 [−2.14, +0.48] |
| BPS | HC | −2.39 [−6.91, +1.82] | −0.52 [−6.89, +5.19] | −1.70 [−5.78, +2.22] | +0.19 [−5.59, +5.47] | −2.16 [−6.76, +2.00] | +0.37 [−5.16, +5.49] |
| BPS | any type | −1.32 [−2.78, +0.33] | −1.27 [−3.87, +1.55] | −1.00 [−2.41, +0.56] | −0.88 [−3.33, +1.82] | −1.21 [−2.76, +0.44] | −0.47 [−2.63, +2.20] |
| BPS | phrase endings | −0.20 [−1.13, +0.67] | −1.25 [−2.91, +0.15] | −0.04 [−0.80, +0.75] | −1.10 [−2.78, +0.28] | −0.20 [−1.13, +0.67] | −0.62 [−1.81, +0.45] |
| Bach chorales | any type | +1.40 [+0.86, +2.01] | +1.04 [+0.37, +1.72] | **−0.15 [−0.33, −0.02]** | **−0.22 [−0.43, −0.05]** | +1.40 [+0.86, +2.01] | +1.04 [+0.37, +1.72] |
| Bach chorales | phrase endings | **−0.11 [−0.25, −0.02]** | **−1.56 [−1.88, −1.24]** | +0.00 | **−0.11 [−0.21, −0.04]** | **−0.11 [−0.25, −0.02]** | **−1.56 [−1.88, −1.24]** |
| TAVERN | any type | −0.71 [−1.63, +0.04] | **−2.00 [−3.13, −0.98]** | **−0.55 [−1.13, −0.04]** | **−1.57 [−2.55, −0.73]** | −0.59 [−1.44, +0.11] | **−1.71 [−2.75, −0.82]** |
| TAVERN | phrase endings | −0.68 [−1.75, +0.08] | **−2.07 [−3.22, −1.06]** | −0.59 [−1.44, +0.04] | **−1.49 [−2.51, −0.62]** | −0.64 [−1.69, +0.15] | **−1.86 [−2.85, −0.96]** |

Bold marks a change whose interval excludes zero. Every harmonic figure is unchanged (`change vs previous` is +0.000 throughout), since the forms read the search's result and change nothing in it.

**The checks.** All three forms fail.
- **Accuracy:** the targeted figure, MPS half cadences, falls in every form and both readings; in A and C at the time, and in B in the final reading, the whole interval lies below zero. Recall rises (A: +2.0 [+0.3, +4.6] in the final reading) but precision falls further (A: −8.0 [−13.0, −3.6]).
- **No corpus harmed:** every form lowers some corpus's cadences of any type or phrase endings with an interval wholly below zero: TAVERN in the reading at the time in all three, MPS phrase endings in A and B, the chorales' phrase endings in all three.
- **Mechanism:** the labels gained are those written for (seven in MPS, listed under the viewer below), but they are few beside the false half cadences; A also hears a half cadence within a quarter note of 6 labeled PACs, which count as the wrong type.

**The viewer** (form A, screenshots in `runs/round29/hc-brief-seventh/shots/`; the score was not drawn for these pages, so the analysis is shown on a time axis).
- **S19 (B2, K. 570/ii, m. 2):** the dominant lasts one beat, with the seventh in a turn of the melody, and I6 on the next downbeat begins the consequent; both experts write V. Form A hears the seventh as brief, but `cadence.goal_of_passage` hears no cadence in the first two bars, so the place itself is not gained. The same music in mm. 9, 29 and 45 is gained, and these are three of the seven half cadences A gains in MPS (with K. 311/i, mm. 19 and 81, K. 332/i, m. 122, and K. 284/iii, m. 259). Here the grouping makes the half cadence: the dominant lasts a beat and does not hold.
- **Not gained (B1, K. 330/ii, m. 13):** a dominant triad that both experts write V, with V7 in the next bar. The seventh enters exactly two quarter notes after the arrival, so it is a seventh added after the arrival, Caplin's note 70, not a brief one.
- **False (B3, Op. 31 No. 3/i, m. 26):** I and V7 alternate a bar each within the theme; the seventh comes and goes in the figuration, and the form hears a half cadence on each V7 after a root-position tonic. The expert hears a prolonged tonic and a PAC in m. 27. The trace also says "neither resolved nor given a seventh", which is not what the rule heard.
- **False at the time (B4, K. 533/i, m. 81):** G7 is a pivot toward G major in a transition, not the end of a group. Form A hears a half cadence there in the reading at the time, and the final reading revises it away.
- **S33 (K. 279/i, m. 67) and S52 (K. 455, m. 147),** read from the survey's screenshots: in S33 the seventh returns in the bass figuration every half bar of a standing on the dominant, and the two experts disagree (main V, then V7; DT V7). In S52 the V7 lasts one beat and the tonic follows on the second, so the dominant does not hold.

**Why it fails.** A seventh that sounds at all, however briefly, is far more often the mark of a penultimate dominant than of a half cadence, as Caplin's note 141 says of the authentic cadence's dominant. Of the 64 half cadences that A adds in MPS, 7 match a half-cadence label, against 57% of the half cadences the final reading hears without it. What the label cases have and the false ones lack is the grouping after the dominant, a new phrase or a standing on the dominant, and the seventh's length does not show it. In the chorales, form A finds 51 labeled phrase endings on a dominant with a passing seventh under the fermata (the case of Kostka, Payne and Almén, p. 219), but in the reading at the time it adds half cadences that the phrase reader turns into false endings.

**Status.** Rejected in all forms. Two leads remain. In the chorales, a dominant with a passing seventh that ends under a fermata could be heard as a half cadence, since the fermata supplies the grouping; it would need to keep the phrase endings at the time from falling. The larger group of missed labels, 28 dominants whose seventh enters only after two quarter notes, is the case that `cadence.restated_beginning` and `cadence.standing_on_dominant` already approach through grouping: a half cadence on such a dominant could be heard by revision when a standing on the dominant or a restated beginning follows it.

## Late arrivals and fermatas inside a cadenza

Round 29 measured proposals 6 and 8 on the branch `r29-late-arrivals`, as two parts judged separately: tonics that arrive after the beat, which `cadence.arrival_meter` rejects, and fermatas inside a cadenza, which the phrase reader takes as phrase endings. Every form leaves the harmonic figures unchanged. The runs, probes and screenshots are in `runs/round29/late-arrivals/`, measured against `runs/round29/base.json`.

### What the sources say

- **Meter is a tendency, not a condition.** Caplin (2024, p. 130) finds that most classical cadences fall on a strong beat but that a cadence "may occur on a weak beat", the feminine cadence. Temperley (2001, p. 335) notes that in perfect cadences the V usually begins on a weaker beat than the I, "though not a necessary one".
- **Compound meter.** Caplin (2024, p. 130): a 4/4 bar is often heard as two bars of 2/4, so a cadence on its third beat is on a strong beat, and "a similar situation holds for 6/8 meter as a compounding of two 3/8 meters, thus allowing a cadential placement on the fourth eighth-note of a 6/8 bar". The detector already counts the middle of a 4/4 bar as strong, but not the middle of a 6/8 bar.
- **A dominant held over the bar line.** Caplin (2024, p. 132): where the penultimate dominant is syncopated over the bar line and the tonic arrives on the second beat, or where the bass reaches the tonic on the downbeat under suspensions, "the sense of cadential arrival occurs on the downbeat of the bar". Where the downbeat holds a dominant that the pre-dominant led to in the bar before, the cadence is genuinely weak.
- **A fermata.** Caplin (2024, p. 191) says a fermata over a dominant arrival "pulls it out of the ongoing stream of pulses that underly the meter", and makes the listener hear it as a genuine end. Schultz et al. (2018, p. 69) take a chorale's phrases to end at its fermatas.
- **The cadenza.** Caplin (2024, p. 164): the cadential six-four "announces the pianist's cadenza" and "links up, as notated, with the penultimate dominant of the PAC closing the cadenza". A fermata over that six-four, or inside the cadenza, comes before the cadence and ends nothing. On pp. 191–193 a fermata over a dominant seventh still marks a dominant arrival as an end, so a fermata over a dissonant chord is not in itself a sign of a cadenza.

### What was at stake

`probe-cadences --set tune` on the base, top reading. `cadence.arrival_meter` rejects these labels:
- **MPS:** 9 PACs, 2 IACs, 2 DCs and 18 HCs. Two of the PACs (K. 332/iii, mm. 13 and 160 in harmo's count) arrive on the second dotted quarter of a 6/8 bar; four (K. 330/ii) arrive on an eighth-note subdivision after a dominant on the beat.
- **BPS:** 2 IACs and 1 EC.
- **TAVERN:** 16 phrase endings.
- **Chorales:** 163 phrase endings, nearly all a root-position tonic on the second or fourth beat after its dominant on the first or third.

The error kind for part (a) is a labeled cadence that the probe shows rejected by `cadence.arrival_meter`. For part (b), the lone probe now lists every fermata, the chord under it and whether a phrase label lies there. On `tune`, in the top reading:
- **Piano music** has few fermatas: MPS 10 (5 at a labeled ending), BPS 19 in pieces with phrase labels (3 labeled), TAVERN 73 (27 labeled).
- **Over a six-four or a diminished seventh,** the reader ends a phrase at 17 unlabeled fermatas (BPS 8, MPS 2, TAVERN 6, chorales 1) and 6 labeled ones (MPS 1, TAVERN 1, chorales 4). S30 (K. 333/iii, m. 198, harmo's count) is one of the MPS pair, over viio7/V inside the written-out cadenza; S30's neighbor at m. 170, a fermata over the cadenza's six-four, carries a phrase label.
- **A cadence beside the fermata does not tell the two apart.** In the piano corpora most labeled fermatas have no detected cadence within a quarter note (MPS 4 of 5, TAVERN 19 of 27), and in the chorales 795 of the 1,701 labeled fermatas have none. A fermata weight that depends on an accompanying cadence would lose more labeled endings than false ones, so it was not measured.

### The forms

Fixed before benching, at most three per part, each measured alone against the base:
- **held** (part a): a tonic on a weaker beat than its dominant is allowed when the dominant's bass was reached before the last strong beat ahead of the tonic and the dominant sounds on that beat (Caplin, p. 132).
- **compound** (part a): the middle of a bar whose half is a dotted value, as in 6/8, counts as a strong beat, for every cadence type; the bar's length is read from the bar before, which the listener has heard (Caplin, p. 130).
- **fermata** (part a): a tonic or submediant on a weaker beat than its dominant is allowed when a fermata ends within two quarter notes of its arrival (Caplin, p. 191).
- **cadenza** (part b): `phrase.fermata` weighs nothing where the sonority under the fermata is a triad in second inversion (Caplin, p. 164).
- **cadenza + dim7** (part b): the same, and also over a diminished seventh chord.

### Results

Changes in F1 on `tune`, final reading ("top") and reading at the time ("now"), with 95% intervals; bold marks an interval entirely below zero.

| Corpus | Figure | held | compound | fermata |
| --- | --- | --- | --- | --- |
| MPS | PAC, top | −0.08 [−0.27, +0.00] | +0.38 [+0.00, +1.03] | +0.00 |
| MPS | any type, top | **−0.34 [−0.70, −0.07]** | +0.12 [−0.14, +0.61] | +0.00 |
| MPS | any type, now | **−0.23 [−0.51, −0.03]** | +0.19 [−0.14, +0.85] | +0.00 |
| MPS | phrase endings, top / now | −0.45 [−1.43, +0.09] / −0.01 | +0.09 / +0.14 | +0.00 / +0.00 |
| BPS | any type, top / now | +0.09 / +0.12 | +0.00 / +0.00 | +0.00 / +0.00 |
| BPS | phrase endings, top / now | +0.26 / +0.18 | +0.00 / +0.00 | +0.00 / +0.00 |
| TAVERN | any type, top | **−0.48 [−1.07, −0.07]** | −0.52 [−1.60, +0.00] | −0.03 [−0.09, +0.00] |
| TAVERN | any type, now | **−0.37 [−0.73, −0.08]** | −0.26 [−0.93, +0.07] | −0.03 [−0.08, +0.00] |
| TAVERN | phrase endings, top | **−0.68 [−1.27, −0.20]** | −0.45 [−1.74, +0.22] | +0.00 |
| TAVERN | phrase endings, now | **−0.62 [−1.07, −0.20]** | −0.16 [−0.58, +0.06] | +0.00 |
| Chorales | any type, top | +1.04 [+0.66, +1.47] | +0.00 | +1.72 [+1.22, +2.27] |
| Chorales | any type, now | +0.92 [+0.58, +1.30] | +0.00 | +1.63 [+1.16, +2.16] |
| Chorales | phrase endings, top / now | +0.00 / −0.02 [−0.07, +0.00] | +0.00 / +0.00 | +0.02 [−0.06, +0.14] / +0.23 [+0.08, +0.42] |
| Chorales | phrase endings, fermatas not weighed, top / now | +0.48 / +0.37 | +0.00 / +0.00 | +1.70 [+1.19, +2.22] / +1.46 [+1.03, +1.95] |

| Corpus | Figure | cadenza | cadenza + dim7 |
| --- | --- | --- | --- |
| MPS | phrase endings, top / now | −0.04 [−0.14, +0.00] / −0.07 [−0.24, +0.00] | the same |
| BPS | phrase endings, top / now | +0.48 [+0.00, +1.37] / +0.29 [+0.00, +0.87] | the same |
| TAVERN | phrase endings, top / now | +0.02 [+0.00, +0.07] / +0.06 [+0.00, +0.13] | +0.14 [+0.00, +0.40] / +0.11 [+0.02, +0.21] |
| Chorales | phrase endings, top | −0.10 [−0.26, +0.02] | −0.14 [−0.32, +0.01] |
| Chorales | phrase endings, now | **−0.09 [−0.19, −0.02]** | **−0.14 [−0.28, −0.05]** |

Cadences of any type do not change under the cadenza forms.

**held is rejected.** It fails the check that no corpus is harmed: cadences of any type fall in MPS and TAVERN, and TAVERN's phrase endings fall, each with an interval entirely below zero. The probe shows why. It gains 28 labels (25 chorale PACs, 1 BPS EC, 1 TAVERN ending, 1 chorale IAC) and loses 3, but adds 14 false authentic and deceptive cadences in MPS (5 false half cadences become 7 IACs, 5 DCs and 1 PAC) and 17 in TAVERN. In piano music a dominant restruck or held over the bar is as often an expanded dominant, followed by a weak-beat tonic that begins the next idea, as a delayed cadence. Caplin's criterion asks what the composer implied (p. 132), which the bass alone does not show.

**compound is rejected.** It gains the two 6/8 PACs of K. 332/iii, S13 among them, but MPS PAC changes by +0.38 [+0.00, +1.03], an interval that does not exclude zero, so it fails the accuracy check. The music it targets is rare in `tune`.

**fermata passes the cadence checks.**
- **Accuracy:** the chorales' cadences of any type, whose labels are the phrase endings at fermatas, rise from 62.4 to 64.1 F1 in the final reading (+1.72 [+1.22, +2.27]) and from 61.9 to 63.5 at the time (+1.63 [+1.16, +2.16]).
- **No corpus harmed:** no figure falls with an interval entirely below zero. TAVERN's cadences of any type change by −0.03 [−0.09, +0.00], from one false PAC (K. 25, m. 56 in harmo's count) two quarter notes from a labeled phrase ending.
- **Mechanism:** the probe gains 47 chorale labels and loses none; 45 of the 47 were rejected by `cadence.arrival_meter`, and the other two become IACs. False detections in the chorales change by +3 (6 more PACs and 1 more IAC, 2 fewer HCs and 2 fewer DCs), and in TAVERN by +1.

Of the 163 chorale labels the rule rejected, the fermata form recovers 47. Of the rest, 83 are tonics after a dominant on a stronger beat with no fermata ending within two quarter notes: 78 are the last chord of a piece, whose fermata ends with the music, so no later moment shows it ending. Another 22 are half cadences on a weak beat, which the form, written for authentic and deceptive arrivals, leaves to `cadence.half_arrival`'s own meter.

**cadenza and cadenza + dim7 are rejected.** Both fail the check that no corpus is harmed: the chorales' phrase endings at the time fall with intervals entirely below zero, from the four labeled chorale fermatas over a six-four or diminished seventh. Neither improves its targeted figure, the phrase endings of the piano corpora, with an interval that excludes zero: BPS's +0.48 [+0.00, +1.37] is the largest.

### The viewer

Screenshots before the change are in `runs/round29/late-arrivals/before/` (places in `places.json`); those with the fermata form are in `runs/round29/late-arrivals/after/`.
- **L01 (K. 332/i, m. 148 in the score):** the dominant is restruck as repeated chords through m. 147 into the downbeat of m. 148, and the tonic arrives on beat 2, as in S22. Caplin's syncopated dominant fits, but so does the expanded dominant of a closing section, and the held form could not tell them apart.
- **L02 (K. 332/iii, m. 161 in harmo's count):** V7 on the downbeat of a 6/8 bar, the tonic on its second dotted quarter. The compound form hears this PAC.
- **L04 (chorale 297, m. 2):** the soprano's fermata falls on beat 4 over the tonic after V7 on beat 3; the expert marks a phrase ending. With the fermata form the PAC passes `cadence.arrival_meter`, though `cadence.goal_of_passage` still leaves out a cadence in the first two bars.
- **L05 (chorale 145, m. 10, S48):** i64, V7 and a major tonic on the last beat of the piece. The final chord's fermata ends with the music, so the fermata form does not reach it, and it stays rejected.
- **L11 (chorale 2, the first phrase's end):** IV6, ii65, I64, V7 and I under the fermata, the tonic on a weaker beat than V7 in harmo's meter, which counts the bar as incomplete. With the fermata form the PAC is heard, matches the expert's phrase ending, and its trace names the fermata under `cadence.arrival_meter`.
- **L07 and L08 (K. 333/iii):** the fermata over the cadenza's six-four (m. 170 in harmo's count) carries DCML's phrase label, while the fermatas over viio7/V inside the cadenza (mm. 197–198) do not. The labels themselves treat the two alike, which leaves a rule based on the chord under a fermata little to gain.
- **L09 and L10 (Op. 2 No. 3/i, m. 232; Op. 31 No. 2/i, m. 97):** the reader ends a phrase at a fermata over I64 before a cadenza; the expert's ending follows at the IAC after it. These are the places the cadenza form corrects.

**Causality.** The fermata form reads the fermata as `cadence.prolonged_tonic`'s fermata exemption does: it must end within two quarter notes of the arrival, the look-ahead that every judgment of an arrival already has. The prefix-invariance test passes on `tune`.

**Status.** The fermata form is recommended for merging in round 29. held, compound, cadenza and cadenza + dim7 are rejected.

## Authentic cadences in single lines

Round 26 found that authentic cadences whose arrival lies in a single-line stretch, where one pitch class sounds at a time and `probe-cadences --lone` names the texture "single line", match a label less often than others ([cadence-accuracy.md](cadence-accuracy.md#round-26-cadences-and-phrase-endings-on-lone-notes)). Round 29 read them in the viewer, counted them by kind, and measured three forms of a rule on branch `r29-single-line`. One form, `cadence.lone_arrival`, passes the cadence checks.

**What was at stake.** On `tune`, in the final reading of round 29's base (`runs/round29/base.json`), 53 of the 87 PACs on a single line match a label in MPS, BPS and TAVERN (61%), against 606 of 837 elsewhere (72%). In MPS alone it is 25 of 41. In the reading at the time, 52 of 92 match (57%).

**What the 34 that match no label are.** All 34 were read beside the experts' labels, 21 of them in the viewer (`runs/round29/single-line/shots/`, named `u-PIECE-mMEASURE.png`) and the other 13 from the probe's chords and nearest labels. No label was judged wrong.

| Kind | MPS | TAVERN and BPS | What happens |
|---|---:|---:|---|
| The expert ends the phrase on the dominant | 8 | 5 | The dominant triad ends a phrase, in 5 MPS places with a labeled half cadence on it. The lone tonic after it begins the next phrase or leads into it, as in K. 280/iii, mm. 8–9 and 115–116, K. 310/ii, mm. 67–68, K. 533/ii, mm. 90–91, and the recapitulation of K. 533/i, m. 147. |
| A V–I inside a phrase | 5 | 8 | An arpeggiated tonic whose fifth is read as the dominant (K. 570/i, three times), a sequence (K. 279/iii, m. 65), a codetta after a cadence (K. 311/iii, m. 83), and in the variations a dominant between tonics or hands that alternate. |
| The cadence comes earlier or later | 1 | 3 | In K. 284/iii, m. 196 the expert's PAC is in A three quarter notes before, and the lone run after it leads back to D. |
| The expert reads another key | 0 | 2 | |
| The expert reads an evaded cadence | 2 | 0 | K. 310/ii, mm. 77 and 80: a lone bass tonic, after which the cadential idea starts again. |

The first kind is the largest, and the viewer shows what sets it apart: in every place the dominant is a triad, and the tonic after it is a lone melody or a lone line running into the next phrase. Of the 6 labeled PACs that a lone voice completes, 5 follow a dominant seventh, as in K. 457/i, m. 118 and Beethoven's WoO 68, m. 153 (`runs/round29/single-line/shots/T-k457-1-m117.png`, `T-woo-68-m152.png`).

**What the sources say.**
- Caplin (*Cadence*, pp. 114–115): a PAC "with only a single voice being expressed" is possible, but "that voice would need to be a bass, otherwise, we would not be able [to] differentiate a prolongational situation from a cadential one". `cadence.half_arrival` already applies this to the dominant of a half cadence (round 26).
- Caplin (p. 139) notes "the tendency for monophonic passages to express the local sense of initiation", and asks that a cadence on a lone pitch have its harmonic and melodic content "present or clearly implied".
- Caplin (p. 102): the dominant of a half cadence is a root-position triad, heard as the final event of a group, while the penultimate dominant of an authentic cadence typically has a seventh.
- Kostka, Payne and Almén (p. 213): the harmonies implied by an unaccompanied melody allow more than one interpretation. Burstein and Straus (p. 125) read an arpeggiation as the chord it outlines, which the chord layer already does; it is the second kind, where the chord layer reads a dominant in an arpeggiated tonic, and no detector rule addresses it.

**Forms, fixed before benching.** A chord "sounds as a single voice" when at most one note sounds at a time from its onset for the two quarter notes the listener hears ahead, the test that `cadence.half_arrival` already uses.
- **F1:** a tonic or submediant that sounds as a single voice completes no authentic or deceptive cadence. The dominant before it no longer counts as resolved by it, so it may make a half cadence.
- **F2:** a dominant that sounds as a single voice makes no authentic or deceptive cadence, as `cadence.half_arrival` holds for half cadences.
- **F3:** F1, only after a dominant triad. This form was added after the viewer showed K. 457/i, m. 118 and before any result was read.

F1 and F2 together were also benched. A first run of every form read the lone voice only as far as the reading had heard, which in the detector's first pass is nothing beyond the onset, and so it also removed cadences whose other voices enter a moment after the arrival (K. 457/i, m. 178). That was an error in the implementation, and every form was rerun with the test as `cadence.half_arrival` applies it. The runs are in `runs/round29/single-line/`, `g1` to `g4` (F1, F2, F1 with F2, F3), and `lone-arrival` for the rule as committed, whose figures are identical to `g4`.

**Results.** Changes in F1 against `runs/round29/base.json`, with 95% intervals. Every harmonic figure is unchanged (all changes are zero). BPS, where only figures at the time change, rises by at most 0.21 in any form, and no chorale figure changes.

| Corpus | Figure | F1 | F2 | F1 with F2 | F3 (kept) |
|---|---|---|---|---|---|
| MPS | PAC, final | +0.524 [−0.067, +1.205] | +0.123 [−0.538, +0.808] | +0.652 [−0.260, +1.593] | **+0.502 [+0.081, +1.092]** |
| MPS | PAC, at the time | +0.507 [−0.788, +1.456] | −0.209 [−0.712, +0.177] | +0.296 [−1.041, +1.361] | +0.481 [−0.495, +1.335] |
| MPS | HC, final | +1.128 [+0.213, +2.375] | −0.082 [−0.264, +0.000] | +1.046 [+0.054, +2.297] | +1.128 [+0.213, +2.375] |
| MPS | HC, at the time | +1.603 [+0.235, +3.194] | −0.074 [−0.239, +0.000] | +1.528 [+0.150, +3.074] | +1.603 [+0.235, +3.194] |
| MPS | any type, final | +0.476 [+0.021, +1.077] | +0.221 [−0.195, +0.689] | +0.668 [+0.006, +1.373] | +0.414 [+0.034, +0.973] |
| MPS | any type, at the time | +0.694 [−0.300, +1.550] | +0.013 [−0.359, +0.417] | +0.678 [−0.375, +1.559] | +0.670 [−0.142, +1.466] |
| MPS | phrase endings, final | +0.813 [+0.190, +1.577] | +0.193 [−0.255, +0.630] | +1.009 [+0.256, +1.869] | +0.827 [+0.220, +1.594] |
| MPS | phrase endings, at the time | +0.548 [−0.150, +1.197] | −0.118 [−0.420, +0.078] | +0.404 [−0.346, +1.117] | +0.567 [+0.027, +1.160] |
| TAVERN | any type, final | **−0.347 [−0.771, −0.002]** | −0.165 [−0.448, +0.030] | **−0.354 [−0.778, −0.003]** | −0.054 [−0.303, +0.139] |
| TAVERN | any type, at the time | −0.166 [−1.012, +0.455] | −0.172 [−0.463, +0.097] | −0.283 [−1.172, +0.394] | +0.160 [−0.528, +0.624] |
| TAVERN | phrase endings, final | **−0.355 [−0.727, −0.068]** | +0.001 [−0.352, +0.341] | −0.260 [−0.722, +0.153] | −0.118 [−0.380, +0.042] |
| TAVERN | phrase endings, at the time | −0.162 [−0.871, +0.390] | −0.013 [−0.307, +0.234] | −0.197 [−1.172, +0.416] | +0.140 [−0.475, +0.549] |

**The checks.**
- **F3 passes.** Accuracy: the MPS PAC F1 of the final reading rises by 0.50 [+0.08, +1.09]; at the time its interval reaches below zero. No corpus harmed: no F1 of any type or of phrase endings has an interval wholly below zero. Mechanism: comparing `probe-cadences --lone` before and after, every authentic cadence removed in the final reading of a labeled corpus is one whose arrival is a lone voice after a dominant triad: 6 unmatched PACs and 2 IACs on labeled half cadences in MPS (K. 282/ii, m. 19, K. 333/iii, m. 90), and 3 unmatched and 1 matched PAC in TAVERN (WoO 80, m. 150). The cadences added are 5 half cadences on the dominant before, all matching MPS labels, and 2 unmatched half cadences in K. 25. The PACs on a single line now match 52 of 78 times (67%) in the final reading and 50 of 76 (66%) at the time, against 61% and 57% before; in MPS, 25 of 35.
- **F1 fails** on TAVERN: its F1 of any type and of phrase endings fall in the final reading, with intervals wholly below zero. It also removes the PACs that a lone melody completes after a dominant seventh, such as K. 457/i, m. 118.
- **F2 fails** on accuracy: no figure rises with an interval that excludes zero. Most lone dominants in these corpora are completed by a chordal tonic, and their cadences match labels as often as others do.
- **F1 with F2** fails on TAVERN, as F1 does.

**The rule.** `cadence.lone_arrival` (in `src/cadence/rules.rs`) rejects an authentic or deceptive arrival that sounds as a single voice after a dominant triad, and lets the dominant make a half cadence, with the lone chord as the one that begins the next phrase. The traces name it in both places. It reads only the two quarter notes after the arrival that the listener hears ahead, as `cadence.half_arrival` does, and the prefix-invariance test passes on `tune`.

**The viewer.** In K. 280/iii the PAC at m. 9 has become the expert's half cadence at m. 8, and the phrase ending moves with it ([before](../../runs/round29/single-line/shots/before-k280-3-m9.png), [after](../../runs/round29/single-line/shots/after-k280-3-m9.png); runs/ is not in git).

**Left for later.** The second kind, a dominant read inside an arpeggiated tonic or a sequence in a lone line, is a chord-layer reading (Burstein and Straus, p. 125); the detector cannot tell it apart without the formal context that Caplin asks for. In K. 310/ii, mm. 67–68, where the expert hears a half cadence, the PAC stays, since the other hand enters within two quarter notes of the lone bass.

## Melodic closure read from the melody

The fifth proposal was measured in round 29 on the branch `r29-melodic-closure`. `cadence.melodic_closure` tells a PAC from an IAC by the highest note sounding at the arrival. Where the melody rests on the tonic's downbeat and enters a moment later, the highest note is an accompaniment note, and an arrival whose melody closes on the tonic degree is heard as an IAC (S15).

**What the sources say.** Kostka, Payne and Almén (2023, p. 145) define the PAC by "1̂ in the melody over the I chord", and Caplin (2024, p. 13) by "the tonic scale degree in the upper voice". Caplin also reads the melody apart from the notes above it: in Op. 31 No. 1/ii (p. 92) he hears "the actual melodic line moving to A♭, in an inner part, to effect a normal PAC", with the notes "lying above this melodic closure" as accompanimental voices. Melodic closure may come "somewhat after the final cadential harmony appears" (p. 31), which the rule already allows within what the listener hears ahead.

**The melody.** The detector now reads the melody as the phrase reader does: the first voice of the first part, as the MusicXML numbers its voices (a chorale's soprano, a pianist's right hand, a quartet's first violin). Each sounding note of a slice records whether it belongs to that voice.

**What was at stake.** `probe-cadences --set tune` on the final reading, before the change:
- **MPS:** 13 of 464 labeled PACs are heard as IACs, and 2 of 62 labeled IACs as PACs; there are 118 false IACs and 79 false PACs. Of the 118 false IACs, 16 lie within a quarter note of another label (10 of them HCs) and 88 more than eight quarter notes from any label.
- **BPS:** 4 of 108 labeled PACs heard as IACs, 1 of 65 IACs as a PAC; 23 false IACs and 17 false PACs.
- **Chorales and TAVERN** have untyped phrase-ending labels, so the type of a cadence there changes only false detections of each type, not any-type or phrase-ending figures.

Of the 13 MPS PACs heard as IACs, the melody voice shows:
- **6 where the melody rests** on the tonic's onset and enters on 1̂ within half a beat (K. 280/iii mm. 72 and 184, K. 283/i mm. 38 and 106, K. 333/i mm. 46 and 143). These are the places the target names.
- **6 where the melody is a broken chord** (K. 280/i mm. 12 and 94; K. 533/i mm. 95, 97, 233, 235): the right hand alone plays an arpeggio whose first note is 3̂ or 5̂ and whose upper line moves to 1̂. This is a compound melody, which neither the highest note nor the melody voice's first note reads.
- **1 where the melody arrives on 3̂** and arpeggiates up to 1̂ (K. 330/iii m. 54).
The 4 BPS places are a held 3̂ (Op. 10 No. 1/i m. 214) and three in Op. 49 No. 2/i where the melody arrives on 5̂ and runs down the scale to 1̂ two beats later; none has the melody resting.

**Forms.** Two forms were fixed before any bench:
- **M1:** the melody voice decides throughout. Its first pitch over the arrival, held or attacked, or its first entry within what the listener hears ahead where it rests, is read as the highest note was. Where the melody voice sounds nothing in that span, the highest note decides as before.
- **M2:** the highest note decides as before, except where the melody voice rests at the arrival's onset and enters within what the listener hears ahead; then the melody decides.

The probe with each form against the probe without it, on the final reading:

| Form | Labels gained | Labels lost | Other changes |
| --- | --- | --- | --- |
| M1 | MPS: 6 PACs from IAC, 1 PAC from none (K. 331/ii m. 98) | MPS: 1 PAC to IAC (K. 309/ii m. 75), 1 IAC to PAC (K. 533/iii m. 139), 1 PAC to none (K. 331/ii m. 99); 1 IAC heard as a PAC is now missed (K. 331/ii m. 97) | MPS: 15 false PACs become false IACs; 2 labeled HCs heard as PACs are heard as IACs. TAVERN: 4 phrase endings and about 20 false detections change type, in both directions |
| M2 | MPS: 6 PACs from IAC | MPS: 1 PAC to IAC (K. 309/ii m. 75) | MPS: the same 15 false PACs and 2 HCs as M1. TAVERN: 4 phrase endings and 14 false detections change type, 10 of these from PAC to IAC |

BPS and the chorales change in neither form: in a chorale the soprano is the melody voice and almost always the highest note, and no BPS arrival at stake has a resting melody.

**Results.** Changes in F1 on `tune` against `runs/round29/base.json`, with 95% intervals; the runs are in `runs/round29/melodic-closure/`. Every figure not listed changes by 0.000, and every harmonic figure is unchanged.

| Figure | M1 | M2 |
| --- | --- | --- |
| MPS PAC, final reading | +2.179 [+0.948, +3.548] | **+2.092 [+0.861, +3.358]** |
| MPS PAC, at the time | +2.309 [+1.094, +3.616] | **+2.130 [+0.913, +3.427]** |
| MPS IAC, final reading | −1.820 [−3.723, −0.237] | −1.085 [−2.296, +0.094] |
| MPS IAC, at the time | −1.174 [−3.137, +1.087] | −1.000 [−2.148, +0.114] |
| MPS any type, final reading | −0.072 [−0.234, +0.000] | 0.000 |
| MPS phrase endings, final reading | −0.071 [−0.234, +0.000] | 0.000 |
| TAVERN any type, at the time | +0.025 [+0.000, +0.076] | +0.025 [+0.000, +0.076] |
| TAVERN phrase endings, at the time | +0.021 [+0.000, +0.065] | +0.021 [+0.000, +0.065] |

BPS and the chorales: 0.000 in every figure for both forms.

**Where the gain comes from.** In M2 the PAC recall gain is the 6 labels (+1.078 points, interval [−0.209, +2.748]); the larger share of the F1 gain is precision (+3.434 [+1.656, +5.221]), from the 15 false PACs and the 2 PACs on labeled HCs that are now heard as IACs. Counted from the probe, the 6 labels alone would raise MPS PAC F1 by about 0.7 points and the false PACs that change type by about 1.4. Both come from the same reading: an arrival where the melody rests, typed by the note the melody enters on. They are different kinds of error in `probe-cadences` (a PAC heard as an IAC; a false PAC), so on the letter of the mechanism check most of the gain lies outside the targeted kind. The false PACs were not fixed by the change, only retyped, and each now counts against IAC precision instead, which is why MPS IAC F1 falls.

**What the IACs show.** The melody reading does not explain the low IAC precision. Of the 118 false MPS IACs, 88 lie more than eight quarter notes from any label, and neither form removes any of them; M2 adds 15. The screenshots of the retyped false PACs show the same thing as the survey's grouping errors: at K. 279/iii m. 91 the bass sounds the tonic alone after a dominant that the expert labels a half cadence, and the right hand enters forte on the next eighth with a new phrase. The melody enters on 5̂, so M2 hears an IAC where the base heard a PAC, but neither is a cadence. A melody that rests at the tonic and then begins a new figure may be evidence that the tonic begins something, which is a question for the grouping rules, not for `cadence.melodic_closure`.

**The viewer.** Screenshots before the change are in `runs/round29/melodic-closure/shots-before/` (A01–A17, the PACs heard as IACs in MPS and BPS; B01–B24, the places whose type the forms change), and after it, for six places, in `shots-after/`.
- **The six gains are right.** At K. 283/i m. 38 (A05) the right hand's descending run ends on the downbeat of m. 37, rests for an eighth at m. 38 and enters piano on D5 over the left hand's D and F♯; the melody a listener follows is that right hand, and its closure is on 1̂. K. 280/iii mm. 72 and 184 and K. 333/i mm. 46 and 143 are the same: an eighth or sixteenth rest, then the tonic.
- **The one loss is notation.** At K. 309/ii m. 75 (B24) the right hand's turn G–F–G resolves to F4 on the downbeat in a second voice of the right hand, and the first voice enters a sixteenth later with a chromatic descent from C5. The listener hears the melody close on F; the first voice of the part does not carry it at that moment.
- **The unrepaired places are not rests.** Six of the remaining seven MPS places are broken-chord melodies (K. 280/i, K. 533/i), whose upper line reaches 1̂ while the first note of the figure is 3̂ or 5̂, and the BPS places reach 1̂ by a descending scale after arriving on 5̂ or holding 3̂. Neither form addresses them.

**Verdicts by the cadence checks** of [measures.md](../measures.md#keeping-a-change):
- **Accuracy:** MPS PAC F1 rises with an interval excluding zero in both forms, in the final reading and at the time.
- **No corpus harmed:** in M2 no any-type or phrase-ending F1 changes except TAVERN at the time, which rises. In M1 MPS any type and phrase endings fall by 0.07 with intervals that reach zero, so M1 also passes, but its IAC F1 falls with an interval entirely below zero.
- **Mechanism:** the probe shows the 6 targeted labels gained and 1 lost, as written down before the bench; the larger part of the F1 gain is retyped false PACs, as described above. This is a judgment for the coordinator: the gain is real and comes from the rule as designed, but not mostly from the error kind named.
- **Causality:** the melody is read within the same span as before, the arrival's segment up to two quarter notes; `HARMO_PREFIX_SET=tune cargo test --release --test prefix_invariance_test` passes.

**Status.** M2 is merged in round 29. The coordinators counted the retyped false PACs under the mechanism, since they come from the same reading of the melody as the six labels gained. M1 is rejected: it hears more of the broken-chord and notation cases wrongly (K. 533/iii, K. 331/ii) and lowers MPS IAC F1 with an interval below zero, for a PAC gain within M2's interval.

## Phrase endings at second endings

Round 28 began to read DCML's labels in first and second endings ([check-changes.md](../check-changes.md)). That added labels on the second endings of eight MPS movements, and the detector and the phrase reader missed every one of them. This round 29 change was built on the branch `r29-second-endings`. The detector's part lives in `src/cadence/repeats.rs` and the reader's in `src/phrase/repeats.rs`, with the rule texts and citations in `src/cadence/rules.rs` and `src/phrase/rules.rs`.

**How the score is read.** The engine reads a repeat as written and does not play it out: the second ending follows the first ending directly, and the repeated music is heard once. The scores mark their endings (MusicXML's `<ending>`), and the reader now records where each later ending begins and where its first ending began. Nothing else in the engine reads this.

**What was at stake.** The error kinds are missed PACs and missed phrase endings at a later ending, counted with `harmo probe-cadences --set tune` on round29's head (`runs/round29/base.json`).
- **MPS:** 8 movements write 11 later endings, which carry 11 PAC labels and 10 phrase-ending labels. The final reading matched none of them.
- **BPS:** the BPS scores write no endings, so the labels of both endings fall on one bar and count once. Nothing is at stake there.
- **Unlabeled corpora:** 15 Beethoven quartet movements (25 later endings) and 15 songs write endings. Their cadences and phrases are not measured.
- **First endings:** they carry the same 11 PAC and 10 phrase-ending labels. The final reading matched 8 PACs and 7 phrase endings there. It misses the other three places for reasons that have nothing to do with the repeat, and the second endings of those places fail the same way:
  - In K. 310/iii, m. 173, and K. 570/ii, m. 24, harmo reads the dominant with its seventh in the bass (V2), where the expert reads V.
  - In K. 533/iii, m. 116, the arrival is labeled on the downbeat, where the tonic bass enters under a 9–8 and 4–3 suspension. harmo reads that chord as ii and hears the arrival two quarter notes later, outside the tolerance.

**What the viewer showed.** Screenshots of 13 places, before and after, are in `runs/round29/second-endings/before/` and `after/`. Verovio could not be loaded, so they show the lanes on a plain time axis. They and the probe show three reasons why the second endings were missed:
- **No chord begins at the later ending.** In K. 283/ii, X1 and X2, K. 331/ii, X1 and K. 331/iii, X9, the first ending opens on the tonic and the second ending opens on the same tonic. The reading holds one chord across both, so nothing arrives where the second ending begins (`cadence.authentic_arrival`: no segment begins there).
- **The first ending's cadence counts as the one before.** In K. 331/i, X1 and X2, each ending repeats I64–V7–I. The second ending's cadence was heard at the time, then dropped by `cadence.goal_of_passage` because it came one bar after the first ending's.
- **The chord before is the first ending's last chord.** In K. 333/ii, X1, the first ending leads back through V2–I6–vii°6, so the second ending's suspended tonic (ii2 over E♭, resolving to I) follows a vii°6 rather than the V7 of m. 80. In K. 331/i, X3, the second ending's V7–I follows the first ending's tonic and is rejected as a prolonged tonic (`cadence.prolonged_tonic`).

The phrase reader then added its own reason. A phrase ending at the second ending would close a phrase one bar long, or one quarter note long in K. 331/iii, which `phrase.length` penalizes. Where the detector did hear the second ending's cadence, the reader dropped either it or the first ending's.

**The cause is the order in which the music is heard, not the labels.** Every label sits on the chord that the score has there, with suspensions over the tonic bass where DCML writes them (K. 331/i, K. 333/ii, K. 533/iii), so no label was corrected. In performance a second ending follows the repeated music in place of the first ending, which leads back to the repeat (Kostka, Payne and Almén 2023, p. 408). A listener at the second ending has just heard the music that led into the first ending, and the second ending closes the phrase that the first ending closed. Repetition does not change the formal analysis (p. 331).

**The rules.**
- **`cadence.later_ending`.** At a later ending the detector reads the chords heard before the first ending as the chords before it. A chord that the reading holds from the first ending into the later one therefore arrives anew where the later ending begins, as the first ending's chord arrived after the same music (Caplin 2024, p. 31: the arrival is where the final harmony first appears). `cadence.goal_of_passage` counts the bars and the cadences before a later ending without its first ending. A cadence that a later ending's cadence replaces stays when a cadence of the first ending came after it, since it was heard as a goal before the repeat. The trace of a cadence that reads across a first ending names the rule.
- **`phrase.later_ending`.** A phrase that ends in or after a later ending begins after the last ending heard before it, which is never one inside the first ending. Its length and its place in the bar are measured as heard, without the first ending (Temperley 2001, pp. 69–70). The first ending's own endings are read as they were heard just before the later ending began, and the final reading keeps them beside the later ending's.

**Causality.** Both rules read only what has been heard by the moment they judge. At a later ending, the first ending and the music before it have already sounded, and the later ending is known to replace the first only once it has begun. Until then the first ending is read as before. The prefix test cuts the score's list of later endings with its notes.

**Forms.** Two forms were fixed before any bench, and each was measured once.
- **A:** `cadence.later_ending` alone.
- **B:** form A with `phrase.later_ending`.

The first run of B judged an ending inside a first ending at the moment the later ending began, when the first ending is already replaced. That let an ending two quarter notes after the first ending's cadence win at the time in K. 283/ii. Such an ending is now judged just before the later ending begins, as the rule intends, and B was measured again. The table gives that run.

**Results.** Changes in F1 on `tune` against `runs/round29/base.json`, with 95% intervals, for the final reading and the reading at the time. The runs are `runs/round29/second-endings/1796756652-se-A.json` and `1796757601-se-B2.json`.

| Corpus | Figure | A, final | A, at the time | B, final | B, at the time |
| --- | --- | --- | --- | --- | --- |
| MPS | PAC | **+1.021 [+0.276, +2.100]** | +0.440 [+0.000, +0.967] | **+1.021 [+0.276, +2.100]** | +0.440 [+0.000, +0.967] |
| MPS | any type | **+0.501 [+0.133, +1.031]** | +0.221 [+0.000, +0.503] | **+0.501 [+0.133, +1.031]** | +0.221 [+0.000, +0.503] |
| MPS | phrase endings | +0.212 [+0.000, +0.564] | +0.144 [+0.000, +0.369] | **+0.479 [+0.106, +0.964]** | **+0.241 [+0.026, +0.524]** |
| BPS, chorales, TAVERN | any type and phrase endings | +0.000 | +0.000 | +0.000 | +0.000 |

With form B, the F1 of MPS phrase endings in the final reading goes from 55.9 to 56.4 [53.3, 59.5], and the F1 of MPS PACs from 72.3 to 73.3 [68.7, 77.9]. Every harmonic figure of every set is identical to the base's.

**Mechanism.** The probe, before and after form B, on `tune`:
- **Gained in MPS, all on later endings:** 7 PAC labels in the final reading (K. 283/ii twice, K. 331/i X1 and X2, K. 331/ii, K. 331/iii, K. 333/ii), and 6 phrase-ending labels (all of these but K. 331/ii, which has no phrase label there). At the time, 3 PACs and 3 phrase endings are gained. K. 331/i's second-ending cadences were heard at the time already, before `cadence.goal_of_passage` dropped them.
- **Lost in MPS:** no label, and no false detection is added in the final reading.
- **At the time:** 3 false phrase endings are added just after later endings (K. 283/ii at 58; K. 331/iii at 206 and 208). 4 are removed (K. 283/ii at 62, K. 331/i at 415, K. 331/iii at 220 and 222).
- **Final reading:** 2 false phrase endings in K. 533/iii (at 430 and 482) are removed, because the division before the second ending no longer runs through the first ending.
- **Unlabeled corpora:** every new cadence lies at the start of a later ending, most of them where the first ending also has one.

Form A alone gains the cadences, but the reader then keeps only one ending of each pair. In K. 331/i it loses the first ending's matched ending at m. 108, and in K. 331/iii it trades the first ending's for the second's. So the phrase-ending gain of A does not show.

**Form B passes the cadence checks** of [measures.md](../measures.md#keeping-a-change).
- **Accuracy:** the targeted figure, MPS phrase endings, rises in both readings with intervals that exclude zero. MPS PACs rise in the final reading.
- **No corpus harmed:** no figure of any corpus falls. Every change outside MPS is zero.
- **Mechanism:** the whole gain comes from the targeted places, the labels on later endings.

**Form A is rejected** in favor of B. It is B without the reader's part, and its phrase-ending interval reaches zero.

**What is left.** Three of the eleven second-ending PACs and four of the ten phrase endings are still missed:
- K. 310/iii, K. 533/iii and K. 570/ii are missed at both endings, for the reasons given above.
- K. 331/i, X3: the search reads the I64 at the start of the second ending as the tonic held over from the first ending. It hears no six-four, and the V7–I that follows is then rejected as a prolonged tonic.

The harmonic search reads the repeat as written, so a chord that it holds across the two endings can be read wrongly as well as heard late. Letting the search hear a later ending after the music before its first ending would apply the same model there. It would change the harmonic figures and would need the full checks.

**Status.** Form B is recommended for merging in round 29.

## Deceptive cadences through an applied chord of vi, and evaded cadences

Round 29 took up proposal 7. The deceptive and the evaded cadence were treated as separate forms and judged separately, on the F1 of DC and of EC, by the cadence checks of [Keeping a change](../measures.md#keeping-a-change). All three forms benched were rejected, and the detector stays as it was.

### What the sources say

- **A deceptive cadence may pass through an applied chord of vi.** Caplin (2024, p. 153) defines the deceptive cadential progression as an authentic one whose stage-4 tonic is replaced, most often by VI, now and then by VII6/V or I6. On p. 154: "If the passing tone ♯5 connects the primary bass pitches of stages 3 and 4, then it normally supports a secondary dominant of the submediant (V65/VI or VII7/VI)", which "may follow the cadential dominant proper" or "occur directly after the six-four embellishment of the dominant, thus substituting for the dominant proper". In minor the passing ♯5 is not available (p. 154). So V–viio7/vi–vi and I64–viio7/vi–vi are both deceptive cadences in Caplin's sense, and the arrival needs no root-position V directly before it. A deceptive cadence must also group backward and end its unit (p. 152); a deceptive resolution in a sequence or at the end of a basic idea is no cadence (p. 157).
- **An evaded cadence is a matter of grouping.** An expected authentic cadence is evaded when stage 4 "fails to materialize and in its place appears an event … that groups forward as the start of a new phrase or idea" (p. 169). Its most common initiating harmony is I6, and "the use of a passing 4, supporting V42 in stage 3b, already signals a possible evasion" (p. 170). But V(64 42)–I6 also makes a deceptive cadence when the I6 groups backward (pp. 154, 171): "the difference between the two situations depends entirely on the grouping structure", which Caplin reads from a change of texture and a melodic leap up to 5 (pp. 171, 174). The "one more time" repetition that usually follows (p. 169; pp. 176–177) is heard only after the evasion, and for an evaded cadence on a root-position tonic it is "essential" to hearing one at all (p. 177), which is why S25 and S26 were not retried. The label goes where the final tonic was expected (p. 170). An evaded cadence brings no arrival (p. 175), so it should not keep the cadence that follows within two bars from being heard.
- **Whether the detector should name it.** The detector can name the harmonic form that signals an evasion (six-four, V42, I6) when the I6 arrives, which needs nothing heard later. What decides between an evaded cadence, a deceptive one and none is grouping, which the detector does not read. DCML's annotators write EC at every place in `tune` where the final reading has that form and a label (five), and never DC.

### What was at stake, counted before benching

`harmo probe-cadences --set tune`, run with each form and compared with the run without it, in the final reading:
- **Deceptive cadences.** MPS and BPS have 37 deceptive-cadence labels on `tune` (34 in MPS); the final reading matches 11 and misses 26. The expert writes an applied chord of vi before vi at 13 of the 26, but the final reading reads one at only 2 of them (K. 283/iii m. 151, V7–V65/vi–vi; K. 533/ii m. 116, I64–viio7/vi–vi). At the others it misreads the diminished seventh (as iio or ii64) or merges it into the dominant, and another rule rejects the cadence: those are errors of the harmonic reading.
- **Evaded cadences.** MPS has 66 EC labels on `tune` and BPS 9; the detector names none. In the final reading, 5 of MPS's run cadential six-four, a dominant over the fourth degree (V2 or viio64), I6; 8 more run six-four, root-position V7, I6.

Three forms were fixed in advance, aimed at the missed deceptive and evaded cadences of `probe-cadences`:
- **D1** (`cadence.deceptive_passing`): a dominant or leading-tone chord of vi over the raised fifth degree, after the cadential dominant or in its place after the cadential six-four, moving to root-position vi, makes a deceptive cadence. At stake: 2 MPS DC labels and a TAVERN phrase ending gained; 3 detections without a label added in MPS, 5 in TAVERN, 7 in the chorales.
- **E1** (`cadence.evaded_arrival`): cadential six-four, a dominant harmony over the fourth degree, I6 makes an evaded cadence at the I6, and an evaded cadence does not count as the last cadence for `cadence.goal_of_passage`. At stake: 5 MPS EC labels gained (K. 332/iii twice, K. 533/iii, K. 570/i twice), a BPS IAC label named EC; 11 detections without a label added in MPS, 14 in TAVERN, 6 in the chorales.
- **E2**: six-four, root-position V, I6 with the melody on the fifth degree. Counting showed that it gains no EC label, takes 4 MPS half-cadence labels and adds 7 false detections, so it was dropped before any bench and replaced by **E1s**, E1 with the I6 on a strong beat (Kostka, Payne and Almén 2023, p. 149), which removes 1 of E1's false detections in MPS and 1 in the chorales.

### What the viewer showed

Fifteen places, with D1 and E1 applied; the screenshots are in `runs/round29/deceptive-evaded/shots/` (not in git).
- **The evaded cadences found are real.** In K. 332/iii, m. 83, IV–I64–V2–I6 arrives forte on the I6 with a new sixteenth-note texture, and the cadence is then tried again and closes (EC-hit-k332-3.png). K. 570/i, m. 65, is the same in 3/4, with the six-four on beat 2.
- **Most false ones prolong the tonic.** K. 279/iii repeats IV6–I64–viio64–I6 every bar in mm. 39–42, right after a PAC, as a codetta (ECfalse-k279-3.png); K. 283/ii, m. 12, has the same chords within one bar, ending on beat 3 (ECfalse-k283-2.png); TAVERN's K. 179 has I–I64–V2–I6 inside phrases. The chords alone do not tell these from an evasion. K. 331/i, m. 130 (ii6–I64–V2–I6, forte, then the cadence again) is heard as an evaded cadence that DCML leaves unlabeled.
- **The deceptive cadences found are real** (K. 283/iii, m. 152, DC-hit-k283-3.png). The false ones include a chromatic ascending sequence, V65/V–I64–V65/vi–vi in K. 280/i, mm. 37–40 (DCfalse-k280-1.png), which Caplin (p. 157) excludes as the last link of a sequence.

### Results

`bench --set tune --cadences --compare runs/round29/base.json`; the runs are in `runs/round29/deceptive-evaded/`. Every harmonic figure is unchanged. Changes in F1, in points, with 95% intervals; figures not listed are unchanged. A bold change falls with its interval entirely below zero.

| corpus | figure | D1 | E1 | E1s |
|---|---|---|---|---|
| MPS | DC, final reading | +3.533 [−2.862, +12.492] | 0 | 0 |
| MPS | DC, at the time | −1.559 [−4.630, +0.000] | 0 | 0 |
| MPS | EC, final reading | 0 | +12.195 [+0.000, +27.500] | +12.346 [+0.000, +27.848] |
| MPS | EC, at the time | 0 | +14.458 [+2.439, +30.137] | +14.634 [+2.469, +30.233] |
| MPS | any type, final reading | +0.044 [−0.216, +0.310] | −0.004 [−0.616, +0.612] | +0.028 [−0.591, +0.659] |
| MPS | any type, at the time | −0.097 [−0.265, +0.000] | +0.088 [−0.542, +0.728] | +0.120 [−0.511, +0.778] |
| MPS | phrase endings, final reading | −0.126 [−0.347, +0.000] | **−0.469 [−1.006, −0.062]** | **−0.442 [−0.989, −0.057]** |
| MPS | phrase endings, at the time | 0 | **−0.288 [−0.645, −0.009]** | **−0.288 [−0.645, −0.009]** |
| BPS | any type, final reading | 0 | +0.311 [+0.000, +1.250] | +0.311 [+0.000, +1.250] |
| BPS | phrase endings, final reading | 0 | +0.257 [+0.000, +1.012] | +0.257 [+0.000, +1.012] |
| chorales | any type, final reading | **−0.160 [−0.321, −0.036]** | **−0.104 [−0.214, −0.018]** | **−0.087 [−0.194, −0.017]** |
| chorales | any type, at the time | **−0.332 [−0.574, −0.140]** | **−0.084 [−0.170, −0.017]** | **−0.068 [−0.150, −0.016]** |
| chorales | phrase endings without fermatas, at the time | −0.086 [−0.206, +0.017] | **−0.088 [−0.177, −0.018]** | **−0.070 [−0.156, −0.017]** |
| TAVERN | any type, final reading | −0.048 [−0.220, +0.110] | **−0.354 [−0.776, −0.050]** | **−0.354 [−0.776, −0.050]** |
| TAVERN | phrase endings, final reading | −0.071 [−0.156, +0.000] | **−0.260 [−0.524, −0.043]** | **−0.260 [−0.524, −0.043]** |

- **D1 is rejected.** Accuracy fails: the DC F1 interval in the final reading includes zero, and at the time the form adds a false deceptive cadence and gains no label, because the readings at the time read the applied chord less often. No corpus harmed fails too: in Bach's chorales V–V6/vi–vi and V–V65/vi–vi pass within a phrase.
- **E1 and E1s are rejected.** The EC F1 rises at the time with an interval that excludes zero, but in the final reading its lower bound is zero: the five labels gained lie in three pieces, which a resample leaves out about one time in twenty. No corpus harmed fails in MPS's phrase endings and the chorales' and TAVERN's F1 of any type: the false evaded cadences are mostly tonic prolongations inside phrases, and the phrase reader weighs each as a cadence. Mechanism: every change the probe shows lies at places of the form, so the gain is where it was aimed, but it is smaller than the harm.
- **The code is kept in the history only.** Commit ab291db on branch `r29-deceptive-evaded` holds D1 and E1 with their rule texts, traces and unit tests, and the next commit reverts them. Both forms read only the chords heard up to and at the arrival; the prefix-invariance test on `tune` was killed by the system twice before finishing, so their causality was not confirmed on the whole set.

### What to try next

- **The harmonic reading first.** 11 of the 13 missed deceptive cadences through an applied chord of vi fail because the final reading does not read the applied chord; no cadence rule can reach them.
- **An evaded cadence ends no phrase.** Its initiating event begins the next phrase (Caplin, p. 169), yet the phrase reader weighs it as a full cadence. Weighing it as a deceptive cadence, or not at all, would remove most of E1's harm to phrase endings.
- **A cadential six-four after a pre-dominant.** Most false evasions have the six-four after I, V or V7 (TAVERN's K. 179) or come directly after a PAC (K. 279/iii). Kostka, Payne and Almén (2023, p. 135) describe the cadential six-four as delaying the V after a pre-dominant; asking for one, and for no PAC within the last two bars, would narrow E1.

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
