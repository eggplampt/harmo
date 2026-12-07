# Commands

```sh
uv run tools/prepare_corpus.py            # once: fetch corpora into data/ (about 5 minutes on a fresh checkout)
cargo build --release

./target/release/harmo analyze score.mxl          # readings, with "?" marking interpretive spans
./target/release/harmo analyze score.mxl --json   # full document: offered readings, traces, rank histories
./target/release/harmo inspect k282-3             # ground truth beside the engine's reading
./target/release/harmo labelfit                   # check every analysis's labels against the notes
./target/release/harmo bench --set tune --label my-change
./target/release/harmo bench --set test --set agreement --label my-change
./target/release/harmo bench --set tune --cadences   # also detect cadences and compare them with the labels
./target/release/harmo diagnose --set tune --set agreement-tune   # wrong frames by kind, ranked
./target/release/harmo sweep sweeps/key-area.json
./target/release/harmo results                    # regenerate RESULTS.md
```

## analyze

`analyze` takes the offer settings of `bench` (`--offer-count`, `--offer-margin`, `--offer-lag` and the margins by layer) and uses the defaults for everything else. The text output lists the top reading's spans, marking interpretive ones with `?`. When a span's key is open, an indented line follows it, such as:

```
key open, tonicization or modulation: V7/IV in G, or V7 in C (0.1 apart since m14); for G: key.modulation 1.00, ...; for C: function.diatonic_preference 1.00, ...
```

It names the key of the span's reading first and, for each key, up to three of the rules that favour it most.

The `--json` document records the offer settings once at the top, under `offer_settings`, then gives for each span:

- **`offered`:** what the bench offers for the span's first slice.
  - `beam_slice`: the slice whose beam is read.
  - `joint`: the offered readings in rank order, each with its `score_gap` below the best of that beam.
  - `keys` and `chords`: those offered by layer, smallest `shortfall` first, each with the whole reading (`held_by`) of the best hypothesis holding it.
  - Every offer has the `trace` of that hypothesis's segment covering the slice.
- **`key_status`:** whether the span's key is `open`, read from the same beam.
  - `leading_key` and `leading_reading`: the key of the beam's best hypothesis and its reading of the slice. This can differ from the span's `reading`, which comes from the best final hypothesis.
  - `rival`: present when the best hypothesis in another key lies within the key margin. It gives that `key`, its `reading`, its `score_gap` below the leader, and its `rivalry`: `scope` for tonicization against modulation, `common_chord`, `same_chord` or `different_chord`. `parted` (in quarter notes) and `parted_measure` say where the two hypotheses' readings part, and `evidence` gives each rule's share of the score gap since then, largest first, positive where the rule favours the leader.
- **`rank_history`:** the rank (1 = best hypothesis) at which the beam held the span's reading after each slice where it changed. Each joint offer has its own.
- **`pruned_alternatives`:** readings of the span that the beam held but later dropped, best first. Each history ends with `rank: null` and a `left_beam` record:
  - when it left (`slice`, `time`, `measure`) and the rank it last stood at (`last_rank`);
  - the rank of its best hypothesis among all that competed for the beam (`competing_rank`), and how far that hypothesis fell below the best (`score_gap`);
  - why: `beam_width` when the beam was full of better hypotheses, or `chord_hypothesis_width` when the beam already held as many chord hypotheses as it may, each read by a better hypothesis, and this hypothesis read another.

  A reading that leaves the beam never returns, because every hypothesis descends from one in the previous beam.
- **`rank_histories_by_layer`:** the same kind of history for each layer's own part of the span's reading, in that layer's ranking. Under `chord` are its chord and the bass the span ends with, which gives its inversion; under `key`, its key and function. A chord's bass can change while its segment is open, so a chord reading may first be held some slices after the span begins, and may return after it left.

## labelfit

