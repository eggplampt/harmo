# Tonicization and modulation: an ambiguity the listener holds

This record describes how the engine decides between a tonicization and a modulation, what was measured about it, and the decisions taken. The probe behind the figures is on branch `tonicization-probe` (commit 342c573). Figures are on `tune`, with `agreement-tune` in brackets, on the round 8 rules (commit 8b9f243).

## The question

The key held at the moment (the key of the best hypothesis in the beam two quarter notes later) changes 0.22 times per bar, against the analysts' 0.10. The top reading, traced back from the end, changes 0.09 times per bar. So the excess belongs to the reading at the moment: the best hypothesis switches between rivals that the later music then decides between.

The sources agree that the distinction is not always clear:
- **It depends on what follows.** A chord that tonicizes vi is heard as V/vi because the music goes on in the main key and closes there; had it gone on in the new key, it would be a modulation (Kostka, Payne and Almén 2023, p. 256).
- **It is not clearly defined, nor meant to be.** The time spent in the new key, a cadence there and consistent accidentals persuade a listener of a modulation, and different listeners hear the same passage differently (pp. 298–299). Short modulations that return at once are better called tonicizations (p. 316).
- **A modulation is long, has a pivot chord and is confirmed by a cadence;** a few chords in a new key in mid-phrase are usually heard as a tonicization (Burstein and Straus 2016, p. 374).
- **It is a synchronic ambiguity.** In a brief move to another key's collection, the key-profile rule favours a change of key while the modulation rule discourages it, so the two analyses score about equally (Temperley 2001, p. 221). Temperley offers the hierarchy of keys as the other account of the same passages.
- **Tonal clarity can be measured** by the ratio of the probabilities of the two most probable keys (Temperley 2007, pp. 116–118).

## What was measured

**The changes happen between near-tied keys.**
- **The rival is close.** At a change of best hypothesis, the old key's best hypothesis lies at most 0.25 below the new leader in half the changes, and at most 0.5 in 72%. 93% of all changes of the key held fall on a frame where the best hypothesis holding another key lies within 1.0 of the best.
- **The changes are informative on balance.** A change of best hypothesis moves to the analyst's key 51% of the time and away from it 28%. Charging a new key area more while it is unconfirmed (`key.unconfirmed_departure`'s provisional share at 1, 2 and 3) cut the changes to 0.21, 0.18 and 0.17 per bar but lost RN (-0.23, -0.43, -0.88) and, beyond 1, key now. Changing `key.modulation` to 1.25 or 0.75, or scoring an applied chord's measure fully against the key it tonicizes, lost RN or key too (see the table in the report of this round).

**The gap to the rival key is calibrated.** By the gap between the best hypothesis and the best one holding another key, the key held at the moment is the analyst's:

| gap | share of frames | key held right | the rival key right |
|---|---:|---:|---:|
| up to 0.1 | 3.3 (2.7) | 41 (48) | 38 (39) |
| 0.1–0.25 | 4.7 (3.9) | 45 (55) | 35 (35) |
| 0.25–0.5 | 7.5 (6.2) | 52 (58) | 30 (32) |
| 0.5–1 | 12.9 (11.0) | 62 (69) | 23 (23) |
| 1–1.75 | 16.3 (14.8) | 77 (84) | 13 (10) |
| beyond, or no rival | 55.2 (61.3) | 93 (96) | 2 (1) |

Within 1.0, the best or the rival key is the analyst's about four times in five, so naming both is a fair account of what the engine has heard. The top reading is right on 62 to 69% of these frames, against 41 to 62% at the moment: the music that follows decides many of them, as Kostka, Payne and Almén describe.

**These are the spans where analysts split.** On `agreement-tune`, 24% of frames have a rival key within 1.0. Of the frames where the two analysts' keys differ, 58% do, including 77% of "tonicization vs modulation" frames and 53% of "different key, same chord" frames. The analysts' keys differ on 14.7% of frames with a rival within 1.0 and on 3.4% of the rest.

**Leaving out the near ties, the key held changes as often as the analyst's.** Counting changes of the key held only between frames whose rival lies beyond the margin, the key changes 4,999 times at a margin of 1.0 and 6,851 at 0.5, against the analyst's 5,645 (640 and 863 against 727). The engine's settled belief changes at the analysts' rate; its excess changes are switches within an ambiguity it already scores as one.

