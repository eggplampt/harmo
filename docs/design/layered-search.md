# Layered search: decisions

This record settles the open questions of [the layered listener note](layered-listener.md) for a first implementation. It states what was decided, on what evidence, and what is left open.

## What the beam holds now

A probe of the round 8 search on `tune` (375,615 slices) counted, in the beam of 80 hypotheses after each slice:
- **9.2 distinct keys** for the slice;
- **20.6 distinct chords** (chord and bass);
- **46.3 distinct chord histories** (the last four chord segments, with their starts and basses);
- **47.6 distinct key-and-chord pairs.**

So most hypotheses differ from one another in their chords, and each chord history is read in fewer than two keys on average. Keys get few places because chord variants take them.

The same probe looked at new segments that open on a slice and stay in the beam. Each chord opened there has on average **1.11 distinct chord histories** behind it across the keys it is read in, and 10% have more than one. The best history for a chord is therefore nearly always the same whichever key the chord is heard in.

## The model

**Two layers, two arenas.**
- **The chord layer** holds chord hypotheses: where segments begin, each segment's chord and its bass. A chord hypothesis records the chord layer's state at one slice and its score from the chord rules alone.
- **The key layer** holds key hypotheses that interpret those chord hypotheses: each key hypothesis reads one chord hypothesis's latest segment in a key, with its function there (the tonicized key, if any, and the category). Its own score comes from the key and function rules.
- **A complete interpretation** is a key hypothesis. Its score is its chord hypothesis's score plus the key layer's, the sum that Temperley uses for interacting preference rule systems (2001, pp. 157–158).

Several key hypotheses can interpret the same chord hypothesis, so a chord hypothesis is scored once and shared. This is also the order of Temperley's own Roman numeral program, which runs the harmonic analysis first and gives its output to the key analysis (2001, pp. 188–189).

**The same machinery in both layers.** Where nothing musical tells the layers apart, they work alike:
- **Links.** A hypothesis of either layer is found by a typed index, and links to its own layer's hypothesis at the slice before and to the last hypothesis of the segment before.
- **Paths.** Paths, traces and the histories that transition hooks read follow each layer's own links.
- **Hooks.** Transition hooks of either layer can read their own layer's earlier segments.

## The open questions

**The chord layer's unit is the chord segment.** A segment spans whole slices and holds a chord and a bass. Segmentation stays in the chord layer, since every chord rule that judges a boundary reads only the notes and the chords. Non-chord tones stay a matter for the chord rules that score a slice against a chord.

**A tonicized key belongs to the key layer, with function.** The vocabulary gives the tonicization and category together from a key and a chord, and the departure rules already treat a tonicization as staying in the key. Key and function are therefore one layer, as the design note's order (chord, then key and function) puts them. A segment still changes key only where a chord segment begins.

**Interaction rules are rules of the later layer.** A rule that judges a key against the chord heard at the same moment interprets the chord layer, so it belongs to the key layer. The rule survey found that no scoring chord rule reads the key or function, and the engine enforces this: hooks of the chord layer receive only the chord layer's state, and a test checks that every rule hooks into its own layer. Influence from the key layer back to the chords takes two forms, both traceable:
- **Revision.** A new segment opens after the hypothesis that leads into it best, complete interpretation included, so what the key layer hears now can choose between chord hypotheses held before. This is the step that Temperley's dynamic programming takes (2001, pp. 15–19, 206–207).
- **Ranking.** A chord hypothesis is kept while some interpretation of it is among the best. No rule of an earlier layer reads a later layer's belief at the same moment.

**Complete interpretations are ranked by the sum of the layers' scores.** Each layer's alternatives are ranked by the best complete interpretation that holds them, the same shortfall that the bench uses for coverage by layer.

