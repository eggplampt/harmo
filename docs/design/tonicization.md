# Tonicization and modulation: an ambiguity the listener holds

This record describes how the engine decides between a tonicization and a modulation, what was measured about it, and the decisions taken. The probe behind the figures is on branch `tonicization-probe` (commit 342c573). Figures are on `tune`, with `agreement-tune` in brackets, on the round 8 rules (commit 8b9f243).

## The question

The key held at the moment (the key of the best hypothesis in the beam two quarter notes later) changes 0.22 times per bar, against the analysts' 0.10. The top reading, traced back from the end, changes 0.09 times per bar. So the excess belongs to the reading at the moment: the best hypothesis switches between rivals that the later music then decides between.

The sources agree that the distinction is not always clear:
- **It depends on what follows.** A chord that tonicizes vi is heard as V/vi because the music goes on in the main key and closes there; had it gone on in the new key, it would be a modulation (Kostka, Payne and Almén 2023, p. 256).
- **It is not clearly defined, nor meant to be.** The time spent in the new key, a cadence there and consistent accidentals persuade a listener of a modulation, and different listeners hear the same passage differently (pp. 298–299). Short modulations that return at once might more properly be called tonicizations (p. 315).
- **A modulation is long, has a pivot chord and is confirmed by a cadence;** a few chords in a new key in mid-phrase are usually heard as a tonicization (Burstein and Straus 2016, p. 374).
- **It is a synchronic ambiguity.** In a brief move to another key's collection, the key-profile rule favours a change of key while the modulation rule discourages it, so the two analyses score about equally (Temperley 2001, p. 222). Temperley offers the hierarchy of keys as the other account of the same passages.
- **Tonal clarity can be measured** by the ratio of the probabilities of the two most probable keys (Temperley 2007, pp. 116–118).

## What was measured

**The changes happen between near-tied keys.**
- **The rival is close.** At a change of best hypothesis, the old key's best hypothesis lies at most 0.25 below the new leader in half the changes, and at most 0.5 in 72%. 93% of all changes of the key held fall on a frame where the best hypothesis holding another key lies within 1.0 of the best.
- **The changes are informative on balance.** A change of best hypothesis moves to the analyst's key 51% of the time and away from it 28%. Charging a new key area more while it is unconfirmed (`key.unconfirmed_departure`'s provisional share at 1, 2 and 3) cut the changes to 0.21, 0.18 and 0.17 per bar but lost full (-0.23, -0.43, -0.88) and, beyond 1, key now. Changing `key.modulation` to 1.25 or 0.75, or scoring an applied chord's measure fully against the key it tonicizes, lost full or key too (see the table in the report of this round).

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
- **The two readings stay rival hypotheses rather than one reading with an open scope.** The engine's search already keeps both hypotheses and lets later music promote one, which is how it revises (`layers.md`). Each keeps its own trace, which is what shows the evidence for each side. A single reading with an undecided scope would still need a label in one key at each moment, and its scores would be the two hypotheses' scores again.
- **No rule holds a key against a near-tied rival.** Every way of making a new key cost more at the moment cut the changes and lost accuracy, because the changes move toward the analyst's key more often than away from it. Stability is therefore measured on the settled key, beside the key held at every moment.
- **The per-chord terms are left as they are.** They cancel between the two readings of a tonicization, and the evidence that separates them, the profiles, already accumulates over time.
- **The beam keeps no places for rival keys.** Keeping the best hypothesis of each of the first 4 to 16 keys within a margin (branch `tonicization-key-reserve`, commit d41a86d) raised keys offered by layer on `agreement-tune` by about 0.2 points at an equal number offered, with intervals that include zero, and cost 0.05 to 0.09 key now. The beam already holds about ten keys at each slice. The analysts' keys that go missing were pruned 2.6 to 5.3 below the best, beyond the key offer margin: the rules score them too low, and the beam is not too crowded to keep them.

## Measures added

