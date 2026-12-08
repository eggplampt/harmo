# Keys inside keys (round 30)

This record follows proposal 3 of [cognitive-review.md](cognitive-review.md#3-keys-inside-keys): a key reading that holds a home key, an optional region inside it and an optional applied chord inside that, so that V/V for one chord, a short turn to the dominant and a confirmed modulation are one structure at three depths. Round 30 made the two cheap first experiments the review asks for: a probe that bounds the offers such a reading could gain where experts differ, with no search change, and a trial of the one new cost it implies, a free return to the key around a brief area. Nothing was kept in the engine. The figures are from branch `r30-nested-keys`, on the engine of `round30` (52671f7: full 59.9 and full eq 73.7 on `tune`).

Terms, for a reader new to the project:
- **Final reading:** the engine's reading of the whole piece, after the last note. **Reading at the time:** what it believes two quarter notes after a moment.
- **Key area:** a run of the final reading in one key. An applied chord such as V/V does not end one.
- **Both offered:** where two experts' keys differ, how often both keys are among the keys the engine offers (by layer, from the beam two quarter notes after the moment).
- **Rewrite:** writing a region of the final reading at another depth: a run of chords applied to one key as a change into that key, or a key area as applied chords in the key around it.

## Summary

- **The rewrites that a nested reading could add are mostly offered already.** On `agreement-tune`, where the experts' keys differ, both keys are offered on 72.9% of the frames. Adding the rewrites that full eq already credits (applied chords, and brief unconfirmed areas that return at once) raises that to 74.0%; adding every area that returns to the key before it, of any length, to 76.1%. Tonicization against modulation, the class the proposal names, goes from 80.5% to 82.0% and 83.7%, not to 100%: the final reading has neither expert's key on 11.9% of that class's frames, and where it has one, the other is usually offered already.
- **Only rewriting every area as its neighbours' keys gives a large bound,** 90.4% overall and 90.8% for tonicization against modulation, but it adds 0.90 keys to every frame. That is offering the key before and after each area, which needs no nesting, and widening the key margin cannot reach that mean to compare it fairly (the margin stops adding keys at 2.63 per frame, where coverage is 76.2%).
- **A free return to the key around a brief area moves spoiled and corrected music together, as the review warned.** At full strength it cuts the music spoiled by later listening from 3.22% to 2.97% of `tune`, but the music corrected falls from 7.52% to 6.97%, and key falls 0.50 points [−0.74, −0.27]. At half strength nothing moves beyond noise in the final reading; the reading at the time gains (key now +0.19 [+0.10, +0.28]) but full on the joint list of offers falls on `agreement-tune`. Limited to areas no cadence confirmed, it loses full, key and full eq. All three forms are rejected.
- **A nested key representation does not deserve a full build for accuracy or offers.** The one effect worth keeping in view is on the reading at the time; it is stated at the end as a problem for a later round.

## The probe: what a nested reading could offer

`harmo probe-nested-keys` (by default on `agreement-tune`) takes every frame where two experts label the music in different keys, each pair of experts counted once, and sorts it by the class of their disagreement as `diagnose` does: **tonicization vs modulation** (one expert writes an applied chord, the other a change into the key it tonicizes), **different key, same chord**, and any other pair of labels whose keys differ. It then asks whether both experts' keys would be offered if the final reading also offered its rewrites, at three scopes:

- **as full eq:** what full eq's tonicization equivalence already credits ([tonicization.md](tonicization.md)): a run of chords applied to a key, rewritten as that key, and a key area that returns at once to the key before it without a confirming cadence, rewritten as that key. These are the tonicizations the engine's output already reports.
- **returning area:** applied chords, and any key area, of any length and confirmed or not, that returns to the key before it, rewritten as that key.
- **any area:** applied chords, and any key area, rewritten as the key before it or the key after it.

The rewrites are read from the final reading, so they use the whole piece; the figures bound what a nested reading could offer and are not a reading at the time.

| class | frames | final reading has either expert's key | both offered now | final reading and its rewrites alone: as full eq / returning / any | offered, with the rewrites added: as full eq / returning / any | keys added per frame: as full eq / returning / any |
|---|---:|---:|---:|---|---|---|
| tonicization vs modulation | 2,728 | 88.1 | 80.5 | 39.3 / 43.2 / 77.6 | 82.0 / 83.7 / 90.8 | 0.02 / 0.15 / 0.78 |
| different key, same chord | 5,856 | 89.2 | 69.6 | 5.5 / 11.8 / 60.1 | 70.0 / 72.2 / 90.3 | 0.02 / 0.08 / 0.87 |
| other, keys differ | 1,708 | 92.3 | 72.2 | 10.5 / 21.1 / 64.5 | 74.9 / 77.2 / 90.1 | 0.06 / 0.10 / 0.89 |
| all where the keys differ | 10,292 | 89.4 | 72.9 | 15.3 / 21.7 / 65.5 | 74.0 / 76.1 / 90.4 | 0.03 / 0.10 / 0.85 |
| every labeled frame | 173,857 | 92.6 | 97.2 | 90.5 / 91.4 / 96.7 | 97.6 / 97.8 / 99.2 | 0.02 / 0.09 / 0.90 |

By corpus, where the keys differ:

| corpus | frames | both offered now | offered, with the rewrites added: as full eq / returning / any |
|---|---:|---:|---|
| Mozart sonatas (`mps`) | 9,668 | 72.6 | 73.8 / 76.0 / 90.8 |
| early choral (Bach chorales) | 508 | 74.8 | 74.8 / 74.8 / 80.3 |
| When in Rome other (`wir`) | 116 | 89.7 | 89.7 / 89.7 / 100.0 |

- **The probe reproduces the bench.** Both offered now is 72.9% overall, 80.5% for tonicization against modulation and 69.6% for different key, same chord, as RESULTS.md gives them.
- **The rewrites full eq credits are nearly all offered already.** They add 0.02 keys per frame and 1.1 points where the keys differ. The engine already holds both depths of a brief tonicization in its beam, as round 8 found ([tonicization.md](tonicization.md)): the reading at the time keeps the rival key within the margin.
- **Returning areas of any length add 3.2 points for 0.07 more keys per frame than the full eq scope.** Widening the key margin from 2.5 to 2.75 adds 0.13 keys per frame and 0.91 points [+0.43, +1.46], so per key added the returning rewrite is worth about three times the margin's next key. That is the only part of the bound that is both specific to nesting and cheap; at 3.2 points it is small.
- **The large bound is not nesting.** Rewriting any area as either neighbour is offering the previous and the next key area everywhere, a near doubling of the keys offered past what the margin can reach. Most of its gain is in "different key, same chord", where the experts differ over which of two neighbouring areas a stretch belongs to; that is pivot placement ([key-split.md](key-split.md)), which full eq already credits.
- **The ceiling is the final reading's own key.** Where the experts' keys differ, the final reading has one of them on 89.4% of the frames. A rewrite of the final reading cannot reach the rest.
- **The chorales gain nothing short of the widest scope.** Their key disagreements are mostly where a phrase ends: which of two keys a cadence closes in, not how deep a turn goes.

## The trial: a free return to the key around a brief area

### What was targeted, before benching

- **Error kind.** `diagnose`'s key errors, above all the brief ones (`key: … , brief`, 55,000 frames or 4.1% of `tune`), and among the music spoiled by later listening, the shape "the key on both sides (the excursion is not taken)": 6,742 spoiled frames (0.50%), where the reading at the time took the expert's short area and the final reading did not.
- **Frames at stake.** Round 27 found the comparison at the merge decided by the cost of a later change of key for 29,208 spoiled frames (2.18% of `tune`) and 61,080 corrected ones (4.55%), `key.modulation` carrying 72% and 48% of those gaps ([spoiling.md](spoiling.md#round-27-what-makes-the-top-reading-win)). A free return changes that comparison wherever the path that took the area comes back.
- **The rule.** `key.nested_return` (off by default) repays the cost of a change of key when it returns to the key heard before an area that lasted less than `established_area` (16 quarter notes, the length `key.area_duration` and `key.brief_return` use). It reads only the hypothesis's own past segments, as `key.brief_return` does, so it stays causal. It cites Kostka, Payne and Almén (2023, p. 316; pp. 298–299) and Burstein and Straus (2016, p. 374).
- **Three forms, specified in advance, and all three tried:** **A**, free (weight 1, repaying the whole charge); **B**, half (weight 0.5); **C**, free only if no cadence or phrase ending confirmed the area (`only_unconfirmed` 1, with `key.unconfirmed_departure`'s test of confirmation).

### Results

Changes against base, in points with 95% intervals, from `bench --set tune --set agreement-tune --compare runs/round30/base.json`:

| measure | A (free) | B (half) | C (free if unconfirmed) |
|---|---|---|---|
| full, `tune` | −0.21 [−0.38, −0.01] | +0.00 [−0.11, +0.12] | −0.15 [−0.26, −0.03] |
| key, `tune` | −0.50 [−0.74, −0.27] | −0.06 [−0.19, +0.09] | −0.36 [−0.53, −0.20] |
| full eq, `tune` | −0.10 [−0.27, +0.06] | +0.03 [−0.06, +0.14] | −0.14 [−0.26, −0.03] |
| key eq, `tune` | −0.27 [−0.48, −0.07] | −0.01 [−0.12, +0.11] | −0.28 [−0.42, −0.14] |
| key now, `tune` | +0.09 [−0.06, +0.24] | +0.19 [+0.10, +0.28] | +0.03 [−0.08, +0.12] |
| full eq now, `tune` | −0.04 [−0.16, +0.08] | +0.09 [+0.02, +0.16] | −0.01 [−0.08, +0.05] |
| full, `agreement-tune` | −0.00 [−0.40, +0.38] | +0.02 [−0.24, +0.30] | −0.29 [−0.50, −0.10] |
| key, `agreement-tune` | −0.35 [−0.87, +0.17] | −0.17 [−0.56, +0.23] | −0.65 [−0.99, −0.33] |
| keys both offered by layer, `agreement-tune` | −0.09 [−1.49, +1.55] at 2.112 (2.103) | −0.11 [−0.72, +0.69] at 2.106 | +0.45 [−0.39, +1.38] at 2.113 |
| chords both offered by layer, `agreement-tune` | −0.04 [−0.37, +0.26] | −0.12 [−0.47, +0.16] | −0.16 [−0.40, +0.04] |
| full both offered, joint list, `agreement-tune` | −0.40 [−0.96, +0.04] at 2.925 (2.925) | −0.22 [−0.47, −0.01] at 2.921 | −0.15 [−0.56, +0.16] at 2.928 |
| settled key changes per bar, `tune` (experts 0.105) | +0.0116 [+0.0100, +0.0134]; distance from experts −0.0116 | +0.0026 [+0.0018, +0.0035]; distance −0.0026 | +0.0026 [+0.0018, +0.0034]; distance −0.0026 |
| share of frames open, `tune` | −0.49 [−0.69, −0.29] | −0.21 [−0.32, −0.11] | −0.09 [−0.19, +0.02] |
| full eq against the main expert, less against the second, `tune` | −0.05 [−0.21, +0.10] | −0.07 [−0.17, +0.00] | −0.08 [−0.18, +0.00] |

The mean numbers offered stayed within 0.01 of the base in every layer, so coverage is compared at an equal mean as measured.

**Spoiled against corrected** (`harmo probe-spoils --set tune --blame`, summed by `tools/inspection/blame.py`; frames of `tune`, base and change):

| | base | A | B | C |
|---|---:|---:|---:|---:|
| spoiled, all | 43,201 (3.22%) | −3,286 | −1,816 | −376 |
| spoiled, decided by later costs read alike | 29,208 | −3,592 | −1,956 | −866 |
| spoiled, the key on both sides (the excursion is not taken) | 6,742 | −3,071 | −1,360 | −502 |
| spoiled, the previous key kept late | 3,280 | −939 | −338 | −284 |
| spoiled, another key | 8,259 | +518 | +73 | +507 |
| corrected, all | 100,945 (7.52%) | −7,459 | −3,642 | −2,874 |
| corrected, decided by later costs read alike | 61,080 | −6,767 | −3,551 | −3,365 |
| corrected, another key | 31,908 | −5,723 | −2,729 | −2,765 |
| corrected, the previous key kept late | 17,644 | −1,648 | −782 | −139 |

- **The targeted spoiling falls, and twice as much correcting goes with it.** The free return removes 3,071 of the 6,742 spoiled frames where the final reading dropped the expert's short area. But every form loses about twice as many corrected frames as spoiled ones, mostly where the final reading fixed a wrong key ("another key", −5,723 for A). The free return keeps alive the paths that took a short wrong area just as it keeps those that took a right one: the same comparison corrects and spoils, as round 27 found for every charge at the merge.
- **The engine now modulates where experts tonicize.** In `diagnose` for form A, "expert tonicizes, engine modulates" grows by 2,388 frames (sustained) and 1,808 (brief), and the brief key errors to the dominant, subdominant and other keys grow by 3,256, against 2,526 fewer frames where the engine tonicized and the expert modulated. The brief key errors, the kind targeted, grow by about 4,900 frames in all.
- **Limiting the repayment to unconfirmed areas does worse, not better.** Form C repays only where `key.unconfirmed_departure` already charges, which leaves the confirmed areas, whose returns spoil most, as they were and makes unconfirmed detours still cheaper. It loses full on both sets.
- **The half form helps the reading at the time.** Key now rises 0.19 [+0.10, +0.28] and full eq now 0.09 [+0.02, +0.16], the open share falls 0.21 points, and settled key changes per bar move toward the experts' rate. The listener, offered a cheaper way home, holds a short area while it lasts and comes back without paying for it. The final reading does not change beyond noise.

### Verdict by check

| check | A | B | C |
|---|---|---|---|
| Accuracy | fails: full −0.21 and key −0.50, both falling | fails: no gain in full or in key, the measure targeted | fails: full −0.15, key −0.36 |
| No corpus harmed | passes (worst: TAVERN full −0.53) | passes | passes |
| Coverage | passes (no interval entirely below zero) | **fails:** full on the joint list falls on `agreement-tune`, −0.22 [−0.47, −0.01], at an equal mean | passes |
| Mechanism | fails: the targeted brief key errors grow | not met (no gain to explain) | fails |
| Not a convention | full eq −0.10, no gain | full eq +0.03, no gain | full eq −0.14 |
| Second expert | does not apply (no gain), and the key kinds have ratios whose intervals lie above 1; main less second is within noise | as A | main less second −0.12 [−0.24, −0.02] under full: the losses fall on the main expert |
| Stability | passes: settled changes move toward the experts' rate, open share falls | passes | passes |
| Prefix invariance | passes: a search cost on the hypothesis's own past; `HARMO_PREFIX_SET=tune cargo test --release --test prefix_invariance_test` passes with form A on | not run (same rule at another weight) | not run |

**All three forms are rejected.** The rule stays in the catalogue, off, beside `key.brief_return`, which charged the opposite and also lost accuracy (round 11, [layered-search.md](layered-search.md)).

## What it shows about a nested key representation

- **For offers, nesting adds little that the beam does not already hold.** The engine already offers both depths of the tonicizations full eq recognizes. The part of the bound that nesting would add on its own, returning areas of any length, is 3.2 points where the keys differ, and the large bound belongs to offering neighbouring keys, which is a margin question.
- **For accuracy, the free return meets the symmetry the review warned of.** Making a return cheaper is the mirror of making a departure cheaper (rounds 10 to 12), and the cost of the return is the same charge that corrects twice as much music as it spoils. A nested reading would carry that cost structure into its region level: entering a region would cost by distance, and coming back would be free, which is form A.
- **What a nested reading would change is the reading at the time.** Form B's gains are in key now, full eq now, the open share and settled key changes, the listener measures the proposal expected to move. A nested representation would hold the region and the home key in one hypothesis, so the reading at the time could name the region while the final reading wrote the same music as applied chords, without either one paying for the other. That is a reporting change as much as a search change.

**Recommendation: do not build the full representation now.** If it is taken up again, the first form should be:
- **Problem:** the reading at the time flips between a short area and the home key around it (0.22 key changes per bar against the experts' 0.10), and each flip is a change of hypothesis, not a change of depth.
- **Direction:** keep the search and the final reading as they are, and let the report of what is heard at a moment name the region inside the home key when the leading hypothesis is in a brief area that its own past entered from that key. Judge it on the stability figures and key now, with the prefix-invariance test, and leave full and full eq unchanged by construction.

## How to rebuild the figures

```
cargo build --release
harmo probe-nested-keys                                   # the probe (agreement-tune)
harmo bench --set agreement-tune --key-offer-margin 2.75 --compare runs/round30/base.json
echo '{"key.nested_return": 1.0}' > A.json                # B: 0.5; C: add "key.nested_return.only_unconfirmed": 1
harmo bench --set tune --set agreement-tune --weights A.json --params A.json --compare runs/round30/base.json
harmo probe-spoils --set tune --blame --weights A.json --params A.json > blame-A.jsonl
uv run tools/inspection/blame.py blame-A.jsonl
harmo diagnose --set tune --weights A.json --params A.json
```

`runs/round30/base.json` is `harmo bench --set tune --set agreement-tune --set test` at 52671f7. The bench outputs and probe dumps of this round are in `runs/round30/nested/`, which is not part of the repository.
