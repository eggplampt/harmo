# A cadence layer: design, why it was not built in the search, and the reader that was built

This record describes the cadence layer that was designed above the key layer, and the measurements that showed it would not reach the errors it was meant for. The probe behind the figures is on branch `cadence-probe`. Figures are on `tune` with the round 8 rules (commit a4516bd).

## The design

- **Its unit is a cadence reading of a passage.** A cadence hypothesis reads one key hypothesis and holds, for the passage since the last cadence it heard, whether and how that passage has closed: no cadence yet, or a cadence of a type (PAC, IAC, HC, DC, evaded) in a key, arriving at a key segment. A passage spans several key segments, so this would be the first layer whose hypothesis extends while the one it reads opens a new segment, which the shared links already allow (see `layers-in-the-engine.md`).
- **Its alternatives are the ways a cadence can be heard over one key reading.** Each key hypothesis fixes the chords and their keys, so a cadence hypothesis cannot choose between a half cadence in the home key and a perfect authentic cadence in the dominant key: those are two key hypotheses already. What it can hold apart, over one key reading, is:
  - whether a root-position dominant ends a phrase (a half cadence) or leads on to its tonic;
  - whether an arrival on a tonic is a cadence or a passing tonic within a phrase, and so where the next passage begins;
  - whether a cadence that fails to arrive is evaded and still expected;
  - whether a key area confirmed by a cadence is a modulation or a tonicization, which depends on whether the music goes on in the new key or returns (Kostka, Payne and Almén 2023, p. 256).
- **It reads the key layer's segments,** as the cadence detector does now, and its rules judge them by the definitions the detector cites (Caplin 2024; Kostka, Payne and Almén 2023, pp. 145–149).
- **Later music decides between readings through the combined score.** Each reading of a passage expects something of what follows: a half cadence a new phrase, an evaded cadence its repetition, a modulation further music in the new key. Rules score those expectations as the music arrives, never more than two quarter notes ahead. The beam then prefers the lineage whose cadence reading the music confirmed, and since every cadence hypothesis reads one key hypothesis, the key hypothesis of a confirmed reading rises with it. No key hypothesis is edited.
- **It would take over the cadence-like key rules.** `key.cadential_confirmation`, `key.unconfirmed_departure` (its cadence test), `key.six_four_tonicization` and `key.phrase_close` each judge a cadence from inside the key layer. A cadence layer that scored the same evidence beside them would count it twice, so each would be tested for replacement by the layer's rules.
- **Its cost** would be a third store and step per slice, and places in the beam: the beam would hold cadence hypotheses, and readings of one key hypothesis that differ only in their cadence would take places from key hypotheses in other keys, as rival basses did (`layered-search.md`). A limit on key hypotheses in the beam, like the limit on chord hypotheses, would be needed.

## What was measured

The layer could only change which key is believed where a cadence is being heard. So the question was whether the key errors and the changes of the key held at the moment happen at cadences. Two kinds of cadence were used: those the detector finds in the readings held at the moment, and the analysts' own cadence labels and phrase endings (DCML's cadences in MPS and BPS, fermatas in the chorales, TAVERN's phrase marks).

**The changes of best hypothesis are not at cadences.**
- **The key held at the moment changes 12,298 times;** 9,233 of these are changes of best hypothesis, the near-tie flips.
- **30.5% of those flips** fall within a window from two quarter notes before a cadence's arrival to four after. **33.2% of all frames** fall in such windows, so the flips are no more common there than anywhere else. In MPS, whose cadences are labeled by type, 29.2% of flips fall in the windows against 39.7% of frames.
- **Few flips have the shape of a half cadence against a cadence in another key.** In 13% of flips, one hypothesis reads the chord as V and the other as I. Same-chord flips where both hypotheses read the chord as diatonic, in two keys, make up 42%, and flips between an applied chord and a diatonic one in another key make up 18%.