**Keys and chords are judged by layer, and full on the joint list.** The bench reports both whole readings and readings offered by layer. Offering by layer follows the model: keys are offered from the key layer and chords from the chord layer, so a second reading of the same chord takes no place from a key. The user chose this as the yardstick for key and chord coverage ([Keeping a change](../measures.md#keeping-a-change)), each compared at an equal mean offered in its own layer. Full coverage is still judged on the joint list, and the joint key and chord columns are still reported.

## What was measured

Each stage was measured on `tune` and `agreement-tune` against the one before. Coverage is compared at an equal mean number offered.

**Splitting the layers changed nothing measurable** (commit dba10d3). Every figure stayed within 0.1 of round 8, since scores are now summed in another order, and the search took 10% less CPU time, since a chord hypothesis's chord scores are computed once for all the hypotheses that read it.

**Storing each layer's own score shifts figures only by rounding.** A key hypothesis once stored a running total of both layers. Each layer's hypotheses now store only their own layer's score, and a complete interpretation's score is the sum of the two, so nothing is stored twice. The sums are the same in exact arithmetic, but single-precision rounding falls differently. Against the same search with running totals, on `tune`:
- **Full rose 0.08** [+0.05,+0.12], chord 0.07 [+0.04,+0.10] and offered 0.02. Full now fell 0.03 [-0.06,-0.01], and key and full eq moved by 0.01. On `agreement-tune`, full rose 0.07 and chord 0.06.
- **Coverage moved by 0.06 points or less,** whole and by layer.
- **The change is small but not without direction.** full rose in 62 pieces and fell in 13. Sums of the two layers' own scores tie exactly about 5% more often than running totals, which picked up different rounding along each path, and an exact tie is broken by the order in which hypotheses were made, best fit first. No other way of summing reproduces the old figures without keeping the running total.

**A limit on chord hypotheses helps a little; per-layer cuts and quotas do not** (commit 46c5c6b).
- **At most 40 chord hypotheses in the beam of 80** left full and full eq unchanged and offered keys by layer about 1.4 points more often where the analysts disagree, with chords by layer about 0.5 higher. The search took 4% less time. It is now the default.
- **A fixed number of key hypotheses per chord hypothesis** cost full at equal CPU time. A beam of 32 chord hypotheses, each with up to 4 key hypotheses, lost 0.3 full, and only 64 by 4, at 1.7 times the CPU time, matched the flat beam.
- **Cutting the candidates by layer** (the chords that best fit the opening slice, then each chord's best keys) cost 0.7 to 1.5 full. A chord and key that fit the opening slice together remain the better guide to which readings to consider, so whole readings are still cut by their joint fit. This is the cost of separating the layers that the design note foresaw.

**The dominant seventh rival passes when coverage is counted by layer.** With `chord.seventh_rival` on, a triad and its seventh chord are two chord hypotheses of the same span. A rival is the best hypothesis whose last segment the rule puts in the same group as another member. The rule's members are the chords, triad or seventh, so two keys over one chord hypothesis are not rivals. Where the analysts disagree on `agreement-tune`, full offered by layer rose 2.8 points and chords 4.0, while keys by layer did not fall (-0.1, interval -0.7 to +0.4). Counted as whole readings, keys offered still fell 0.7 (-1.3 to -0.2), because the two readings take two of the four offered places. Full on `tune` did not change. Once keys and chords were judged by layer, the rule was switched on, as a rule of the chord layer (see `layers.md`).

**Rival basses still fail** (branch `bass-layered`, commit 7bd3fef, not merged). Each rival bass became a chord hypothesis of its own. Where the analysts disagree on the inversion, both readings were offered 20% of the time instead of 11%. But keys offered fell 6.0 points as whole readings and 2.6 by layer, and full on `tune` fell 0.26. A rival ties with the chord hypothesis it came from, so it takes an offered place from a reading in another key, and it also takes one of the 40 chord hypothesis places in the beam.

**Rival basses pass once a rival costs a little** (round 9). Only one rival is kept, the bass struck in the segment's opening slice, opened once a lower chord tone takes the bass; the segment's lowest chord tone as a second rival added almost nothing. A rival scores the rule's weight, 1, below the hypothesis it came from, so it no longer ties with it in the beam or the offered lists. Against round 9 on `agreement-tune`, where the analysts disagree on the inversion, both chords were offered 17.7% of the time instead of 14.1%, and the chords never held fell from 3,439 frames to 2,166. Chords offered by layer rose 0.9 points (+0.1 to +1.9) at an equal number offered and keys did not fall, while full and full eq on `tune` were unchanged. A weight of 0.5 offered more chords but cost full 0.05 and keys 0.2; a weight of 1.5 halved the gain. Earlier, with offers counted only as whole readings, any cost removed the gain, since every rival then fell below the many readings within the offer margin.

**Rival basses and rival sevenths add up** (round 9). `chord.bass_rivals` was merged with the round's change to `chord.seventh_rival`, which now pairs a triad with its seventh chord however the seventh is approached, and to `chord.seventh_evidence`, which now also halves the cost of a brief seventh reached by leap. The two do not compete for the same rivals: a rival bass keeps the chord and its quality, so it is never a seventh rival of the hypothesis it came from. Against round 9 at an equal number offered, chords offered by layer rose 2.6 points on `tune` (+1.6 to +3.7) and 1.6 on `agreement-tune` (+0.8 to +2.5), and full on the joint list 1.6 (+0.9 to +2.3) and 0.7 (+0.3 to +1.0), while full, full eq and keys by layer did not move. The search took about 4% more CPU time. Each change still adds coverage on top of the other: the rival basses add 1.1 points of chords by layer on `agreement-tune` (+0.3 to +2.1), and the seventh changes 0.6 (+0.3 to +1.0).

**The chord hypothesis limit stays at 40 with rival basses.** With both changes, more of the missing readings of an inversion are cut by the limit on chord hypotheses (868 frames on `agreement-tune` before rival basses, 1,444 after). Two ways of giving them room each offered more chords, but none more often at an equal number offered:
- **Counting a chord and its rival basses as one place** (one per chord segment, whatever its bass) left chords offered by layer on `agreement-tune` unchanged (-0.01, -0.29 to +0.23) and full on `tune` too (-0.01), while chord accuracy rose 0.03 (+0.00 to +0.05) and key accuracy fell 0.04 (-0.09 to +0.01); the search took about 3% more CPU time.
- **Raising the limit to 48** left chords offered by layer on `agreement-tune` unchanged (-0.03, -0.33 to +0.21) and full on `tune` too (+0.04, -0.02 to +0.09); on `agreement-tune` full rose 0.20 (+0.01 to +0.41), for about 2% more CPU time. A limit of 56 or none offered still more chords (0.12 and 0.14 more on average), with gains in chords offered (+0.6 and +0.7) no larger than lowering the chord margin to offer as many gives, for 4% and 5% more CPU time.

**A lone non-chord tone costs as one of two notes** (round 9). `chord.ornamental_dissonance` averages its cost over the notes of a slice, so a melody note outside the chord, sounding alone, cost the rule's whole weight. Taking the mean over at least two notes (`min_notes`) raised full on `tune` 0.10 (+0.02 to +0.18), chord 0.12 (+0.05 to +0.20) and full eq 0.13 (+0.05 to +0.21) against the round's base with rival basses and sevenths. Frames where one pitch class sounds alone gained 0.7 full, more than the whole net gain, and wrong roots with the key right account for about 70% of it. Coverage at an equal number offered and the rate of settled key changes did not move. The one piece of `tune-variations_and_grounds` lost 0.6 full, about five quarter notes of music.

**Judging non-chord tones by their own voice lost accuracy** (round 9). The MusicXML reader can keep each note's staff and voice: every `tune` score tags them or gives each voice its own part, and 78% of notes start alone in their voice. With that, `chord.ornamental_dissonance` was made to name the figure each non-chord tone makes in its own voice (passing, neighbor, suspension, appoggiatura, anticipation, escape) within its 2-quarter look-ahead, instead of looking for any note a step away in the next slice. Before it was built into the rule, a frame-by-frame comparison of the rule's cost for the expert's chord and for its rival found that it turned about as many correct frames toward a rival as wrong frames toward the expert. Built into the rule, it cost 0.7 full and 0.9 chord on `tune`. Chord tones also move by step, so the true chord tones of a rival chord make these figures nearly as often as the expert's non-chord tones do (resolved about 77% of the time against 90%), and a quarter of the expert's non-chord tones on wrong frames make no figure at all, mostly held bass notes and arpeggiations. The rule also only ever charges for non-chord tones, so a chord that takes the note in as a chord tone stays cheaper however the note is classified. The trial is commit 4cdba11 on `r9-voices`, with the switch `chord.ornamental_dissonance.voice_lines`.

**The key signature's pull fixes as many keys as it breaks** (round 10). `key.signature` earns each slice its duration in the signature's keys, so its pull grows without limit. Split by where the analyst's key lies, the pull holds the engine at home through about 27,000 `tune` frames that the analyst hears in another key, and brings it back home through about 32,000 frames of wrong excursions. Every other form tried lost full on `tune`: capping the pull at 8 to 64 quarter notes away from the signature's keys (-0.32 to +0.01), counting the signature only over the first 16 or 64 quarter notes (-0.77, -0.70), a fixed cost for entering another key (-0.94 to -4.90), suspending the pull once a cadence confirms the new area (-0.25, with keys offered by layer -2.05), and charging it when a segment closes (-0.26, full now -0.77). Nothing in the signature tells a real modulation from a wrong excursion, so that evidence has to come from the music. About 15,000 frames of relative-key errors are out of its reach, since both keys share the signature.

**Modal finals are not heard from the notes heard so far** (round 10). Monteverdi's 28 madrigals in `tune-early_choral` lose 35% of their frames to the key, against 14% for the Bach chorales, and about 13,600 of those frames name a modal final (Dorian, Mixolydian, Phrygian, Lydian) with the same notes as the engine's key. Letting the key profiles accept the modes' characteristic degrees (Kostka, Payne and Almén 2023, p. 465), with or without restricting modal readings to the final of the latest cadence heard (Temperley 2007, pp. 63–64, 200–201), never moved full on `tune` beyond -0.01 to -0.25 and hurt minor passages elsewhere. Its gains came almost all from one Mixolydian madrigal. The analysts name each passage by the final it is heading for, which a listener hears only at the cadence.

## Still open

- A cadence and phrase layer. The interaction rules that judge cadences and progressions stay in the key layer. A cadence layer was designed and not built, since the key errors and flips it would revise arise away from cadences ([`cadence-layer.md`](cadence-layer.md)).
- Rank histories for chord hypotheses on their own, beside the histories of whole readings. A chord hypothesis now links both to the chord hypothesis it extends at the slice before and to the last chord hypothesis of the segment before it, as a key hypothesis does in its own layer, so such a history can follow the chord layer's own links.