`labelfit` checks the labels against the notes, independently of the engine. A label's **fit** is the share of the notes' sounding time, summed over voices, that belongs to its chord tones. The command reports the fit by set and lists, ranked by frames at stake times the gain in fit:
- **Moves in time:** runs of labels that fit markedly better a beat or one to eight bars earlier or later, as when an analysis numbers a pickup as m1 or leaves out an ending.
- **Other keys:** runs of labels whose figures fit markedly better read in another key, as when an analysis names the wrong key or leaves out a change of key.
- **Meters:** analyses that place labels past the end of their bar, as when the analysis and the score disagree on the meter.

Naming the parallel key leaves every chord, and so its fit, unchanged, so the lists above cannot see an analysis that keeps "g:" over the I, IV and vi of G major. A separate list, ranked by frames, gives the **runs in the other mode:** runs of labels whose chords belong to the parallel mode of the key they name. A chord belongs to a mode when all its tones lie in its scale (the major scale, or natural minor with the leading tone). V, viio and chromatic chords such as applied chords belong to both modes or neither and say nothing. A run is listed only when no chord of the named mode interrupts it and it holds the parallel mode's tonic and at least one other of its chords, so a few borrowed chords inside a clear key are not listed. Many runs are analytic choices rather than errors: a minor passage written in the major key with iv, bIII and bVI, or a modal madrigal written in minor with a major final.

`--piece TEXT` prints the fit of each key span and measure of the matching pieces, with each measure's fit when its labels move by up to two bars, and `--measures FIRST-LAST` prints each label there beside the pitch classes that sound. Many candidates are not errors: a unison passage, a pedal or a repeated phrase can fit better elsewhere by chance, so check each against the score before correcting it. To test a correction, write the ground truth into a copy of `data/` with `uv run tools/prepare_corpus.py --data DIR` and pass `--data DIR` to `labelfit` and `bench`.

## bench

`bench` prints accuracy by set, the change against the previous run (`runs/latest.json`, or `--compare FILE`), and AugmentedNet's published numbers where they apply. Each run is saved to `runs/`. To try different weights, pass `--weights FILE` with a JSON object of rule ids and weights; a weight of 0 switches a rule off. To try different parameter values, pass `--params FILE` with a JSON object keyed by `<rule id>.<parameter name>`, such as `{"key.context_profile.half_life": 24}`; either file accepts either kind of key. `--key-parents 2` lets each new segment also open after the best hypothesis in another key than its best parent's (see [Search](search.md)); it is off by default. A sweep's `grid` and `base` take parameter keys too, so `harmo sweep` varies parameters the same way it varies weights. `harmo rules` lists every parameter with its default and provenance.

## Probes

Probes from rounds 11 to 14 study how later evidence revises key errors, what a layer of phrase functions could add, and what hearing every change of chord would buy. None is part of the benchmark.
- `harmo probe-evidence --set tune` prints one JSON line per sustained wrong-key run of the top reading: how it relates to the analyst's key area, the cadences labeled or detected after it, and the score gap to the best hypothesis holding the analyst's key, slice by slice until that hypothesis leaves the beam, with each rule's share of the gap.
- `harmo bench --oracle cadence --weights FILE`, with `probe.oracle_cadence` weighted in `FILE`, rewards hypotheses that read the main analyst's key at labeled cadences and phrase endings. It reads the ground truth, so it only bounds what such evidence could do. `--oracle typed` uses typed cadences alone, and `--oracle position` rewards any reading whose own chord at a labeled cadence is its tonic, or its dominant at a half cadence or phrase ending. `harmo probe-oracle` tallies the frames it gains and loses by their distance from the nearest cadence.
- Three more oracle modes (round 13) bound a layer that would judge each chord's role in the phrase:
  - `--oracle role` rewards, at every slice, a chord whose role in the hypothesis's own key (tonic, pre-dominant or dominant) is the role of the analyst's chord in the analyst's key. A chord applied to V counts as pre-dominant, another applied chord takes its role toward its target, and a tonic six-four counts as dominant.
  - `--oracle cadence-full` rewards the analyst's whole reading, as full scores it, from four quarter notes before each labeled cadence or phrase ending to one quarter note after it.
  - `--oracle sixfour` rewards the analyst's whole reading where the analyst labels a cadential six-four, as I64 followed by V or as V over a six-four; `--oracle sixfour-numeral` rewards there the analyst's Roman numeral in whatever key the hypothesis reads.

  For these modes `probe-oracle` scores the full reading rather than the key, covers every piece, and tallies the frames on the rewarded slices apart.

