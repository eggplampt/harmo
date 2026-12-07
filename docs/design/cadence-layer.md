# A cadence layer: design and why it was not built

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
