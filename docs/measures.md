# Measures

`bench`, `diagnose` and `harmo results` score the engine on the sets below. Tune on `tune`, and report on `test`.

## Sets

- `test` and `dev` are the AugmentedNet test and validation splits, with one subset per AugmentedNet module:
  - `wir`, `abc_dcml` (Beethoven quartets), `mps` (Mozart sonatas) and `wirwtc` use the MusicXML scores in When in Rome.
  - `haydnsun` (Haydn's Op. 20 quartets) uses Humdrum scores converted to MusicXML, and `tavern` (Mozart and Beethoven variations) and `bps` (Beethoven sonata first movements) use MuseScore exports. Their analyses are the When in Rome versions that AugmentedNet pins.
- `tune` has every piece outside the test split: 975 pieces, against 45 in `dev`. Its subsets are `tune-<module>` for the training and validation pieces of each module, and `tune-<category>` for When in Rome categories outside AugmentedNet, such as `tune-early_choral`, `tune-openscore-liedercorpus` and `tune-textbooks`.
- `agreement` has the 150 When in Rome pieces with two or more expert analyses: 100 Bach chorales and the Mozart sonatas. `agreement-tune` leaves out its pieces in the test split. TAVERN's two analyses per piece are reported under `tune-tavern` but are not part of `agreement`.

## Ground truth

Ground truth is placed on the score by measure number. Bars that a score splits around a repeat sign are joined, scores whose numbering skips or restarts are numbered by position, and first and second endings (`m12a`, `m12b`) are matched whether the score numbers both endings or leaves the second unnumbered. Spans known to be mislabeled are listed in `EXCLUDED_SPANS` in `tools/prepare_corpus.py` and skipped. Five test pieces have corrected labels (`KEY_CORRECTIONS` and `MEASURE_SHIFTS`), and no test span is excluded. The corrections of Op. 74/iii and Dichterliebe 16 change labels that AugmentedNet's published figures were scored against; the other three fit the labels to the scores the engine reads. RESULTS.md notes this under the test table. `uv run tools/prepare_corpus.py --data DIR --no-corrections` prepares a copy of the corpus with every correction undone, and `harmo results --uncorrected-data DIR` adds the engine's figures on it to RESULTS.md. Corrections elsewhere, found with `harmo labelfit`, fix analyses that name the wrong key or leave out a change of key, including ten of the BCMH chorale analyses.

## Accuracy

Accuracy scores the engine against one analysis of each piece, as AugmentedNet does. Labels are compared at every thirty-second note (a frame), and each column gives the share of frames that are right:
- **Key, degree, quality, inversion, root:** AugmentedNet's five features. Degree includes the secondary degree, such as the "/V" of V7/V.
- **Full:** the full reading, key and Roman numeral together, right only when all five features match. AugmentedNet calls this its Roman numeral accuracy.
- **Chord:** root, quality and inversion all match, whatever the key.
- **Numeral|key:** full, counting only the frames whose key is right, so it measures the Roman numeral alone.
- **Offered:** the share of frames whose full Roman numeral is among the readings the engine offers (defined below). The accuracy table prints the mean number offered beside it.
- **Key now, full now:** the reading a listener would hold at the moment, which is the best hypothesis in the beam two quarter notes later. The other columns score the retrospective reading, the best final hypothesis traced back through the piece, as AugmentedNet's do. The gap between full and full now shows how much the engine relies on later music to revise earlier labels.
- **Full eq, full eq now:** full and full now with notational equivalents of the expert's label also counted as right (see below).

## Full eq

**Full eq** (full, equivalents allowed) counts a frame as right when the engine's label is the expert's, or when it differs from the expert's label as given only by one of these conventions:
- **Seventh:** the expert labels a triad and then its own seventh chord on the same bass, or the reverse (V then V7), and the engine gives either label anywhere over the pair. The same holds within one expert label whose chord's seventh sounds in some of its frames but not all, as in a long V7 whose seventh sounds only in alternate bars: the engine may give the triad or the seventh chord anywhere in it. Kostka, Payne and Almén (2023) accept either label when the seventh "occupies only a portion of the chord's duration" (p. 219), as with seventh chords of all types (p. 247). A seventh entering in the bass (V then V42) changes the bass and inversion, so it does not count, nor does a triad against a seventh chord whose seventh sounds throughout or not at all.
- **Inversion:** the expert relabels one chord with another inversion as its bass moves (I6 then I), and the engine gives either label anywhere over the pair. Both name the same chord; Kostka, Payne and Almén (2023, p. 115) mark such a bass arpeggiation with figures alone or leave it unmarked.
- **Applied:** X/Y in a key against X in the key that Y stands for, with Y's mode from its case: V/V in C against V in G, viio7/ii in C against viio7 in d, or TAVERN's key-area labels such as I/V. Only the frame with the slash counts, not the rest of a key area. A chord applied to the tonic of the other mode (VI/i in a major key, a way of writing mixture) does not count, since that would credit the parallel key, and neither does one chord applied from two keys (V/V in C against V/IV in D).
- **Rootless:** V7 in any inversion against viio of the same key and tonicization, over the same bass (or with the V7 written in root position, which then names its silent root rather than a sounding bass), while the dominant's root is not sounding: they then name the same pitches (Burstein and Straus 2016, ch. 13; Kostka, Payne and Almén 2023, ch. 7). viio7 and viiø7 add the dominant's ninth, so they do not count.
- **Pedal:** where the score's lowest pitch class is held or restruck through two or more of the expert's labels, at least one of which leaves it out, the engine counts if it names the chord above the pedal in any inversion (where the expert's bass is not the pedal note), or the expert's chord at the pedal's start or end whose bass is the pedal note. Kostka, Payne and Almén (2023, ch. 13, p. 210) leave inversions above a pedal unmarked and hear the pedal as prolonging its own harmony. A pedal six-four between two statements of one root-position chord (I–IV64–I) counts the same way, so the engine may give that chord throughout (ch. 9, pp. 139–140); V–I64–V does not, since its six-four may be cadential.
  - Over a held bass that every label contains, the engine also counts if it names the expert's root-position chord in the inversion over the held bass: IV64 against IV over a held tonic, or I64 against I over a held dominant. Kostka, Payne and Almén write IV over a tonic pedal without a figure (p. 210, Example 13-9) and the same chord as the pedal six-four IV64 (pp. 139–140). Both labels name the same chord, so this never credits another chord: V against I or I64 still does not count.
- **Timing:** the engine gives the expert's label, or one of the equivalents above, within an eighth note (`--timing-tolerance`, in quarter notes). No source gives a value, so it was measured on `tune`: the timing credit grows from 1.5% of frames at a sixteenth to 2.8% at an eighth and 4.4% at a quarter, so each further frame of reach credits less beyond an eighth (0.75, 0.65, then 0.40 points per frame), and a quarter note begins to reach whole neighboring chords.

Genuinely different readings never count: a cadential six-four read as V, a leading-tone seventh chord read as V7, an applied chord read from another key, relative or parallel keys, a tonicized area read as a modulation beyond the applied chord itself, or roots a third apart. `bench`, `diagnose` and RESULTS.md report how many frames each equivalence credits, in each corpus.

## Expert agreement

Expert agreement scores the engine against two analyses of the same piece, where a piece has them (`agreement`, `agreement-tune` and `tune-tavern`):
- **Where the analysts agree,** the target is for the top reading to match them at the square root of their pairwise agreement rate, about as often as a third expert would. The reading held at the moment (the one behind `full now`) is scored against the same target.
- **Where they disagree,** the measure is how often both readings are among those the engine offers ("both offered"). How often the top reading matches either analyst is reported beside it.
- **The full eq column** counts two analysts whose labels are equivalents of each other as agreeing, and the engine as matching an analyst when its label is an equivalent of theirs.
- **Offered readings** are up to four distinct readings held by hypotheses within a score margin of the best, two quarter notes after the moment, as a listener who has heard a little further might entertain them. The bench reports the mean number offered, so that coverage is read against how much is offered.

## Coverage by layer

Coverage by layer offers keys and chords on their own rather than as parts of whole readings, so that a rival reading in one key does not take an offered place from a reading in another. Every other figure is unchanged by it.
- A key's or chord's **shortfall** at a slice is the best score in the beam two quarter notes later minus the best score of a hypothesis there that holds the key or chord for the slice. A chord is its root, quality and inversion, as in the chord column.
- Up to four keys are offered, those whose shortfall is within the key margin, smallest first, and up to four chords the same way.
- Numerals pair each offered key with each offered chord, since a numeral follows from a chord and the key it is read in (Kostka, Payne and Almén 2023, pp. 54, 65). Up to four are offered, ranked by the sum of the two shortfalls and within the numeral margin. Each takes the tonicization of the best hypothesis holding its key and chord, or none if no hypothesis holds both.
- `bench` prints, for each set with two analyses, how often both analysts' keys, chords and numerals are offered where they differ in that layer, and the mean number offered in each layer. `bench --compare` gives a 95% interval for each change (the `by layer` lines).

## Listener measures

Listener measures describe the engine as a listener who hears the piece once, from left to right. `bench` prints the first three; `harmo results` reports all of them.
- **Revision window:** how far before the end of a piece all its final hypotheses still descend from one hypothesis. Following every final hypothesis back through the hypotheses it extends, slice by slice, until they meet gives their latest common ancestor; the window runs from the start of the slice after it to the end of the piece, in quarter notes. Over that stretch the engine has not yet settled on one account of what it heard. Its median and quantiles are taken over the pieces of a set.
- **Stability:** how often the key and the chord change per bar in the readings held at the moment (the best hypothesis's key and the best chord hypothesis's chord, in the beam two quarter notes later), beside how often they change in the main analyst's labels and in the top reading. Only frames the analyst labels count. RESULTS.md also sorts the changes of the key held at the moment by how they arise: those the best hypothesis makes itself, those where another hypothesis takes the lead that already reads the moment before in the new key, and those undone within four quarter notes. A further column counts the **settled** changes of that key: only changes between frames where the key is settled (see the next item), passing over the open frames between them, so that C, then frames open between C and G, then G counts one change, and C, open frames, then C counts none.
- **Key status:** at each moment, in the beam two quarter notes later, the **rival key** is the key of the best hypothesis that reads the moment in another key than the best hypothesis does. The key is **open** when that hypothesis scores within the interpretive margin of the best, and **settled** otherwise or when there is no rival key. The gap between the two scores follows Temperley's ratio of the two most probable keys as a measure of tonal clarity (2007, pp. 116–118). Over the frames the main analyst labels, the bench reports the share open at margins 0.5, 1 and 2, and how often the key held is the analyst's on open and on settled frames. On pieces with two analyses it also gives the share open where the analysts' keys differ, in the disagreement classes "tonicization vs modulation" and "different key, same chord", and where their keys agree.
- **Offer delay:** how soon each expert label's reading is first offered, for every analysis of each piece, in full, key and chord. Full is looked for in the joint list of offered readings, and keys and chords in those offered by layer. The beam after each slice is read for the label's first slice and for the latest slice of the label heard so far, and the delay runs from the label's onset to the start of the first slice whose beam offers the reading. Each label is followed until two bars after its onset or until its end, whichever is later. RESULTS.md gives the median delay, the shares offered within a beat, a bar and two bars, and the share not offered within that time.
- **Calibration:** how often a reading held in the beam matches an analyst, by how far it falls below the best. On a piece with two analyses, a reading matches when it is either analyst's, so that a second analyst's reading counts as right. Whole readings are banded by their score gap, and keys and chords by their shortfall, out to 8, with no limit on how many are counted. Each band gives the readings per frame and the share of them that match. The default offer margins and the interpretive margin were chosen from it (see [Settings](search.md#settings)).
- **Spans marked open:** the share of the top reading's spans that `analyze` would mark with `?` at several interpretive margins.

## Cadence detection

Cadence detection measures how well the cadences implied by the key layer's readings match those that analysts label. The detected cadences take no part in the engine's analysis: [docs/design/cadence-layer.md](design/cadence-layer.md) records a cadence layer that was designed and not built, because the key errors it would revise arise away from cadences. The detector (`src/cadence/`) reads the readings held at the moment, and also the top reading, and names each cadence's arrival, type (PAC, IAC, HC or DC) and key. `harmo results` and `bench --cadences` report it, and it changes no other figure.
- **Labels:** DCML's annotators label cadences by Caplin's definitions (PAC, IAC, HC, DC, EC and PC), but When in Rome's RomanText conversions drop them, so `tools/prepare_corpus_cadences.py` reads them from DCML's tables at pinned commits: for the main analyses of Mozart's piano sonatas (53 movements with 1,081 cadences; K. 311/ii does not load), and for 15 BPS first movements whose DCML analysis When in Rome converts and music21 reads (374 cadences), as a separate `DCML.json` that no other measure scores. DCML's ABC tables of the Beethoven quartets mark phrase endings but no cadences. As a weaker source, the phrase endings marked `||` in the main analyses of the 371 Bach chorales (1,955, one per fermata) and of TAVERN's 27 pieces (1,066 by the first analyst) count without a type. The manifest lists each piece's files under `cadences`.
- **Matching:** a detected cadence matches a label when its final chord arrives within a quarter note of the labeled chord's onset, paired one to one, the closest first. Precision and recall are given by type, with the confusion between types, the detections that match no label per 100 bars by corpus, and the share of matched cadences whose key is the analyst's.

## Keeping a change

Before benching a change, write down which `diagnose` error kind it targets and about how many frames are at stake. These are the checks currently used to decide whether to keep a change. They have changed as the engine and its measures have, and they can change again when one no longer fits the kind of change being judged:

| check | passes when |
|---|---|
| **Accuracy** | Full on `tune` improves and its 95% interval excludes zero, or the interval of the layer measure the change targets does. A change aimed at coverage passes instead when coverage at an equal number offered improves with an interval that excludes zero, and neither full nor full eq falls |
| **No corpus harmed** | no corpus loses more than about 1 full point |
| **Coverage** | how often both readings are offered where analysts disagree does not fall: keys and chords as offered by layer, and full as offered in the joint list |
| **Mechanism** | `diagnose` shows most of the gain coming from the targeted error kind |
| **Not a convention** | where a change is kept for its full gain, full eq improves too and its 95% interval excludes zero |
| **Stability** | settled key changes per bar on `tune` move toward the analysts' rate, or do not move away from it, while the share of frames marked open does not rise by more than its gain in key now |

**Intervals.** `bench --compare` resamples the pieces of each set with replacement, 1000 times and paired by piece, and prints a 95% interval for every change. This includes the change in coverage for each set with two analyses.

**Coverage.**
- Judge keys and chords by layer, and full on the joint list. Keys and chords are offered on their own in coverage by layer (see [Coverage by layer](#coverage-by-layer)), so a rival reading in one layer takes no offered place from the other, and the key and chord lines of `by layer` decide the check. Full coverage is read from the joint list of offered readings. The key and chord columns of the joint list are still reported, but a fall in them alone does not fail a change.
- Compare each coverage at an equal mean number offered: full at an equal mean of the joint list, and keys and chords at an equal mean offered in their own layer. On `agreement-tune`, coverage rises several points for each extra reading offered, so otherwise a change could win or lose coverage only by offering more or fewer readings. When the means differ, rerun the side that offers more with a smaller margin (`--offer-margin` for the joint list, `--key-offer-margin` or `--chord-offer-margin` for a layer) until they agree within about 0.02, or interpolate between two such reruns.
- Check keys and chords on their own, because a change can keep full coverage by offering more keys for the same chord while offering fewer chords, or by offering more chords in one key while offering fewer keys.
- Coverage counts as fallen only when the 95% interval of its change lies entirely below zero.
- A change that raises `offered` without raising the mean number offered also counts in its favor, as long as it passes the full checks.

**Masked changes.** full needs the key and the chord both right, so a chord-layer change shows only where the key is right, and a key-layer change only where the chord is right. Judge each change on its own layer's measure as well. A chord-layer change that clearly improves `chord` and `numeral|key` but leaves full flat is recorded as **masked** rather than rejected, and tried again once key accuracy improves.

**Conventions.** A change whose full gain disappears under the equivalents measure was teaching the engine to match a notational convention, such as where a seventh starts or how a pedal's chords are inverted, rather than to hear the music better. Reject it, however large its full gain. A change that raises full eq without raising full fixes readings the experts would accept, and counts in its favor.

**Side effects.** A gain that shows up mostly outside the targeted error kind is a side effect. Report it, but do not accept the change as a fix for that kind.

## Runtime

Runtime splits the search's CPU time between the chord layer (proposing chords and the chord rules), the key layer (proposing readings in keys and the key rules) and the work they share (pruning, storing and the final ranking). `bench` prints it after each run. `harmo results` also runs the sets a second time with no limit on chord hypotheses (`--chord-hypotheses 0`), to show what the limit costs in accuracy and coverage and what it saves in time.