`bench` and RESULTS.md report, for the key held at the moment:
- **the share of frames whose key is open,** at several margins, and how often the key held is right when open and when settled;
- **where the open frames fall** on sets with two analyses: the share open where the analysts' keys differ, by class, and where they agree;
- **settled key changes per bar,** counted between settled frames only, beside the analyst's, the key held at every moment and the top reading.

The [checks for keeping a change](../measures.md#keeping-a-change) then judged a change by settled key changes, the key changes counted between moments not marked open, against the analysts' rate, alongside full.

## A dominant held at length (round 22)

A dominant held at length, as in a half cadence prolonged by a standing on the dominant, prolongs dominant harmony in the home key (Caplin 2024, p. 38; the half cadence ends on V, Kostka, Payne and Almén 2023, p. 147). Round 22 asked whether the engine should therefore hear such a dominant as staying in the home key rather than as the tonic of the dominant key. Round 8 had tried a related tie rule and rejected it: its errors were symmetric, about 50,000 frames each way, and it traded dominant-key errors for subdominant ones. The figures below are on `tune` against round 22's base, and the trials are on branch `r22-held-dominant`.

**The frames at stake are few, and the reverse error is as common.** `harmo probe-runs` lists the frames by the analyst's and the top reading's labels. Counting, from the onset of each of the analyst's dominants (V, V7 in any inversion, or a tonic six-four), only the frames once it has lasted 2, 4 or 8 quarter notes:
- **The engine already hears most held dominants in the home key:** 149,486, 76,586 and 35,164 frames.
- **It hears them in the dominant key on 6,278, 2,914 and 1,026 frames,** of which it reads the chord as the tonic there on 3,526, 1,482 and 450. In `diagnose` these are the `key: dominant` errors "M:V vs M:I" (5,120 frames sustained and 1,282 brief, at any length).
- **The reverse is about as common.** Where the analyst holds the tonic (I or I6) of a key, the engine reads it as V of the key a fifth below on 3,911, 1,393 and 264 frames. These are `diagnose`'s `key: subdominant` errors "M:I vs M:V" (5,668 sustained, 2,512 brief), since the kind names the engine's key relative to the analyst's.
- **A rule for held dominants puts right frames at risk.** Where the analyst holds the tonic of a key reached from the key a fifth below, as after a modulation to the dominant, the engine has the key right on 18,546, 7,920 and 3,243 frames. A held major triad sounds the same in both cases.

So the best a rule could gain is about 0.5 key points at a length of 2 and 0.2 at 4, if it lost nothing.

**Favouring the home key of a held dominant lost accuracy in both forms tried.**
- **Rewarding the reading of a chord as V, V7 or I64 of its key** once its segment has lasted L quarter notes (a probe in commit 2996ec0), at weight 0.1 a quarter note, changed full by -0.30 (-0.49 to -0.12), -0.20 (-0.34 to -0.06) and -0.12 (-0.25 to -0.01) at L of 2, 4 and 8, with key flat (+0.01, -0.02, +0.00). Weights of 0.25 and 0.5 lost 0.53 to 6.24 full, and requiring the segment before to be in the same key did no better. At L = 2 it turned 1,692 frames of held dominants to the analyst's key and 508 away, but held tonics lost 932 and gained 328, and frames elsewhere lost 4,497 and gained 4,090. Full lost more than key, since the reward also kept a dominant segment going over the tonic that followed it.
- **Rewarding the key, whatever chord a hypothesis names,** where the last L quarter notes spell that key's dominant triad or seventh chord (the trial rule `key.held_dominant`, off by default), changed full by -0.22 (-0.38 to -0.08), -0.14 (-0.27 to -0.02) and -0.13 (-0.24 to -0.03) at weight 0.1 and L of 2, 4 and 8, and key by -0.27 (-0.45 to -0.08), -0.16 (-0.33 to -0.00) and -0.14 (-0.27 to -0.01). Higher weights lost 0.37 to 7.77 full. At L = 4 it turned 548 frames of held dominants right and 60 wrong, but held tonics lost 416 and gained 128, and frames elsewhere lost 6,576 and gained 4,180, mostly where the engine had heard the move to the dominant key correctly. On `agreement-tune`, keys offered by layer rose 0.35 (+0.00 to +1.07) at L = 8, at an equal number offered, but with full falling the coverage path of the accuracy check is closed.

Neither form passes the accuracy check, so the later checks were not reached. For the record, the second-analyst check would not have asked for a gain against the second analyst: on `tune` the engine departs into the key a fifth above 3.3 times as often as the analysts do from each other (1.5 to 6.9).

**Conclusion.** Holding a dominant at length does not tell a half cadence prolonged in the home key from an arrival on the tonic of the dominant key, since both sound the same triad for as long. Where the analyst holds a dominant for two quarter notes or more, the engine already hears it in the home key 24 times as often as in the dominant key, and what separates the rest is what follows, which the per-chord terms and the profiles already weigh. As round 8 found, the rule trades dominant-key errors for subdominant ones. The trial rule stays in the code switched off.

## Key timing (round 23)

Round 23 asked whether the sustained key errors, about 11% of `tune`, come from hearing a change of key too late or too early, and what would tell an early change from a late one. Figures are on `tune` at the start of round 23 (commit a0c3371), from `harmo probe-key-timing` and `harmo probe-area-evidence`.

**Few of the errors are misplaced boundaries.** A key area here is a stretch over which the main analyst's key stays the same, applied chords included. Of the 151,735 frames of sustained wrong-key runs:
- **Short areas passed over, about 40,000 frames (3.0%).** The analyst modulates to an area of a median 9 to 14 quarter notes, and the engine stays in the key around it, or moves straight to the key after it.
- **A change where the analyst tonicizes, 39,881 frames (3.0%),** inside long areas, worst in `haydnsun`, `tavern` and `abc_dcml`.
- **A change heard but placed late or early, about 16,600 frames (1.2%).** The top reading's boundary lands a median 12 quarter notes after the analyst's, or 13 before.
- The rest are other keys, mostly brief.

The two largest kinds are of about the same size and point in opposite directions, so the engine hears key areas at the wrong grain rather than with a bias toward changing or staying. In about two thirds of the wrong frames the analyst's key is offered by layer from the beam two quarter notes later, so the search holds it and the rules rank it lower, even in the top reading traced back from the end.

**Experts place a shared change close together.** On the pieces with two analyses, where both analysts make the same change of key, the second places it a median of 1.5 quarter notes from the main analyst, 6 at the 90th percentile. On the same pieces the engine's late runs last a median 16 quarter notes. Expert practice explains little of the error.

**Where analysts place a change, and when the evidence arrives.** Kostka, Payne and Almén place a common-chord modulation at the pivot, one chord before the first chord that sounds more natural in the new key, and the pivot "does not signal the modulation" (2023, pp. 304, 313). The evidence that does arrives later: accidentals of the new key, then the time spent there and a cadential six-four or V/V in it (p. 299), and last an authentic cadence (Burstein and Straus 2016, pp. 368, 374; Caplin 2024, p. 591). Whether the music then returns can turn even a cadence in the new key into a half cadence of the old (Caplin 2024, pp. 121–122). Temperley's key finder places changes by tracing its best analysis back from the end, and notes that the new key is often recognized only "a few seconds later" (2001, pp. 189, 200). The engine does the same: a listener cannot place the pivot as it sounds, and the top reading places it in hindsight, as allowed.

**No evidence a listener has separates the analysts' short modulations from their tonicizations better than the engine does.** For 4,731 short analyst modulations and 5,010 analyst tonicizations, the engine tells the two apart with a balanced accuracy of 75.8%. Features counted from the start of a passage over what has been heard (the new tonic reached twice or more, four or more changes of chord, a V–I in the new key with the tonic on a strong beat, a cadential six-four, a fermata on the new tonic, a predominant before the dominant, the old tonic's share, the new key's distinctive tones) reach at most 64.6% alone and 66.5% in pairs. Counted within the analyst's own passage they reach 76 to 81%, but that uses where the analyst ends it. On every feature that separates the two, the engine's errors lie on the side where the feature agrees with the engine: tonicizations it hears as modulations have more cadences in the new key than those it gets right (31% against 12%), and modulations it misses have fewer (24% against 54%). A rule that rewarded these features would push the errors further. The strongest cue, whether the music goes on to a third key (74.7%), is known only afterwards, and its causal form, `key.brief_return`, lost accuracy in round 11.

**Part of what remains is a habit of labelling.** In `tavern` and `haydnsun`, long tonicizations by chords other than V and vii°, such as a passage in E♭ in C minor over 18 quarter notes with six arrivals on its tonic and a cadence, carry most of the frames lost there.

**Conclusion.** The target was not pursued further with a change of the key rules. The errors are not of timing, and the evidence that would move them is either already weighed or points the engine's way.

## Tonicization in full eq (round 24)

Since the sources draw no firm line between a tonicization and a short modulation, round 24 asked full eq to credit either reading where the two name the same chords from different keys, as the applied equivalence already did for the applied chord itself, and to credit the key layer likewise. Strict full is unchanged. The conditions were written from the sources before any measurement, and `Credit::Tonicization` in `src/bench/equivalence.rs` gives them with their citations:
- **The chords that count** are those written relative to the tonicized key: chords applied to it, and its tonic reached from a root-position dominant applied to it, an authentic cadential progression there (Caplin, *Cadence*, pp. 23–24, 44; p. 121, note 198). A tonic reached from V65/V or a leading-tone chord is a half cadence of the main key.
- **Either reading counts unless the modulation is confirmed:** a cadence in the new key with more music in that key after it (Caplin, pp. 588, 591, 121–124; Kostka, Payne and Almén 2023, p. 256; Burstein and Straus 2016, pp. 374, 380). A modulation reading of a tonicization always counts, since a listener may hear one (Kostka, Payne and Almén 2023, pp. 298–299, 312).

Figures are on round 23's rules (commit 1719403), with the equivalence against the same measure without it (`--without-equivalence tonicization`), and 95% intervals from resampling pieces:

| set | full eq | key eq | gap to the target where the analysts agree, full eq |
|---|---|---|---|
| `tune` | 72.7 → 73.1 (+0.44, +0.34 to +0.55) | 86.1 → 87.3 (+1.22, +1.01 to +1.45) | 13.7 → 13.5 |
| `agreement-tune` | 80.1 → 80.4 (+0.33, +0.18 to +0.50) | 92.1 → 92.8 (+0.70, +0.43 to +1.09) | 11.8 → 11.6 |
| `test` | 70.5 → 71.1 (+0.65, +0.25 to +1.10) | 86.3 → 87.7 (+1.47, +0.73 to +2.23) | 15.7 → 14.8 |

Key eq without the new equivalence already lies about three points above key (83.2 on `tune`), from the frames that the applied equivalence credits. The gap is the target less the share of frames where the analysts agree on which the top reading gives their reading, both under full eq; the equivalence raises both, since it applies between analysts too.

**The sources expect more disagreement than the analysts show.** Kostka, Payne and Almén write that listeners "frequently will disagree" over whether a passage modulates (p. 312). Yet beyond what the applied equivalence already credits, the analyst pairs differ in this way on 408 frames of `agreement-tune`, 2.5% of the frames where they differ under the other equivalences and 0.23% of the frames both label, all of them in the Mozart sonatas; the pairs of Bach chorales and of TAVERN never do. The engine is credited on 0.32% of the same frames, somewhat more often. The two analysts of a corpus may share conventions, so their agreement may understate how far listeners differ; the figures cannot tell.

## Open questions

- **Near ties inside long key areas** (being investigated). A fifth of the frames deep inside long analyst key areas are still open, and the key held is right on 60% of them. The rival there reads the moment as a common chord in 46% of these frames, as a different chord in 22% and as the other side of a tonicization in 29%. Earlier cadence probes found these errors away from cadences (`cadence-layer.md`).
- **Which margin.** The interpretive margin is calibrated on whole readings at one match in twenty. Keys at the same gap match an analyst more often, so the key mark is stricter than that level; RESULTS.md gives the open share at 0.5 and 2 as well.
