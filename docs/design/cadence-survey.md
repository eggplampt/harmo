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