**The key errors do not begin at cadences.** A wrong-key run is a stretch of consecutive frames on which the top reading has one wrong key.
- **Runs of two bars or more** cover 152,334 frames. 34% of them begin within eight quarter notes before a cadence, or two after. Half of all frames (49.5%) lie that close to one.
- **The dominant and subdominant runs** are no different (40% and 37%), nor are they in MPS (51% against 58%) or BPS (26% and 36% against 37%).
- **Measured against the analysts' cadences alone,** long runs in MPS begin near a labeled cadence 17% of the time, against 46% of frames.
- **The reading held at the moment** shows the same thing: its long wrong-key runs begin near a cadence 32% of the time.
- **Errors that later music corrects** (the key held at the moment is wrong and the top reading right) fall in the cadence windows 24% of the time, against 33% of frames.

**At the analysts' cadences, the key held at the moment is already right.**
- **It is the analyst's key** at 95% of DCML's 562 perfect authentic cadences and 87% of their 415 half cadences.
- **A half cadence heard as a cadence in the dominant key,** or a cadence in the dominant key heard as a half cadence in the home key, happens 37 times in 1,216 typed cadences (3%). In 25 of them the top reading is still wrong, so the music that follows did not decide them either.
- **Where the key is wrong at a cadence,** the analyst's key is offered by layer in most cases (49 of 54 half cadences, 22 of 28 perfect authentic cadences).

**The exceptions are small.**
- **Brief key errors at the chorales' fermatas.** Wrong-key runs shorter than two bars begin at a fermata 69% of the time, against 57% of frames, and they cover about 17,000 frames, mostly in the relative, subdominant and dominant keys. `key.phrase_close` already judges the chord at a fermata.
- **TAVERN's dominant-key runs.** They begin near a cadence 73% of the time, against 67% of frames, over 6,200 frames.

## Conclusion

The layer was not built. The flips and the sustained key errors it was meant to resolve arise within phrases, away from cadences, and at cadences the key held is already right 87 to 95% of the time. A cadence layer revises the key only where it hears a cadence, so it cannot reach most of these errors. The earlier tests point the same way: cadence evidence added to the key layer moved key accuracy by less than 0.1 (branches `pac-transition`, `pac-departure`, `pac-departure-b2`).

The flips are better sought where they happen: same-chord flips between two diatonic readings in two keys, and flips between an applied chord and a modulation, which the fixed per-chord terms decide (`function.diatonic_preference`, `key.modulation` and the resolution rules). A cadence layer may still be worth building for other ends: to give each cadence a cited reading with alternatives and a trace for teaching, or to improve cadence detection itself. Neither of these would change the key figures.

## A layer of phrase functions (round 13)