- `--oracle boundary` (round 14), with `probe.oracle_boundary` weighted in `FILE`, bounds what perfect segmentation would buy. It is a chord-layer rule, so it never sees a key: it rewards a hypothesis for opening a new chord segment within a sixteenth note of each change of the main analyst's root, once per change, whatever chord the segment holds. `--oracle boundary-chord` rewards a new segment at each change of root, quality or inversion instead. Either mode with `-both` added (`boundary-both`, `boundary-chord-both`) also charges a new segment that opens within a sixteenth of no such change, so that it bounds missed and false changes together. For these modes `probe-oracle` tallies the chord and full frames gained and lost under a missed chord (a change of the analyst's root with no change of the top reading's root within a sixteenth note), from the change to the analyst's next change of root, and elsewhere. It also gives how many missed chords the top reading hears once the oracle is on, what it holds on their frames before and after (the chord right, only the root right, or the root wrong), and how many of its root changes the analyst does not mark.
- `harmo probe-syntax --set tune` (round 13) prints one JSON line per piece. For each sustained wrong-key run it gives the analyst's and the top reading's chords as roles in their own keys (tonic, pre-dominant, dominant, cadential six-four, submediant, mediant, applied, or off the chart of progressions), with the moves against Kostka, Payne and Almén's chart and the root-position V–I arrivals, metrically strong or prepared by a pre-dominant. It also lists each cadential six-four of either reading, written as I64 or as a V over a sounding six-four, with how the other reads its frames, and, for each cadence DCML labels by type, the detections matched to it and the chord each reading holds there.
- `--defer-change QUARTERS` (round 12 probe, off by default) leaves the `key.modulation` charge for a change of key out of pruning until the change has lasted that many quarter notes; with `--defer-departures` the departure rules' charges are deferred too. Only which hypotheses the beam keeps changes: stored scores, the beam's order, the final ranking and every reported score keep the charges. `probe-evidence` also gives, for each run, the gap of the best dropped continuation of the analyst's key and of the beam's worst kept hypothesis where that key was lost (`prune`), and when the top reading first takes the analyst's key within the area (`top_enters`).

## diagnose

`diagnose` runs the same evaluation and assigns every frame the top reading gets wrong to exactly one kind, ranked by frames lost, for each set and its subsets:
- **Where the analysts agree, or there is only one:** key errors by relation (relative, dominant, subdominant, parallel, tonicization against modulation split by which side tonicizes, other), each sustained or brief; then, in the right key, a root a third, fifth or step away, a function (applied or not), a seventh added or missing, or an inversion. Labels the engine cannot produce at all, either as written or as a label that full eq counts as the same wherever it stands (such as I in G for an applied I/V in C), are counted apart, by reason, using the rule set's own proposers and vocabulary. A label that is right but shifted by up to a quarter note counts as timing. Each kind also gives the share of its frames that the equivalents measure counts as right, and each set the frames that each equivalence credits.
- **Where they disagree:** frames are classified by what the analysts differ on (cadential six-four as I64 or V, tonicization against modulation, seventh against triad, and so on). Each class is judged on the layer where its analysts differ:
  - **the key layer,** whether both analysts' keys are among the keys offered by layer: a different key for the same chord, and tonicization against modulation;
  - **the chord layer,** whether both analysts' chords (root, quality and inversion) are among the chords offered by layer: inversions, seventh against triad, and roots a third apart;
  - **the joint list,** whether both whole readings are offered: applied against diatonic, since only a whole reading carries the tonicization; the cadential six-four, since reading a six-four as I64 or V is a choice of function in a key; and every other difference.

  For each class it reports how often the top reading matches either analyst and how often both readings are offered, and why a missing reading is missing, judged on the same layer: the engine cannot produce it; it was in the beam below the offer cut-off, with its mean rank among the layer's distinct readings (1 is the best hypothesis's) and its mean shortfall; or it was not in the beam at all. A reading not in the beam was cut by the beam width, or its last holders were pruned by the limit on chord hypotheses (with how long after the frame that happened), or it was cut at proposal, by the limit on new readings per slice at the frame's slice, or it was never held by any hypothesis. The pruning columns say which limit removed the last hypotheses holding a reading, not what the limit costs, which RESULTS.md measures separately.
