# What later listening spoils

Round 24 followed idea 2 of [inspection.md](inspection.md#2-measure-what-later-listening-spoils-and-find-the-rules-that-do-it): measure apart the music that later listening corrects and the music it spoils, and find what in the engine spoils a reading the listener had right. Nothing in the engine was changed. The figures are on `tune`, from branch `r24-flows`.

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