Round 13 asked again whether a layer above the key layer should be built, now reading each chord's role in the phrase (tonic, pre-dominant, dominant, the cadential six-four, the cadential arrival), with alternatives held side by side. It was tested cheaply first, on `tune` against round 12's figures, and it was not built. The probes are `bench --oracle role | cadence-full | sixfour` (branch `r13-oracle`) and `harmo probe-syntax` (branch `r13-syntax`); see [commands.md](../commands.md#probes).

**Perfect knowledge of roles would pay, but mostly as knowledge of the key.** Each oracle reads the ground truth and only bounds what such a layer could do. Best weights, with 95% intervals:
- **Every chord's role** (`role`, weight 0.5): full +8.88 (+8.10 to +9.70), key +9.34, chord +2.15. Of the 119,000 frames gained, 118,000 are key errors. Once the chord is known, its role in a key nearly fixes the key, so this bounds knowing the key rather than knowing functions.
- **The analyst's whole reading from four quarter notes before each labeled cadence to one after** (`cadence-full`, weight 4): full +3.99 (+3.44 to +4.55), full eq +2.84, key +1.77, chord +2.77. The gain is spread over inversions, roots a third apart and sevenths near the cadence, which a judgment of role does not settle.
- **The cadential six-four alone** (`sixfour`, weight 4): full +1.88 (+1.65 to +2.11), full eq +1.53. About half of it is the key that the six-four confirms, and the rest is matching whichever of I64 or V the analyst wrote.
- **Every oracle cut coverage where the analysts disagree:** keys offered by layer on `agreement-tune` fell 20.6 points under `role` and 6.3 under `cadence-full`, since rewarding one analyst's reading pushes out the other's.

**Phrase syntax favours the engine's wrong key more often than the analyst's.** On the 1,552 sustained wrong-key runs (166,229 frames), each reading's chords were read as roles in its own key and checked against Kostka, Payne and Almén's chart of progressions (2023, ch. 7):
- **Overall the two are equally syntactic:** moves against the chart make up 10.1% of the analyst's moves and 9.9% of the engine's, and the engine's reading has more cadential arrivals (441 against 275).
- **Where the engine keeps a key the analyst leaves** (40,567 frames), the analyst's reading is the more syntactic: 6.0% against 15.0% of moves against the chart, and 118 cadential arrivals against 26.
- **Where the engine leaves a key the analyst keeps** (93,613 frames), it is the reverse: 12.2% against 6.7%, and 94 arrivals against 359. A V–V7/V–V that the analyst hears as a tonicization makes a cleaner V7–I in the dominant key.
- **Between keys a fifth or a third apart** the roles shift together, and neither reading is clearly the more syntactic.

A layer that rewarded well-formed progressions and cadences would therefore favour the analyst on roughly 10,000 to 13,000 frames and the engine's modulations on 30,000 to 44,000, as round 11's cadence rules did.

**The cadential six-four is mostly a convention, and its key evidence is already scored.**
- **The analysts mostly write I64 then V:** MPS 653 against 8 and ABC 597 against 36, but TAVERN 235 against 188. Where the analyst writes I64 the engine agrees on 71% of frames, and where the engine writes I64 against an analyst's V, half the frames are TAVERN's. Both labels give the chord a dominant function and are correct (Kostka, Payne and Almén 2023, p. 135), so a layer of roles reads them alike and cannot choose between them.
- **`key.six_four_tonicization` already scores the key a cadential six-four confirms:** switched off it costs 0.1 full, and at weights 1 and 2, against 0.5, full moves by less than 0.05.

**Half cadences against cadences in another key remain rare:** 43 of DCML's 1,216 typed cadences in the readings held at the moment, against 37 in round 8, and the key held is the analyst's at 95% of perfect authentic cadences and 94% of half cadences.

**Conclusion.** What a role layer could add beyond the existing key and function rules is the key, and the evidence it would score, the syntax of progressions and cadences, points toward the engine's errors as often as away from them. Telling a tonicization from a modulation depends on what the music goes on to do, which progressions within the area do not show. The layer is not built for accuracy. It may still be worth building to give cadences cited readings with alternatives and traces for teaching, which would change no figure.

## Cadences and phrases in the analysis output

Tools for teaching want each cadence and phrase ending with its alternatives and the rules behind it, which the measurements above say a layer in the search would not pay for in accuracy. So cadences and phrase endings are judged by readers that run after the search, over the key layer's hypotheses, and change no score. They keep what the design asked of a layer:
- **Alternatives from the beam.** At each cadence's arrival, every hypothesis in the beam two quarter notes later is judged as the top reading is, and each distinct cadence reading it implies (another type, another key, or none) is offered with its score gap, as offered readings are. A half cadence in the home key against an authentic cadence in the dominant key is offered this way when two key hypotheses hold them.
- **Alternatives within one key reading.** Where a root-position dominant triad arrives on a strong beat and goes on to its tonic, it may have ended a phrase with a half cadence, the tonic beginning the next phrase, or led to an authentic cadence (Caplin 2024, p. 23, n. 70; p. 191). Both readings are offered, the authentic cadence first, and the cadence is marked interpretive.
- **Revision without look-ahead.** No judgment reads more than two quarter notes ahead. The cadences of the reading held at each moment are kept beside those of the top reading, so the output shows which cadences later music revised away or in.
- **Traces.** Each cadence lists the `cadence.*` rules that decided it and what each found, and an alternative of no cadence names the rule that rejected one.

Phrase endings are placed the same way, by `phrase.*` rules weighing the cadences of a reading, fermatas, the gaps after melody notes, and the lengths and metrical placement of phrases (Temperley 2001, ch. 3), with nearly as good placements offered and marked interpretive. Grouping phrases into periods was left out, because none of the labeled corpora marks periods, so it could not be measured. [commands.md](../commands.md#analyze) shows the output, and [measures.md](../measures.md#cadence-detection) the measures.
