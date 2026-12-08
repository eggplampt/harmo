# How accurate the cadences and phrase endings are, and what was changed

Education tools are to rely on the cadences and phrase endings that `harmo analyze` gives, so this record measures how often they match the analysts' labels, reads the largest kinds of error in the scores, and records what was changed and what was tried and rejected. Figures are for the top reading on `tune`, against DCML's cadence labels (Mozart's sonatas, MPS, and 11 BPS first movements) and the phrase endings of the chorales (their fermatas) and of TAVERN. A detection matches a label within a quarter note, and each figure has a 95% interval from resampling pieces ([measures.md](../measures.md#cadence-detection)). None of these changes touches the harmonic search, so the harmonic accuracy figures are unchanged.

## The measures before and after

| corpus | figure | before: F1 | after: F1 | change, 95% interval |
|---|---|---:|---:|---|
| MPS | PAC | 68.3 [62.5, 73.8] | 70.9 [65.9, 76.1] | +2.6 [+0.3, +5.4] |
| MPS | IAC | 23.9 [15.3, 31.9] | 24.3 [14.9, 32.5] | +0.5 [−2.5, +3.1] |
| MPS | HC | 40.3 [31.6, 47.5] | 44.1 [35.3, 50.7] | +3.9 [+1.4, +7.0] |
| MPS | any type | 57.4 [54.2, 60.4] | 59.0 [55.9, 62.1] | +1.6 [+0.6, +3.0] |
| MPS | phrase endings | 52.3 [49.3, 55.3] | 53.5 [50.5, 56.4] | +1.2 [+0.1, +2.7] |
| BPS | PAC | 61.5 [52.1, 68.6] | 63.3 [52.2, 72.1] | +1.8 [−0.9, +5.8] |
| BPS | HC | 40.0 [23.3, 53.4] | 37.5 [21.1, 51.9] | −2.5 [−8.1, +0.9] |
| BPS | any type | 51.2 [40.4, 58.4] | 51.3 [40.1, 58.9] | +0.1 [−2.7, +3.3] |
| BPS | phrase endings | 46.8 [39.6, 52.0] | 46.8 [39.9, 52.0] | +0.0 [−2.2, +2.1] |
| chorales | cadence at a phrase ending | 52.2 [49.8, 54.8] | 55.8 [53.5, 58.2] | +3.6 [+2.5, +4.6] |
| chorales | phrase endings, fermatas not weighed | 58.1 [56.0, 60.4] | 60.3 [58.2, 62.3] | +2.1 [+1.3, +3.0] |
| TAVERN | cadence at a phrase ending | 45.0 [38.1, 52.3] | 46.5 [39.9, 53.3] | +1.5 [−0.0, +3.3] |
| TAVERN | phrase endings | 47.0 [39.6, 54.6] | 48.1 [41.2, 55.5] | +1.1 [−0.1, +2.4] |

The detector names no evaded cadences, so their recall stays 0 (66 labels in MPS, 9 in BPS). The IAC is the weakest type: in MPS the detector names about four IACs for each one labeled.

**No target from a second analyst.** No corpus has two independent analyses of cadences or phrases. TAVERN's two encoders' phrase marks agree on 99.6% of endings, as if both took one segmentation, so they cannot show how often experts agree. The figures above therefore have no measured ceiling.

## The largest kinds of error

`harmo probe-cadences` lists each labeled cadence with what the top reading detects near it and, where it detects nothing, the rule that rejected a cadence there; and each detection that matches no label, with the chords it read. Before the changes, on the 45 MPS pieces of `tune`:

- **Missed half cadences (133 rejected by `cadence.half_arrival`, 27 heard as IACs).** In 74 the dominant went on to its tonic within the two quarter notes the listener hears ahead, so the rule took it to be penultimate. In many of these the tonic falls on a weaker beat than the dominant and begins the next phrase. Caplin defines the half cadence's dominant as "the final event of a group" (*Cadence*, p. 102), and Kostka, Payne and Almén place a cadence's last chord on a stronger beat than the chord before it (p. 149); a tonic on a weaker beat than its dominant cannot end the cadence. In 45 more, the engine reads a dominant seventh where the analyst writes V, so the rule took it to be a dominant arrival (Caplin, p. 187).
- **Detections that match no label (155 IACs, 143 half cadences and 86 PACs).** Most fall inside phrases. Of the false half cadences, 94 are on chords the analyst also reads as V, such as the dominant that ends a two-bar basic idea, which Caplin does not count as a cadence: "a basic idea is exclusively an opening idea; it itself cannot produce a formal cadence" (p. 36). Kostka, Payne and Almén likewise say that not every V–I is a cadence, only one that ends "a longer passage" (p. 147), and Rothstein that a phrase is "a directed motion in time from one tonal entity to another", which counting bars cannot find (*Phrase Rhythm in Tonal Music*, pp. 5, 7). Some false half cadences come on a dominant that the chord before it already sounds, though a cadence arrives where its final harmony first appears (Caplin, p. 31).
- **Missed PACs.** In 34 the top reading has no root-position dominant before the tonic, an error of the harmonic reading rather than of the detector. In 27 the detector heard an IAC because the melody's first note over the tonic was an appoggiatura or suspension that resolves to the tonic degree, where Caplin hears melodic closure "somewhat after the final cadential harmony appears, usually as a result of suspension resolutions" (p. 31). In 22 an earlier IAC or deceptive cadence within two bars kept the PAC from being heard, though Caplin describes an IAC "followed by a more conclusive PAC" (p. 93) and a close "initially denied by the deceptive cadence … but then realized by the PAC" (p. 36). In 22 the dominant came straight from a root-position tonic, which `cadence.prolonged_tonic` reads as a prolongation (Caplin, p. 24); several of these are a cadential six-four that the engine reads as a root-position tonic.
- **Evaded cadences (66), never detected.** Caplin defines one as a cadence whose final tonic "fails to materialize and in its place appears an event … that groups forward as the start of a new phrase or idea" (p. 170), most often I6 (p. 172).

## What was changed

Each change was measured on `tune` against the run before it, with intervals.

- **A tonic on a weaker beat leaves the half cadence standing** (`cadence.half_arrival`). A dominant whose tonic arrives on a weaker beat than it, and not on a strong beat, makes a half cadence, unless the dominant came straight from the root-position tonic, a neighbor within a prolonged tonic. Without that exception the change also added half cadences inside I–V–I openings, and lowered BPS's F1 of any type by 1.7 [−4.2, −0.2]; with it the MPS half cadence F1 rose by 3.0 to 3.9 points.
- **A half cadence arrives where the dominant first sounds** (`cadence.half_arrival`). A dominant preceded by the same dominant in another position or with its seventh makes no half cadence. On its own the change raised the half cadences' precision slightly (MPS +2.0 [−0.0, +5.1], BPS +1.6 [+0.1, +3.6]) without lowering any figure.
- **A stronger cadence soon after replaces a weaker one** (`cadence.goal_of_passage`). Within two bars of an IAC or deceptive cadence, a PAC replaces it, and an authentic cadence replaces a deceptive one. Over the two changes above: the chorales' F1 of any type +2.1 [+1.3, +2.9], BPS PAC +2.1 [+0.0, +5.9], MPS PAC recall +0.7 [+0.0, +1.4], and no figure fell.
- **The melody's resolution decides perfect or imperfect** (`cadence.melodic_closure`). When the melody's first note over the tonic is not a member of the tonic triad, the triad member it reaches within the tonic chord, and within two quarter notes, decides. MPS PAC F1 +2.2 [+0.1, +4.7], recall +4.9 [+2.1, +8.3].

## What was tried and rejected

- **A replacement by any stronger cadence**, a half cadence by an authentic one included: it removed true half cadences that a cadence in the next short phrase follows, and lowered the MPS half cadences' recall and BPS's (−13.0 [−25.9, +0.0]).
- **A dominant seventh whose seventh is not sounding as it arrives counts as a triad** for the half cadence (after Caplin, p. 23, n. 70). It found more of the half cadences that the analysts write as V (MPS recall +5.8 [+2.2, +10.8]) but added many more false ones, so precision fell by 10.2 [−15.0, −5.8] points and MPS's F1 of any type by 2.0 [−3.5, −0.5]. Most of these dominants resolve to an authentic cadence more than two quarter notes later, which the listener cannot yet hear.
- **A longer passage before a cadence** (three or four bars in `cadence.goal_of_passage` in place of two). It removed false cadences inside phrases but more true ones: MPS F1 of any type −2.7 [−4.4, −1.0] at three bars, −3.1 [−5.8, −0.4] at four, and the chorales' −12.1 and −16.4.
- **Evaded cadences on I6.** A cadential dominant moving to I6 was named an evaded cadence. It found 8 of MPS's 66 evaded cadences but named 67, so 88% were wrong, and the precision of any type fell by 1.9 [−3.8, −0.1] points. Whether I6 "groups forward" as a new beginning, which Caplin's definition asks, is not something the dominant and its resolution show.
- **The melody's gap as evidence of a cadence.** Before building anything, the probe compared the time to the next melody note after matched and unmatched arrivals. In the piano music the two did not differ (in MPS, 60% of matched and 58% of unmatched PACs are followed by a gap of at least twice the mean), so a rule using it was not built.

## Pending decisions

- **A check for cadence changes.** The checks in [Keeping a change](../measures.md#keeping-a-change) are for the harmonic search. Changes to the cadence detector and phrase reader were judged here by a rule that is not yet written down: keep a change when the F1 it targets rises with an interval that excludes zero, and no corpus's F1 of any type or of phrase endings falls with an interval wholly below zero. It could be added as the standard for changes that leave the harmonic search alone.
- **A second, independent analysis of cadences and phrases.** Without one there is no target. A small sample, such as a second annotator's cadence labels for a few MPS movements, would give one.

## Round 26: cadences and phrase endings on lone notes

The viewer showed a half cadence in G-flat minor on one D-flat of the recitative in Beethoven's Op. 31/2/i (m. 155, in the reading held at the moment), and phrase endings at many rests of Op. 59/2/iv, where the first violin plays short notes between rests. `harmo probe-cadences --lone` lists each cadence and phrase ending with the texture of the stretch of one pitch class around it, as `diagnose` names them (single line, unison, between chords), and how many members of its chords sound.

**What was at stake, measured before any change** (top reading on `tune`, the labeled corpora):
- **Half cadences in a single line are nearly all wrong.** Of 48 half cadences whose arrival lies in a single-line stretch, 5 match a label (10%); in the reading held at the moment, 3 of 43 (7%). Elsewhere, 55% of half cadences match. Half cadences in unison or octaves match more often (11 of 30, 37%), and so do authentic cadences in a single line (52 of 98 perfect ones, against 76% elsewhere).
- **Phrase endings in single lines follow.** Of the reader's endings in single-line stretches, 29% match a label, against about 45% elsewhere. Those placed on a half cadence match 5 of 45 times; those placed by the gap rule alone 9 of 57 times (16%), against 19% to 33% for gap-only endings elsewhere in the piano corpora.
- **The Op. 59/2/iv endings are mostly in the division held at the moment, which is not measured.** The gaps at those rests score below the threshold (2.9 to 3.4 against 4), so the gap rule counts against them. They appear because the held division, at each slice, places its last ending at the best candidate heard so far, and an open phrase longer than typical is penalized; as the phrase grows without a cadence, an earlier rest becomes the best place to end it, and it is revised away when a cadence comes. In mm. 88–93 the line passes between the four instruments, so the first violin's rests are not rests in the music.

**What the sources say.**
- Caplin allows a cadence on a lone pitch when its harmonic and melodic content are "present or clearly implied" (*Cadence*, p. 139), and a PAC "with only a single voice being expressed", but "by default, that voice would need to be a bass, otherwise, we would not be able to differentiate a prolongational situation from a cadential one" (p. 114). The unison, or doubled monophony, "can arise with an HC as well" (p. 115; the texture is described on p. 76).
- Temperley's gap rule sums the time to the next onset and the rest, and divides by "the mean IOI of all the previous notes" (2001, p. 71), as `phrase.gap` does. So a rest in a line of short notes is already weighed as the source weighs it, against the mean of all the notes so far, and the rule's form needs no change for that. He also finds that an excess of boundaries arises when a gap rule alone decides (p. 68).

**The changes, fixed before benching.**
- **Cadence detector (judged on HC F1 by corpus, then any type and phrase endings).** One form, H2, is the change judged: `cadence.half_arrival` rejects a dominant that sounds as a single voice, at most one note at a time, from its arrival for the two quarter notes the listener hears ahead. A unison keeps its half cadence, as Caplin allows. At stake on the top reading: 28 labeled half cadences, 1 matched (MPS 13, 1 matched; BPS 3; TAVERN 11; chorales 1), and 51 in unlabeled pieces. Two other forms are benched for comparison only, not to choose among: H1, where the dominant is rejected when only one of its members sounds in those two quarter notes, whatever the texture (31 labeled, 5 matched, unisons included); and H3, either condition (45 labeled, 5 matched).
- **Phrase reader (judged on phrase-ending F1).** One form, P1: where only one pitch class sounds at a time, the gap after a melody note ends at the next note of any part, since the line goes on in another instrument. At stake: 31 gap-only endings of the top reading where another part continues a single line before the melody's next note (10 matched, 32%), and 39 in the reading held at the moment (9 matched).

**Results** (`bench --set tune --cadences --compare` against round 26's base; intervals printed to two decimals for this record, since at one decimal a lower bound of +0.0 cannot show whether it excludes zero). No harmonic figure changed: every change in accuracy, coverage, the surface split and stability is +0.00 [+0.00, +0.00].

| corpus | figure | H2 (kept) | H1 | H3 |
|---|---|---|---|---|
| MPS | HC F1, top | **+0.62 [+0.02, +1.41]** | +0.35 [−0.96, +1.57] | +0.58 [−0.59, +1.78] |
| MPS | HC F1, now | **+0.28 [+0.06, +0.61]** | −0.10 [−1.54, +1.03] | +0.11 [−1.33, +1.25] |
| MPS | any type F1, top | +0.37 [+0.08, +0.75] | +0.32 [−0.16, +0.86] | +0.41 [−0.03, +0.91] |
| MPS | phrase endings F1, top | +0.39 [+0.12, +0.75] | +0.32 [+0.09, +0.65] | +0.35 [+0.10, +0.70] |
| MPS | phrase endings F1, now | +0.19 [+0.02, +0.43] | +0.00 [−0.30, +0.29] | +0.13 [−0.20, +0.46] |
| BPS | HC F1, top | +0.73 [+0.00, +1.59] | +0.97 [+0.11, +2.38] | +1.48 [+0.35, +3.08] |
| BPS | any type F1, top | +0.32 [+0.00, +0.62] | +0.42 [+0.09, +0.89] | +0.64 [+0.19, +1.15] |
| TAVERN | any type F1, top | +0.26 [+0.11, +0.45] | +0.09 [−0.21, +0.43] | +0.31 [−0.04, +0.69] |
| TAVERN | phrase endings F1, now | +0.21 [+0.02, +0.50] | +0.06 [−0.20, +0.35] | +0.23 [−0.09, +0.62] |

- **H2 is kept.** Accuracy: the MPS half cadences' F1 rises in both readings with intervals that exclude zero; BPS, with 11 pieces, rises too, but its interval reaches zero. No corpus harmed: no F1 of any type or of phrase endings falls in any labeled corpus; every change is zero or a rise (the chorales' any type +0.02 [+0.00, +0.05]). Mechanism: comparing `probe-cadences --lone` before and after, every cadence removed is a half cadence in a single line (28 in the top reading, 1 of them labeled; 19 in the reading held at the moment, none labeled), with the phrase endings placed on them; the cadences added are those that a removed half cadence had kept out within two bars (`cadence.goal_of_passage`): a labeled perfect authentic cadence in unison, in both readings, and two unlabeled half cadences in unison in the reading held at the moment. The labeled half cadence lost is in Mozart's K. 533/iii, m. 152: a German sixth moves to a lone C, the bass of V, which is Caplin's single voice heard as a bass. The trace gives the rejection as `cadence.half_arrival`, "a single voice, one note at a time, which states no dominant harmony".
- **H1 and H3, benched for comparison only, would fail.** Rejecting a dominant of one sounding member also removes true half cadences in unison (MPS recall −0.87), so the MPS half cadences' F1 interval includes zero, as Caplin's allowance for the unison half cadence predicts.
- **P1 is rejected by the checks.** Measured after H2, no phrase-ending F1 changed with an interval that excludes zero: MPS top −0.23 [−0.59, +0.11], now +0.08 [−0.31, +0.36]; BPS top +0.28 [−1.65, +1.92]; TAVERN top −0.03 [−0.51, +0.34], now −0.12 [−0.61, +0.30]. As the probe showed before benching, the gap-only endings it removes are no less often right than others. It did clear the endings held at the moment in the single-line passage of Op. 59/2/iv (mm. 89–94); H2 alone leaves them.
- **The viewer after H2.** In Op. 31/2/i the half cadence in G-flat minor and the phrase ending on it are gone ([before](../../runs/round26/shots/r26-lone-op31-2-i-m154-playhead.png), [after](../../runs/round26/shots/r26-lone-op31-2-i-m154-playhead-after.png); runs/ is not in git). The G-flat minor reading of the lone D-flat remains: that is the key and chord reading, not the detector.
- **Left for later.** The division held at the moment ends a phrase at an earlier rest once the open phrase has grown longer than typical, which reads more than two quarter notes past that rest. It is not measured; a change to it would need a measure of the held division first.