**What decides a near tie.** Sorting the changes of best hypothesis by how the two hypotheses read the moment:
- **A common chord** read diatonically in both keys, as I in C against IV in G: 49%.
- **Different chords** in the two keys: 27%.
- **Tonicization against modulation**, the same chord applied in one key and diatonic in the key it tonicizes, as V/V in C against V in G: 20%.

In the last kind, the fixed per-chord terms cancel: `function.diatonic_preference` favours the modulation by 1.05 on average and `key.modulation` the tonicization by 0.81, and `function.dominant_resolution` and `function.applied_resolution` differ by 0.40 against 0.46. What remains is decided by the profiles (`key.segment_profile` +0.54 for the modulation, `key.context_profile` -0.30), which already weigh the music over a measure and over a decaying window. The two readings are priced as one hearing at entry, as intended, and the evidence that tells them apart arrives later.

**Near ties persist inside long key areas.** In analysts' key areas of 16 quarter notes or more, past their first 16 quarter notes, 20 to 23% of frames still have a rival key within 1.0 (15 to 17% on `agreement-tune`), and the key held there is right on 60% of them, against 92% of the settled frames there. These are the places where the music has decided for the analysts but not for the engine.

## Decisions

- **The key held at a moment is settled or open.** The key layer is open at a moment when the best hypothesis holding another key lies within the interpretive margin of the best, the same margin that marks a span `?` (1.0), so that a span open in key is also open as a whole reading. The gap is Temperley's top-two measure of clarity in the engine's log scores. No setting is added. The analysis reports, for each span, the leading key, the rival, how the two readings relate (tonicization or modulation, a common chord, other) and which rules favour each since the two hypotheses parted, so that a reader sees, for example, "V7/IV in G, or V7 in C", and why.
- **The two readings stay rival hypotheses rather than one reading with an open scope.** The search already keeps both and lets later music promote one, which is how it revises (`layers.md`). Each keeps its own trace, which is what shows the evidence for each side. A single reading with an undecided scope would still need a label in one key at each moment, and its scores would be the two hypotheses' scores again.
- **No rule holds a key against a near-tied rival.** Every way of making a new key cost more at the moment cut the changes and lost accuracy, because the changes move toward the analyst's key more often than away from it. Stability is therefore measured on the settled key, beside the key held at every moment.
- **The per-chord terms are left as they are.** They cancel between the two readings of a tonicization, and the evidence that separates them, the profiles, already accumulates over time.
- **The beam keeps no places for rival keys.** Keeping the best hypothesis of each of the first 4 to 16 keys within a margin (branch `tonicization-key-reserve`, commit d41a86d) raised keys offered by layer on `agreement-tune` by about 0.2 points at an equal number offered, with intervals that include zero, and cost 0.05 to 0.09 key now. The beam already holds about ten keys at each slice. The analysts' keys that go missing were pruned 2.6 to 5.3 below the best, beyond the key offer margin: the rules score them too low, and the beam is not too crowded to keep them.

## Measures added

`bench` and RESULTS.md report, for the key held at the moment:
- **the share of frames whose key is open,** at several margins, and how often the key held is right when open and when settled;
- **where the open frames fall** on sets with two analyses: the share open where the analysts' keys differ, by class, and where they agree;
- **settled key changes per bar,** counted between settled frames only, beside the analyst's, the key held at every moment and the top reading.

A change could be judged by settled key changes in spans not marked open, against the analysts' rate, alongside RN. This changes README step 4's acceptance rules, so it is drafted here and left for the user:

> **Stability** | settled key changes per bar on `tune` move toward the analysts' rate, or do not move away from it, while the share of frames marked open does not rise by more than its gain in key now

## Open questions

- **Near ties inside long key areas.** A fifth of the frames deep inside long analyst key areas are still open, and the key held is right on 60% of them. The rival there reads the moment as a common chord in 46% of these frames, as a different chord in 22% and as the other side of a tonicization in 29%. Earlier cadence probes found these errors away from cadences (`cadence-layer.md`).
- **Which margin.** The interpretive margin is calibrated on whole readings at one match in twenty. Keys at the same gap match an analyst more often, so the key mark is stricter than that level; RESULTS.md gives the open share at 0.5 and 2 as well.
