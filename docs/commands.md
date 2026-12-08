# Commands

```sh
uv run tools/prepare_corpus.py            # once: fetch corpora into data/ (about 5 minutes on a fresh checkout)
cargo build --release

./target/release/harmo analyze score.mxl          # readings, with "?" marking interpretive spans
./target/release/harmo analyze score.mxl --json   # full document: offered readings, traces, rank histories
./target/release/harmo view score.mxl --out page.html   # a page that shows the score with its analysis
./target/release/harmo inspect k282-3             # ground truth beside the engine's reading
./target/release/harmo labelfit                   # check every analysis's labels against the notes
./target/release/harmo bench --set tune --label my-change
./target/release/harmo bench --set test --set agreement --label my-change
./target/release/harmo bench --set tune --cadences   # also detect cadences and phrase endings and compare them with the labels, with the labels the cadences and their alternatives offer, and precision, recall and F1 by corpus with 95% intervals
./target/release/harmo probe-cadences --set tune-mps  # one JSON line per labeled cadence and per detection that matches no label, with the chords around it and the rule that rejected a missed cadence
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

After the spans comes a list of the top reading's cadences, one line each, then the cadences that later music revised. From Mozart's K. 279/i:

```
cadences:
m12      46.00 ? PAC in C: IV I64 V7 I; or no cadence (-0.1, cadence.authentic_arrival)
m15      56.00 ? IAC in C: viio6 I64 V I; or HC in C at 55.00 (same reading)
m46     182.00   IAC in g: iv6 V7 i; or no cadence (-1.1, cadence.half_arrival)
...
m23      88.00   HC in C: held at the moment, revised away
```

Each cadence line gives the arrival's measure and time, a `?` when the cadence is interpretive, its type and key, and the chords the detector read, as Roman numerals in the cadence's key (a chord in another key is followed by `in` and its key). The first chord is the one before the dominant (or before a half cadence's arrival or six-four), which the detector reads but does not require to be a pre-dominant. After `or` come the cadence's alternatives. First come those of its own key reading, marked `same reading`: where a root-position dominant triad arrives on a strong enough beat and then goes on to its tonic, it may have ended a phrase with a half cadence, the tonic beginning the next phrase, so the half cadence on the dominant is listed with the time it arrives (here at 55.00, a quarter note before the tonic). The rules rank it below the authentic cadence, and its presence makes the cadence interpretive. Then come the readings that other hypotheses imply for the same arrival, each with its score gap; for no cadence, the gap is followed by the rule that rejected a cadence in that hypothesis's reading. The last lines list the cadences that the reading held at the moment heard but the top reading does not (revised away), and those of the top reading that it did not hear (revised in).

Then come the top reading's phrase endings, one line each, then those that later music revised:

```
phrase endings:
m5       19.00 ? gap; or no ending (-0.5), m4 12.00 (-0.5), m4 15.75 (-0.7)
m12      46.00   PAC in C
...
m58     228.00   PAC in C, gap
m78     310.00 ? length and parallelism; or m79 314.00 (-0.3), no ending (-0.3), m77 306.75 (-0.9)
m100    398.00   gap, end of piece
...
m10      39.00   held at the moment, revised away
m78     310.00   not held at the moment, revised in
```

Each line gives the measure and time of the note or chord that ends the phrase, a `?` when the ending is interpretive, and what favors an ending there: the cadence that arrives on it, a fermata, a gap after the melody note, or the end of the piece; an ending favored by none of these is placed by the lengths and metrical placement of the phrases around it. After `or` come other placements of the same ending, or none, each with how far the division with it falls below the best.

The `--json` document records the offer settings once at the top, under `offer_settings`, and the rule catalog under `rules`: the search's rules, each with its `weight`, then the cadence detector's rules (topic `Cadence`) and the phrase reader's (topic `Phrase`), which score nothing in the search and have no weight. Then it gives for each span:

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

Last, under `cadences`, the document gives the cadences that the cadence detector finds (see [Cadence detection](measures.md#cadence-detection)):

- **`top`:** the cadences of the top reading, in time order. Each has:
  - its `kind` (`PAC`, `IAC`, `HC` or `DC`), `key`, and the arrival's `slice`, `time` and `measure`;
  - `chords`: the segments the detector read, earliest first, each with its `role` (`preceding`, `cadential_six_four`, `dominant`, `arrival` or `resolution`, the tonic triad on which suspensions over an arrival's tonic bass resolve), `time`, `chord`, `figure` and `key`;
  - `trace`: each `cadence.*` rule that decided the cadence, in the order the detector applies them, with what it `found`, such as `{"rule": "cadence.melodic_closure", "found": "soprano C, the tonic: perfect"}`. The rules' summaries and citations are in `rules`;
  - `alternatives`: the other cadence readings, best first. Each has a `cadence` (its `kind` and `key`, or `null` for no cadence), its `score_gap`, `within_reading` and a `trace`. Those with `within_reading` true come first: cadences that the top reading itself may be heard to make in place of this one, which its rules rank below it, at the same score gap (`null` when the cadence's own gap is `null`) and with the `time` they arrive. The others are those that other hypotheses imply for the same arrival. The `trace` gives the rules that decided a cadence, or, for no cadence, the rule that rejected one in that hypothesis's reading and what it found: the dominant inverted, the arrival on a weak beat, a cadence within two bars of the one before (`cadence.goal_of_passage`), or no chord beginning at the arrival (`cadence.authentic_arrival`);
  - `score_gap`: the gap of the top reading's own cadence among the readings of other hypotheses, or `null` when no hypothesis within the margin implies it;
  - `status` is `Interpretive` when the cadence has an alternative of its own reading or another hypothesis's reading within the interpretive margin;
  - `status`: `Interpretive` when an alternative lies within the interpretive margin, otherwise `Determined`.
- **`only_held_at_moment`** and **`only_in_top`:** the cadences that later music revised, each with its kind, key and arrival. The first lists those that the reading held at the moment heard and the top reading does not; the second, those of the top reading that the reading held at the moment did not hear.
- **`held`:** every cadence that the reading held after some slice has (see `moments` below), in order of arrival, each with its kind, key and arrival and its `moments`: the runs of slices after which the reading held has it, each run given by the indices of its first and last slice. For example, `"moments": [[315, 319]]` is a cadence that the reading has after slices 315 to 319 and no longer has from slice 320 on. A cadence of the top reading has a run that ends with the last slice. The cadences of each reading are found as those of the top reading are, and a cadence counts only from the last slice that begins within `--offer-lag` of its arrival, so that it is judged on as much music as the lists above judge it on. A cadence of `only_held_at_moment` therefore has, as a rule, a run that begins with that slice. The two can differ in one way: no cadence is heard within two bars of the one before (`cadence.goal_of_passage`), and here the one before is that of the same reading, where the lists above take the one last heard at its own moment.

**How alternatives are found.** Cadences are read from the same beams as offered readings. Each hypothesis of the beam `--offer-lag` quarter notes after the arrival (with those held beside it at another level of detail) implies its own cadence reading there: the detector judges that hypothesis's reading exactly as it judges the top reading, and the reading is no cadence when it finds none arriving on that slice. Each reading is listed once, at the gap of its best hypothesis below the best of the beam, smallest gap first, and at most `--offer-count` readings are listed counting the top reading's own. Only hypotheses within the key margin (`--key-offer-margin`) are read. Cadence readings differ mainly by how a hypothesis reads the key and the chords around the arrival: a half cadence in the home key against an authentic cadence in the dominant key, or a cadence against none when the dominant is read in another key. Key readings are offered within the key margin, so it is the margin that fits; the margin of the joint list is meant for whole readings of a single slice and is narrower.

Under `phrases`, the document gives the phrase endings that the phrase reader places (see [Phrase endings](measures.md#phrase-endings)):

- **`top`:** the endings of the top reading, in time order. Each has:
  - the `slice`, `time` and `measure` of the note or chord that ends the phrase;
  - `cadence`: the cadence of the top reading that arrives there (its `kind` and `key`, as under `cadences`), or `null`;
  - `trace`: each `phrase.*` rule that weighed the ending and the phrase it closes, with what it `found` and its `score`, such as `{"rule": "phrase.length", "found": "phrase of 10.00 quarter notes", "score": -0.34}`;
  - `alternatives`: other placements whose division scores within the interpretive margin, closest first, each a `place` (or `null` for no ending between the neighboring ones) with its `score_gap`;
  - `status`: `Interpretive` when there are alternatives, otherwise `Determined`.
- **`only_held_at_moment`** and **`only_in_top`:** the endings that later music revised, as for cadences.

Last come two lists that place the rest of the document in time and say what the listener held as the piece went on:

- **`slices`:** each slice's `start` and `end`, in quarter notes from the start of the piece, and the `measure` it begins in. A slice index anywhere in the document (`beam_slice`, a rank history's `slice`, a cadence's or ending's `slice`) is a position in this list, counted from 0.
- **`moments`:** one entry per slice, giving the reading held after that slice: the segments of the best hypothesis of the beam after it, which cover the music from the beginning of the piece to the end of the slice. After the last slice it is the top reading, from the best final hypothesis. Each segment has its `start`, its `end` and its `reading`, as a span has. To keep the document small, an entry lists under `segments` only the segments from the first one that differs, in start, end or reading, from the reading held after the slice before. The segments before it are unchanged. To rebuild the reading held after slice *i*, begin with no segments and go through the entries 0 to *i* in order: at each, drop the segments that start at or after the start of the first segment listed, then add the listed ones. The last entry rebuilds the spans of the top reading.

  For example, in Bach's chorale no. 1 the entries of slices 12 and 13 list segments with these starts, ends and figures in G:

  ```
  12:  6.0–9.0 IV2
  13:  6.0–7.0 vi,  7.0–8.5 IV,  8.5–9.0 viio6,  9.0–10.0 I
  ```

  After slice 12 the listener holds one chord from 6.0 to 9.0. The tonic that slice 13 brings makes the reading that divides the same music into three chords the best one, so the entry lists it from 6.0, and the segments before 6.0 stay as they were.

  Most entries list one segment, the last one grown by a slice. An entry that lists several is a moment at which later music revised the reading of earlier music.

  This is not delayed: the reading held after a slice has heard nothing beyond it. The **reading at the moment** of [Search](search.md#readings-reported), which the bench scores as `key now` and `full now`, is read from it `--offer-lag` quarter notes later. For a span, it is the reading that the entry of its `offered.beam_slice`, once rebuilt, gives the span's start, and it is the span's `key_status.leading_reading`. There is one exception. When `beam_slice` is the last slice, `leading_reading` comes from the best hypothesis of the last beam before the close rules score its last segment, and the last entry from the best final hypothesis, which can be another.

The document holds no phrase endings by moment. The phrase reader hears each ending once, a fixed time after it, and divides the whole piece once for the top reading, so it has no division held after each slice.

The cadences and these lists take little room in the document. For K. 279/i, of 19 MB, `slices` takes about 0.1 MB, `moments` about 0.6 MB and the cadences about 35 KB.

## view

`view` writes one page that shows a score with its analysis, for reading in a browser:

```sh
./target/release/harmo view score.mxl --out page.html
```

It runs the same analysis as `analyze` and takes the same offer settings. The page holds everything it needs except the music engraver: the analysis document exactly as `analyze --json` writes it (without the line breaks), the score file, the measure layout and title of the score, and the viewer's code and styles. `--title TEXT` replaces the title read from the score.

The score is drawn in the browser by [Verovio](https://www.verovio.org), which the page loads from a public address (jsDelivr) at the version harmo is tested with. `--verovio PATH|URL` names another place to load `verovio-toolkit-wasm.js` from, and is written into the page as given, so a path is read relative to the page. To read a page without a network connection, put a copy of that file beside it:

```sh
./target/release/harmo view score.mxl --out out/page.html --verovio verovio-toolkit-wasm.js
```

When Verovio cannot be loaded, the page says so and shows the analysis on a plain time axis with measure numbers.

The page has five parts:

- **The map of the whole piece** shows the key areas, hatched where the key is open, the cadences and the phrase endings. A window marks the part in view; drag it or click the map to move.
- **The strip** shows the score as one unbroken system that scrolls sideways. Repeats are drawn as written and not played out, as the analysis reads them. Chord symbols and analysis labels that the score file carries are left out, so that they are not mistaken for harmo's reading.
- **The lanes** under the score are aligned to its notes, one for each layer of the analysis:
  - **Phrases:** a bracket for each phrase, saying what favours its ending.
  - **Cadences:** a box from the first chord the detector read to the arrival, which a line marks.
  - **Key:** a band for each stretch in one key and, where the key is open, the rival key hatched beneath it.
  - **Roman numerals:** for each span one stack of Roman-numeral readings (a key and a Roman numeral, from the joint list), the best first. A reading level with the best one is printed as boldly, one within the interpretive margin in normal type, and one further behind small and grey; the exact gap is given on hover. Where the span is open to interpretation, the best reading and the readings that keep it open are joined in one block with a heavier outline. A reading that places the chord changes differently never keeps a span open, so it stays outside the block, in a dashed box. A reading in another key shows the key first (`C: V7`). The score is spaced so that the readings in a block can be read in full where that is possible; in a narrow block their type shrinks before a reading is cut short.

  A cadence or phrase ending that is open to interpretation carries a `?` on the corner of its box.
- **The playhead** shows what the listener held as the piece went on, from `slices`, `moments` and `cadences.held`. It starts at the start of the piece, with nothing heard but the first notes; at the end of the piece the lanes show the final reading. Click or drag on the score to move it, or use the keys below; Play moves it at a steady pace, without sound. With the playhead on a slice:
  - the music after that slice is dimmed and the lanes are empty there;
  - the first row of Roman numerals and the Key lane show the segments held after that slice, and the rows beneath show the readings offered for the top reading's spans by then, under the music they were offered for;
  - Cadences shows the cadences held after that slice;
  - a segment or cadence that the top reading does not keep has a folded corner and a dashed underline, and says on hover when it was revised and what replaced it;
  - what replaces an earlier hearing flashes briefly as the playhead moves, unless the browser asks for reduced motion.

  The document has no phrase endings by moment, so Phrases shows the top reading's endings heard so far. In both views a dashed box marks an ending or cadence that was heard at the time and revised later. **Final reading** shows the top reading in every lane wherever the playhead stands.
- **The inspector** opens when a label is selected, by a click or with Enter for the reading at the playhead. While it shows the reading at the playhead it follows the playhead, so stepping through the piece shows each chord as the listener held it; on any other label it stays where it is while the playhead moves. For a reading it says whether the span is settled or which readings it is open between, then gives the readings offered there, the rules on each side when the key is open, the rules behind the reading with their summaries and sources, and how its rank moved, with the playhead marked. For a cadence it gives the chords, what each rule found and the other ways to hear the arrival. For a phrase ending it gives what each rule found and the other ways to divide the phrases. For a segment or cadence that was held and revised it says how long it was held and what replaced it; the document lists no rules for these.

The keys work wherever the focus is in the page. **Keys** in the top bar, or `?`, lists them:

| Key | What it does |
| --- | --- |
| `←` `→` | Move the playhead back or on by one change in the notes |
| `B` `b` | Back or on by a beat |
| `,` `.` | Back or on by a chord of the final reading |
| `Shift ←` `Shift →` | Back or on by a bar |
| `C` `c` | To the cadence before or after |
| `P` `p` | To the phrase ending before or after |
| `O` `o` | To the place open to interpretation before or after: an open cadence or phrase ending, or the first chord of a run of open chords |
| `Home` `End` | To the start or the end of the piece |
| `Space` | Play or pause |
| `l` | Bring the playhead to the middle of the view |
| `f` | Switch **Final reading** on or off |
| `Enter` | Inspect the Roman numeral at the playhead |
| `↑` `↓` | With the inspector open, move to the other readings and labels at the same place |
| `Esc` | Close the inspector |

A capital letter is its key pressed with Shift. A step by hand ends playing. With the inspector open, a step to a cadence, a phrase ending or an open place shows it in the inspector. The listener hears a cadence as one a little after it arrives, so a step to a cadence stops where the Cadences lane first shows it; a cadence that was only found later stops the playhead where it arrives. A phrase ending is shown as soon as it arrives, and stops the playhead there. Keys pressed with Ctrl, Alt or the command key are left to the browser, as are Enter and Space on a button or a switch. A document without `moments` has no playhead: there the arrow keys move between labels once one is selected.

The viewer's code is in `viewer/` (TypeScript). Its bundle, `viewer/dist/`, is committed and compiled into the binary, so building harmo needs no Node. After changing the viewer, rebuild the bundle and then harmo:

```sh
cd viewer
npm ci
npm run check    # lint, type check, unit tests, and the bundle
```

Other tools can embed the viewer: the bundle defines `HarmoViewer.mount(container, { analysis, outline, score, verovioUrl })`, where `analysis` is the `analyze --json` document and the rest is optional. The viewer answers the keys pressed while the focus is inside it; the handle that `mount` returns has `handleKey(event)` for a page that wants to pass it other key presses.

`npm run e2e -- page.html...` opens pages in a browser, named by the `HARMO_BROWSER` environment variable (the path of a Chrome or Chromium executable). It checks that each page loads without errors, that the page opens with the playhead at the start, that every key does what the list above says (also before anything has the focus), that a step to a cadence or a phrase ending stops where its lane shows it, that the lanes at the end of the piece are those of the final reading, that a step of the playhead takes under 50 ms, that a label replacing an earlier hearing flashes unless reduced motion is asked for, and that every label starts within a few pixels of the notes that begin at its time. A page whose score could not be drawn is checked in every respect but the last. The pages must load Verovio from a file: write them with `--verovio` pointing at `viewer/node_modules/verovio/dist/verovio-toolkit-wasm.js`.

## labelfit

`labelfit` checks the labels against the notes, independently of the engine. A label's **fit** is the share of the notes' sounding time, summed over voices, that belongs to its chord tones. The command reports the fit by set and lists, ranked by frames at stake times the gain in fit:
- **Moves in time:** runs of labels that fit markedly better a beat or one to eight bars earlier or later, as when an analysis numbers a pickup as m1 or leaves out an ending.
- **Other keys:** runs of labels whose figures fit markedly better read in another key, as when an analysis names the wrong key or leaves out a change of key.
- **Meters:** analyses that place labels past the end of their bar, as when the analysis and the score disagree on the meter.

Naming the parallel key leaves every chord, and so its fit, unchanged, so the lists above cannot see an analysis that keeps "g:" over the I, IV and vi of G major. A separate list, ranked by frames, gives the **runs in the other mode:** runs of labels whose chords belong to the parallel mode of the key they name. A chord belongs to a mode when all its tones lie in its scale (the major scale, or natural minor with the leading tone). V, viio and chromatic chords such as applied chords belong to both modes or neither and say nothing. A run is listed only when no chord of the named mode interrupts it and it holds the parallel mode's tonic and at least one other of its chords, so a few borrowed chords inside a clear key are not listed. Many runs are analytic choices rather than errors: a minor passage written in the major key with iv, bIII and bVI, or a modal madrigal written in minor with a major final.

An inversion names the same pitches as its root position, so the fit cannot tell them apart. A last list, ranked by frames, gives the **runs whose figured bass never sounds lowest:** labels whose figures name a bass (the third for V6, say) that is never the lowest note while the label is in force, neither over all parts nor in the score's last part (a quartet's cello), while another tone of the chord is. Each label is shown with the bass it names, the lowest note where it begins and the chord tones that sound lowest. Two kinds of label are left out. A label over a held bass is left out when one pitch class is lowest throughout it and stays lowest through another label, apart from rests or other notes of up to an eighth note: analysts often name the inversion of the chord above a pedal, which Kostka, Payne and Almén (2023, p. 210) leave unmarked. A label is also left out when fewer than two of its chord's pitch classes sound or the music is a single line, since the notes then leave its bass to inference. Many of the remaining runs are readings rather than errors: an analyst who follows the bass part while another part dips below it, a melodic or arpeggiated bass under one prolonged label, or a passage for high voices whose bass is implied. `--measures` also prints, for each label, the pitch classes that sound lowest over all parts and in the last part.

`--piece TEXT` prints the fit of each key span and measure of the matching pieces, with each measure's fit when its labels move by up to two bars, and `--measures FIRST-LAST` prints each label there beside the pitch classes that sound. Many candidates are not errors: a unison passage, a pedal or a repeated phrase can fit better elsewhere by chance, so check each against the score before correcting it. To test a correction, write the ground truth into a copy of `data/` with `uv run tools/prepare_corpus.py --data DIR` and pass `--data DIR` to `labelfit` and `bench`.

## bench

`bench` prints accuracy by set, the change against the previous run (`runs/latest.json`, or `--compare FILE`), and AugmentedNet's published numbers where they apply. Each run is saved to `runs/`. To try different weights, pass `--weights FILE` with a JSON object of rule ids and weights; a weight of 0 switches a rule off. To try different parameter values, pass `--params FILE` with a JSON object keyed by `<rule id>.<parameter name>`, such as `{"key.context_profile.half_life": 24}`; either file accepts either kind of key. `--key-parents N` lets each new segment also open after the best hypothesis in each of up to N − 1 other keys than its best parent's (2 by default; 1 turns this off), and `--key-parent-detail 0` holds those segments in the beam rather than beside it (see [Search](search.md)). `--detail N` and `--detail-chords N` set how many hypotheses, and how many chord hypotheses, are held beside the beam at another level of detail (32 and 16; `--detail 0` holds none, and the segments they would hold then join the beam), and `--detail-nested 1` lets those hypotheses open segments after their own rivals of detail. `--detail-ranked 1` lets those held after the last slice compete with the beam's in the final ranking, so that one of them can become the top reading (off by default; see [Missed chords](design/missed-chords.md)). A sweep's `grid` and `base` take parameter keys too, so `harmo sweep` varies parameters the same way it varies weights. `harmo rules` lists every parameter with its default and provenance.

`bench` also prints the surface split ([measures.md](measures.md#the-surface-split)) of each set: the share of labelled frames where the notes spell the main analyst's chord (clear) and where they do not (hard), with the top reading's root and chord accuracy in each. With `--compare`, the `surface split` lines give a 95% interval for the change in root and chord accuracy in each class, when the previous run recorded the split.

For each set with two analyses, the `as a third analyst` lines give, under full and under full eq, how often the two analysts match each other, how often the top reading matches each of them, the gap between the two, how often it matches either, and how often all three match beside the rate expected if the three read independently. The `departures under full eq` line gives how often the engine and the analysts depart from an analyst's label, the share of the engine's departures that match the other analyst, and its departures beyond the analysts' own rates ([measures.md](measures.md#the-engine-as-a-third-analyst)).

With `--compare`, the `stability` lines give, for each set, the figures of the stability check ([measures.md](measures.md#keeping-a-change)) with a 95% interval: the change in settled key changes per bar, beside the analysts' rate and the change in distance from it (negative when the rate moves toward the analysts'), the change in the share of frames open at the interpretive margin, in points, and the change in key now. They need a previous run that saved these counts for each piece, which runs from before round 20 lack.

The `offer delay` lines give, for each set and for full, key and chord, the median delay before an expert label's reading is first offered, in quarter notes, and the shares of labels offered within a beat, within a bar and not at all ([measures.md](measures.md#listener-measures)). With `--compare`, the `offer delay, 95% vs previous` lines give the change in the shares within a beat and not offered, in points, with a 95% interval. They need a previous run that saved these counts for each piece, which runs before round 22 lack.

With `--compare`, the `third analyst` lines give, for each set with two analyses, the change in the top reading's agreement with the main analyst and with the second, under full and under full eq, and the first change less the second, each with a 95% interval. They are the figures of the second-analyst check ([measures.md](measures.md#keeping-a-change)), and need a previous run that saved these counts for each piece, which runs before this measure lack.

The full eq measure ([measures.md](measures.md#full-eq)) takes three options: `--timing-tolerance QUARTERS` (an eighth note, 0.5, by default), `--detail-limit QUARTERS`, the longest brief chord that level of detail credits (a quarter note, 1, by default), and `--without-equivalence NAME`, repeatable, which leaves out one of its equivalences by the name `bench` prints for it, such as `--without-equivalence bass --without-equivalence detail` for the measure as it stood before round 19. The same options apply to `diagnose` and `harmo results`.

## review

`harmo review --set agreement-tune --out DIR` writes a blind review sheet ([measures.md](measures.md#blind-review)) into `DIR`: `sheet.txt`, which holds instructions for the judge and the items, and `key.json`, which records each item's source, piece, place, the reading shown and each analyst's label there. The judge sees only the sheet. `--seed N` chooses the items (1 by default), and `--items N` scales the default 112 to about N. The sheet uses the engine's default rules unless `--weights` or `--params` is given, and takes the full eq options of `bench`.

The judge answers with a JSON array of `{"id": 1, "verdict": "accept"}` objects. `harmo review --score DIR --verdicts FILE.json` prints, for each source, how many readings the judge accepted. With `--verdicts` given twice or more, it prints each judge's counts and on how many items the first two agree.

## Probes

Probes from rounds 11 to 14 study how later evidence revises key errors, what a layer of phrase functions could add, what hearing every change of chord would buy, and whether expectations of chord succession could help; the round 17 probe splits the errors of inversion, and the round 19 probe lists what two equivalences of full eq credit. None is part of the benchmark.
- `harmo probe-evidence --set tune` prints one JSON line per sustained wrong-key run of the top reading: how it relates to the analyst's key area, the cadences labeled or detected after it, and the score gap to the best hypothesis holding the analyst's key, slice by slice until that hypothesis leaves the beam, with each rule's share of the gap.
- `harmo bench --oracle cadence --weights FILE`, with `probe.oracle_cadence` weighted in `FILE`, rewards hypotheses that read the main analyst's key at labeled cadences and phrase endings. It reads the ground truth, so it only bounds what such evidence could do. `--oracle typed` uses typed cadences alone, and `--oracle position` rewards any reading whose own chord at a labeled cadence is its tonic, or its dominant at a half cadence or phrase ending. `harmo probe-oracle` tallies the frames it gains and loses by their distance from the nearest cadence.
- Three more oracle modes (round 13) bound a layer that would judge each chord's role in the phrase:
  - `--oracle role` rewards, at every slice, a chord whose role in the hypothesis's own key (tonic, pre-dominant or dominant) is the role of the analyst's chord in the analyst's key. A chord applied to V counts as pre-dominant, another applied chord takes its role toward its target, and a tonic six-four counts as dominant.
  - `--oracle cadence-full` rewards the analyst's whole reading, as full scores it, from four quarter notes before each labeled cadence or phrase ending to one quarter note after it.
  - `--oracle sixfour` rewards the analyst's whole reading where the analyst labels a cadential six-four, as I64 followed by V or as V over a six-four; `--oracle sixfour-numeral` rewards there the analyst's Roman numeral in whatever key the hypothesis reads.

  For these modes `probe-oracle` scores the full reading rather than the key, covers every piece, and tallies the frames on the rewarded slices apart.

- `--oracle boundary` (round 14), with `probe.oracle_boundary` weighted in `FILE`, bounds what perfect segmentation would buy. It is a chord-layer rule, so it never sees a key: it rewards a hypothesis for opening a new chord segment within a sixteenth note of each change of the main analyst's root, once per change, whatever chord the segment holds. `--oracle boundary-chord` rewards a new segment at each change of root, quality or inversion instead. Either mode with `-both` added (`boundary-both`, `boundary-chord-both`) also charges a new segment that opens within a sixteenth of no such change, so that it bounds missed and false changes together. For these modes `probe-oracle` tallies the chord and full frames gained and lost under a missed chord (a change of the analyst's root with no change of the top reading's root within a sixteenth note), from the change to the analyst's next change of root, and elsewhere. It also gives how many missed chords the top reading hears once the oracle is on, what it holds on their frames before and after (the chord right, only the root right, or the root wrong), and how many of its root changes the analyst does not mark.
- `harmo probe-syntax --set tune` (round 13) prints one JSON line per piece. For each sustained wrong-key run it gives the analyst's and the top reading's chords as roles in their own keys (tonic, pre-dominant, dominant, cadential six-four, submediant, mediant, applied, or off the chart of progressions), with the moves against Kostka, Payne and Almén's chart and the root-position V–I arrivals, metrically strong or prepared by a pre-dominant. It also lists each cadential six-four of either reading, written as I64 or as a V over a sounding six-four, with how the other reads its frames, and, for each cadence DCML labels by type, the detections matched to it and the chord each reading holds there.
- `harmo probe-succession --set tune` (round 14) asks whether a score of chord succession favours the analyst's chords where the top reading misses them more often than the top reading's chords where the analyst has none. It finds every place where the two disagree about a change of root: a **missed** chord (the analyst changes root and the top reading holds its chord, with no change of its own within a sixteenth), a **false** chord (the reverse), and a **different** chord (both change at the same place, to different roots). At each place it sums each reading's move scores from a sixteenth before the change to the next change of the reading with the extra chord, at most two quarter notes on, and counts, in places and in the frames where the roots differ, how often the sum favours the analyst, the top reading, or neither, apart for places where the top reading's key is right and wrong. Moves are scored three ways: on Kostka, Payne and Almén's chart of normal progressions in the reading's own key (+1 for a normal move, −1 for a retrogression, 0 off the chart or between keys), by the chart's retrogressions alone, and by root motion without a key (+1 for a root a fifth down, a step up or a third down). It also gives the score of the move into each missed and false chord. With `--set agreement-tune` it keeps only places where the second analyst hears the main analyst's chord and change, and counts only frames they agree on.
  With `--embellish` it instead profiles each missed and false chord with the key right, and each change of root both make to the same root, as a baseline: whether the sounding bass enters the chord by step, leaves it by step or back to the bass before, whether its onset falls below the beat, and whether the same chord or the same function (tonic, pre-dominant or dominant) stands on both sides of it, singly and jointly, as shares of changes and of frames. These are the marks of passing and neighbour chords within a prolonged harmony (Kostka, Payne and Almén 2023, pp. 106, 118–119, 137). Each feature uses music heard at most two quarter notes after the chord's onset.
- `harmo probe-bass --set tune` (round 17) splits the top reading's inversion errors where the analysts agree, the `diagnose` kind "inversion", into runs under one analyst label and one engine segment, and counts their frames and runs by corpus, first the frames full eq does not credit and then all of them. Each run is classed by facts of the score and of the search:
  - what sounds lowest where the analyst's label begins (the analyst's bass, the engine's, another chord tone, a non-chord tone or a rest, attacked or held), and how the analyst's bass behaves in the label's span: struck lowest and then undercut by a lower chord tone, lowest and never undercut, entering only later, or never the lowest note;
  - where the engine's bass comes from: whether its segment begins before the label, with it (within an eighth note) or after it, whether its bass is the lowest note inside the span or only outside it, and how far it lies below the analyst's bass;
  - the texture: chordal, a broken-chord bass (two or more attacks per quarter note over two or more pitch classes), a single line, or a score of three or more parts whose lowest part rests; how many parts sound; what the lowest part sounds and whether another part lies below it; and whether the lowest note comes from another part than just before;
  - the round 14 marks of an embellishing chord (as in `probe-succession --embellish`), for the analyst's chord and for the engine's;
  - whether the beam two quarter notes later holds the analyst's chord, and at what rank, or why not; whether the reading held at the moment has it; and which part of the bass rules chose the engine's bass.

  The runs the top reading gets right serve as a control: for them it counts how often the analyst's bass is a lower chord tone that undercuts the one struck at the onset, the case a rule keeping the struck bass would lose. With `--disagreements` (on `agreement-tune`) it classes instead the frames where two analysts hear the same chord in different inversions: whose bass sounds lowest where they part, whose chord the top reading has, and why the beam does not hold the other's. `--json` prints one line per run. With `--progressive` it instead counts, by corpus, the frames whose label would change if each slice of a segment took the bass decided from the notes heard up to two quarter notes after it, rather than the segment's final bass: where the analysts agree and the key, root and quality are right, the frames that would turn right (credited by full eq already or not) and those that would turn wrong (still credited or not), and on frames where two analysts hear the same chord in different inversions, those that would come to match either analyst or stop matching.
- `--key-reserve 1` (round 22 probe, off by default) also holds beside the beam, at the other level of detail, the best hypothesis whose current segment is in each key that the beam does not keep, so that no key's best lineage is pruned; `--key-reserve-margin X` keeps only the keys within X of the beam's best (0, the default, keeps all). `--key-reserve 2` also lets those hypotheses compete in the final ranking, so the retrospective reading may come from them. `--offer-delays` makes `bench` measure how soon each expert reading is first offered, as `harmo results` does, and saves it in the run.
- `--defer-change QUARTERS` (round 12 probe, off by default) leaves the `key.modulation` charge for a change of key out of pruning until the change has lasted that many quarter notes; with `--defer-departures` the departure rules' charges are deferred too. Only which hypotheses the beam keeps changes: stored scores, the beam's order, the final ranking and every reported score keep the charges. `probe-evidence` also gives, for each run, the gap of the best dropped continuation of the analyst's key and of the beam's worst kept hypothesis where that key was lost (`prune`), and when the top reading first takes the analyst's key within the area (`top_enters`).

- `harmo probe-practice --set tune` (round 19) lists, as JSON lines, each run of frames where bass practice, level of detail, the cadential six-four or the dominant credits the top reading against the main analyst: the piece and measure, the equivalence and, for level of detail, whether the expert or the engine labels the brief chord, the run's length and whether it fills a whole beat or bar, and the labels around it. It takes the full eq options of `bench`.
- `harmo probe-splice` (round 21; by default on `tune` and `agreement-tune`) asks, for each missed chord of `diagnose`, whether the rules or the search lose it. It builds a path the search need not have kept: the top reading's path with the analyst's chord put in from the onset to the analyst's next change of root, in the top reading's key and in whichever function the rules allow there scores best, followed by what the top reading holds at that point, opened as a new segment there. It scores that path with every rule, as `analyze --json` rebuilds traces, and subtracts the top reading's score. Where the spliced path scores higher, the search lost it: the report says whether a hypothesis holding the analyst's chord from within a sixteenth of the onset was still in the beam at the chord's last slice, or when and by which limit its last holders were pruned, or whether the chord was cut at proposal or not proposed at the onset at all. Where the top reading scores higher, it gives each rule's mean share of the difference, by layer. Each figure is split by the chord's length, the metric level of its onset, whether the key is right, whether full eq's level-of-detail equivalence credits its frames, and whether the top reading opens another segment inside the span. Chords whose analyst chord the rules allow in no function of the top reading's key are counted apart. `--json` prints one line per missed chord, with the piece, measure, beat and both label sequences.
- `harmo probe-dominant` (round 21; by default on `tune` and `agreement-tune`) prints one JSON line per label of the main analyst from the dominant family (V, V7, vii°, vii°7, viiø7, applied or not): its frames where the analysts agree, how many the top reading gets right and full eq credits, the top reading's labels there (by family member when it names the same dominant), and what sounds: the share of the label's span in which the dominant's root sounds, and is lowest, whether it sounds at the onset, the shares of the leading tone and the minor ninth, the chord member lowest at the onset, and the labels before and after. `rival` counts the frames where a second analyst names the same dominant from the other side (V against vii°) and how often the top reading takes each side. With `--substitute` it instead lists each top-reading segment that names the analyst's dominant from the other side, rescored with the analyst's chord over the same slices, with each rule's share of the difference as in `probe-splice`.
- `harmo probe-runs` (round 22; by default on `tune`) prints one JSON line per run of frames over which both the main analyst's label and the top reading's stay the same: the piece, the first frame and one past the last, and each label's key (tonic on the line of fifths and mode), tonicized key, root, quality, inversion and figure, so that frames can be tallied by any pair of readings outside the engine. It takes `--weights` and `--params`, so two dumps show which frames a change turns right or wrong.
- `harmo probe-key-timing` (round 23; by default on `tune`) splits the frames that `diagnose` counts as key errors, where the analysts agree or there is one, into runs of one wrong key, and classes each sustained run against the main analyst's key areas. A key area is a stretch with one local key; an applied chord does not end it. The classes are tested in this order:
  - **surrounding key:** the top reading's key is the analyst's key both before and after the area, so it passes over the area;
  - **late:** its key is the analyst's key before the area;
  - **early:** its key is the analyst's key after the area;
  - **expert tonicizes, engine modulates,** where the analyst applies a chord in the run to the top reading's key, and **engine tonicizes, expert modulates,** the reverse;
  - **wrong throughout:** another key over at least three quarters of the area; and **other**.

  For each class it gives the frames, runs and median run length, with brief runs as one total. For late and early runs it gives how far the run reaches from the analyst's change, in quarter notes and in bars, apart for runs that touch the change, and where the top reading's own change of key lands: for late runs, whether it takes the analyst's new key next, after another key, or not at all in the area; for early runs, whether it holds the next key from the run into the next area or leaves it first. Each class is split by whether the analyst's key is offered by layer from the beam two quarter notes later, held there below the offer, or absent, as `key_onsets` judges offers; by the runs in which either side applies a chord to the other's key; and by set. On pieces with two analyses it pairs each change of key of the main analyst with the second analyst's nearest change between the same two keys, counts the changes they place apart, the frames between them and what the top reading holds there, and says, for each late or early run, whether the second analyst places the change at the same frame, displaced the way of the top reading, or the other way. Frames between two analysts' changes are disagreements, so no run includes them. `--json` prints one line per run and one per paired change.
- `harmo probe-area-evidence` (round 23; by default on `tune`) asks what in the music separates the main analyst's short modulations from their tonicizations. It collects two kinds of passage where the analyst departs from the surrounding key to another key:
  - **modulations:** key areas of at most 32 quarter notes that follow another area;
  - **tonicizations:** runs, lasting at least 2 quarter notes, of chords applied to one key, with the chords on that key's tonic and those diatonic to it that lie between them, and the tonic chord that resolves the last. A run that leads straight into an area in that key is left out.

  The top reading takes the new key where it is its local key on at least half the passage's frames, which is right for a modulation and wrong for a tonicization. For each passage it measures features of the music, read from the analyst's chords and from the pitch classes sounding: length, chord changes, distinct chords diatonic to the new key, the new key's dominant, a predominant before it, a root-position V–I with I on a strong beat, a cadential six-four, a fermata on the new tonic or dominant, how often the old tonic and each key's own pitch classes sound, and how often and how long the new tonic chord sounds. Each feature says when a listener knows it and over what it is measured: within the analyst's passage, whose end only the analyst's labels set; over the chords heard from the passage's start that fit the new key, wherever the analyst's passage ends (the in-key stretch, measured also up to the old tonic chord); or only afterwards (whether the music moves on to a third key). It prints the passages and frames in four groups (each kind, split by whether the top reading is right), with how often a second analyst agrees; the groups by corpus; medians of the measured quantities; for each yes-or-no feature, its rate in each group, its likelihood ratio and the balanced accuracy of reading a modulation where it holds, beside the top reading's own; the best rules combining two features, with the share of the top reading's wrong and right passages each gets right; and, by corpus, the balanced accuracy of the top reading and of the best features, with the share of tonicizations labelled with applied chords other than dominants. `--json` prints one line per passage.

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
  - how often the analyst's chord is among the chords offered by layer (at most the offer count of the later beam's distinct chords, within the chord margin);
  - whether any chord hypothesis kept in each beam begins a segment within a sixteenth of the analyst's onset, whatever its chord: whether the beam holds the finer segmentation at all;
  - where the chord is held but behind in the later beam, each rule's mean share of the gap between the best hypothesis and the best one holding the chord, positive where the rule favours the best hypothesis, by layer, as `probe-evidence` splits the gap for keys.

  Each figure is given for all missed chords and split by whether the top reading's key is right at the frame (a chord counts on the side of its first frame). It is given again by the metric level of the chord's onset, from the downbeat down, with what sounds there: whether the top reading holds the analyst's previous root, whether the bass is attacked on a new pitch class, whether the bass belongs to the analyst's chord and to the top reading's, and whether the notes above the bass all belong to the analyst's chord or include one held over from before (as a suspension is) or only attacked ones (as an appoggiatura is).

  Last comes a count of both sides where the bass moves on a beat: at each slice on a beat whose lowest note is attacked on a new pitch class, where the analysts agree, whether the analyst changes root within a sixteenth, the top reading does, both or neither, by metric level and by whether the new bass belongs to the chord the top reading held just before.
- For frames whose top reading has the key wrong, `--json` gives under `key_survival` what became of the hypotheses that read the frame's slice in the analyst's key, each frame and each run of wrong frames as a whole: none held it (`never held`), their last descendants were pruned before or after the top reading's key is right again, or one lasted to the end and scored lower (`outscored`). Each fate gives the gap below the best when the last was pruned, how long it lasted, and the gap of the best of them below the top reading's own hypothesis at the frame. `trajectories` follows that gap over the 32 quarter notes after the frame, with how many frames still have a descendant in the beam, and counts the frames whose key the reading at the moment has right.
- Under `key_onsets`, also in `--json`, it gives for each change of key in the main analysis how soon, from its onset, a note of the new key outside the old one sounds, the new key is offered by layer, it leads the beam at the moment and two quarter notes later, and the top reading takes it, split by whether the top reading has the new key at the onset (`taken`) or not (`missed`).
- **The surface split** ([measures.md](measures.md#the-surface-split)): for each set and subset, the share of labelled frames in the clear class, the hard class and each of its shapes (thin, foreign, third, other), and silent spans, with the top reading's root, chord and full accuracy in each. On pieces with two analyses it adds how often the analysts agree on the root and on the chord, and how often the top reading has the root and chord they agree on. For each set that is not a subset of another, it counts the frames of each error kind in the clear and the hard class. For every set, it lists the 40 longest runs of hard frames where both analysts agree on the root and the top reading has another: the piece, the measures, both analysts' labels, the top reading's labels with their frames, and the spelled pitches sounding over the run with their durations in quarter notes. `--json` gives the same under `surface`.
- It also prints chord changes per bar; how many distinct readings, chord-and-key pairs, keys and chords the beam holds at each slice, and how many chord hypotheses it keeps; and the longest wrong spans with their measure numbers. `--json` writes everything, including the common label pairs of each kind.