- For each set, it splits the frames into those with the key right and wrong, gives the quality, inversion, root and chord accuracy in each, and reports the share of chord-wrong frames whose key is right.
- **Missed chords** (round 14) are chords the main analyst hears and the top reading does not. A missed chord begins where the analyst's label changes root from their previous label and the top reading's root does not change within a sixteenth note of that onset. Its frames run from the onset to the analyst's next change of root, and only those where the analysts agree (or there is one analyst) and the top reading has another root count. This is a tag laid across the error kinds rather than a kind of its own: each frame keeps the kind it already has, most often a root a fifth, third or step away, or timing, so no other figure changes. The report gives:
  - the number of missed chords and their frames, the share of the set's frames, and the chords' lengths (up to an eighth, a quarter or a half note, or longer);
  - how their frames spread over the existing kinds;
  - whether the analyst's chord (root, quality and inversion, as the chord column compares it) and the analyst's root alone are held in the beam two quarter notes later (the beam from which readings are offered) and in the beam at the frame's own slice. "Leads" means the best hypothesis holds it; "behind" gives its mean rank among the beam's distinct chords or roots and its mean shortfall, as coverage by layer defines it. Where the chord is not in the later beam, it gives why, as for disagreements: unproducible, cut by the beam width, pruned by the limit on chord hypotheses, cut at proposal, or never held;
  - whether any chord hypothesis kept in each beam begins a segment within a sixteenth of the analyst's onset, whatever its chord: whether the beam holds the finer segmentation at all;
  - where the chord is held but behind in the later beam, each rule's mean share of the gap between the best hypothesis and the best one holding the chord, positive where the rule favours the best hypothesis, by layer, as `probe-evidence` splits the gap for keys.

  Each figure is given for all missed chords and split by whether the top reading's key is right at the frame (a chord counts on the side of its first frame).
- For frames whose top reading has the key wrong, `--json` gives under `key_survival` what became of the hypotheses that read the frame's slice in the analyst's key, each frame and each run of wrong frames as a whole: none held it (`never held`), their last descendants were pruned before or after the top reading's key is right again, or one lasted to the end and scored lower (`outscored`). Each fate gives the gap below the best when the last was pruned, how long it lasted, and the gap of the best of them below the top reading's own hypothesis at the frame. `trajectories` follows that gap over the 32 quarter notes after the frame, with how many frames still have a descendant in the beam, and counts the frames whose key the reading at the moment has right.
- Under `key_onsets`, also in `--json`, it gives for each change of key in the main analysis how soon, from its onset, a note of the new key outside the old one sounds, the new key is offered by layer, it leads the beam at the moment and two quarter notes later, and the top reading takes it, split by whether the top reading has the new key at the onset (`taken`) or not (`missed`).
- It also prints chord changes per bar; how many distinct readings, chord-and-key pairs, keys and chords the beam holds at each slice, and how many chord hypotheses it keeps; and the longest wrong spans with their measure numbers. `--json` writes everything, including the common label pairs of each kind.
