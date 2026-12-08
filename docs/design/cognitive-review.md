# How well the engine models a listener, and what an overhaul could gain

This review compares the engine's architecture with what is known about how listeners hear harmony, and asks which differences could explain the errors that remain. It was written after round 28, when accuracy had stopped moving (full 59.9 and full eq 73.7 on `tune`). Nothing in the engine was changed. Figures quoted without a source are from [RESULTS.md](../../RESULTS.md) at commit 0c3c3e5; figures marked **measured here** come from six small measurements made for this review and described under [Measurements made for this review](#measurements-made-for-this-review).

Terms used throughout, for a reader new to the project:
- **Frame:** a thirty-second note of the score. Every percentage of "the music" is a share of frames.
- **Full:** the share of frames where the engine's key and Roman numeral both match the expert's. **Full eq** also accepts labels that write the same hearing another way.
- **Hypothesis, beam:** an interpretation of the music heard so far, and the 80 best of them that the search keeps.
- **Segment:** a stretch of music heard as one chord. A segment has one chord and one bass note, and so one label.
- **Chord layer, key layer:** the two groups of rules. Chord rules decide where chords change and what they are, without seeing a key; key rules read each chord in a key.
- **The reading at the time, the final reading:** what the engine believes two quarter notes after a moment, and what it believes at the end of the piece.
- **Both offered:** where two experts disagree, how often the engine offers both of their readings.
- **Tonicization, modulation:** a brief turn toward another key written with applied chords such as V/V, and a real change of key.

## Summary

**The engine is a faithful model of a listener in most respects that can be checked, and most of its departures from a listener do not cost accuracy.** Its memory spans, its revision window, its small set of live alternatives and its left-to-right evidence all sit within what experiments report. Five departures were examined and found not to matter: the size of the beam, the lack of learned chord-to-chord expectations, the lack of memory for repeated bars, labelling habits of single collections, and the time unit.

**Three departures plausibly do matter:**
1. **Everything is flat.** A segment has one label for its whole span, and a passage has one key. Listeners and analysts hear nested structure: a harmony that keeps its root while its bass or seventh changes, and a key region inside a home key. Experts write labels at different depths of that structure, and the engine has to pick one depth and treat the others as rival hypotheses. In 10.9% of `tune` the engine has the expert's key and root and another figure (inversion or seventh), and where one side changes figure inside the other's single label, it is the expert four times in five (3.3% of the music against 0.8%, measured here).
2. **The scores are not calibrated beliefs.** Each rule weight was set alone, by sweeping it while the others stood still. The engine's errors lean one way: on pieces held out from the count, 8.9% of the music, net, is lost to confusions that run more often in one direction than the other (for example the expert's I6 read as I twice as often as the reverse; measured here). A listener's belief is also a sum over all the ways a key could be right, where the engine reports the single best hypothesis.
3. **The experts are not listening.** They analyse with the whole score in view. The engine's reading improves steadily with delay (key 76.3% with no delay, 79.6% at two quarter notes, 82.3% at eight, 83.2% at the end; measured here), so part of the distance to the experts is hindsight that the listener model rules out by design.

**The ranked proposals:**

| rank | proposal | what it should move | confidence |
|---:|---|---|---|
| 1 | Figures inside a harmony: a layer for bass and seventh below the chord's root | chords both offered (33.2% now); up to 3.3 points of full that are one-sided | medium for offers, low to medium for full |
| 2 | Fit the weights together as one probability model, and report beliefs as sums | the 8.9 points of one-sided error; calibration of every margin | medium for some gain, low for a large one |
| 3 | Keys inside keys: one hypothesis holds a home key, a region and an applied chord | keys both offered; the flips of the key at the time; little full | medium for offers and stability, low for full |
| 4 | Phrase endings that the engine hears, as boundaries of memory in every style | key errors outside the chorales | low to medium |
| 5 | A committed key at the time, changed only on a clear lead | key changes at the time (0.21 per bar against the experts' 0.10) | medium for stability, low for accuracy |
| 6 | Memory spans counted in beats, not quarter notes | pieces in 2/2, 3/2, 6/8 and 3/8 | low |
| 7 | A second, retrospective pass (outside the listener constraint) | the part of the gap that is hindsight | not recommended without a decision |

Each has a cheap first experiment, given under [Proposals](#proposals).

## The engine beside the listener, point by point

Each point states what is known, what the engine does, and a verdict.

### What is represented

- **Known.** Listeners hold a hierarchy of tones, chords and keys, learned from exposure, in which a chord is heard in a key and keys lie nearer or farther apart ([Krumhansl and Kessler 1982](https://bibbase.org/network/publication/krumhansl-kessler-tracingthedynamicchangesinperceivedtonalorganizationinaspatialrepresentationofmusicalkeys-1982); [Krumhansl 1990](https://academic.oup.com/book/40395); Bharucha's network of tones, chords and keys and its learned version, [Tillmann, Bharucha and Bigand 2000](https://doi.org/10.1037/0033-295X.107.4.885)). Lerdahl's tonal pitch space nests these levels and measures the distance between chords and between key regions ([Lerdahl 2001](https://academic.oup.com/book/32497); [Lerdahl and Krumhansl 2007](https://doi.org/10.1525/MP.2007.24.4.329)).
- **Engine.** Slices of sounding notes, chord segments with a bass, and one key reading per segment with at most one applied level (V/V). Keys are 44 spelled tonics. A change of key costs the same whatever the two keys are (`key.modulation` charges 1 for any change), and returning to the key just left costs as much as leaving it.
- **Verdict.** The levels match. **The nesting is missing, and it matters** (proposals 1 and 3). Two smaller differences do not matter: the engine reads spelling (C♯ against D♭) and fermatas from the page, which a listener cannot hear, but so do the experts it is compared with.

### How evidence accumulates

- **Known.** A sense of key forms within a few notes or chords and is updated continuously ([Toiviainen and Krumhansl 2003](https://doi.org/10.1068/p3312)). Models that weigh pitch classes by a decaying memory track it well: [Huron and Parncutt 1993](https://auditory.org/postings/2017/79.html) found a half-life near one second best for sensory memory, while a key once established is still felt 15 to 20 seconds into a new key ([Farbood 2016](https://doi.org/10.1525/MP.2016.34.1.71)). Probabilistic models treat key-finding as Bayesian inference over pitch-class sets with a high probability of staying in the key ([Temperley 2007](https://libcat.library.tamu.edu/Record/in00004601997)).
- **Engine.** `key.context_profile` fits each key to the pitch classes heard so far, halving their weight every 16 quarter notes back to 64; `key.segment_profile` fits the current bar; `key.modulation` is the cost of leaving a key. This is Temperley's model with a memory trace added.
- **Verdict.** **Matches.** The half-life (8 to 16 seconds at common tempos) sits between the sensory figure and the figure for an established key. One difference matters for reporting: the engine names the key of its single best hypothesis, where a Bayesian listener's belief in a key is the sum over every interpretation in that key (proposal 2).

### Expectation and surprise

- **Known.** Listeners predict what comes next, and expected chords are processed faster ([Bharucha and Stoeckig 1986](https://core.ac.uk/download/193648639.pdf); [Bigand and Pineau 1997](https://link.springer.com/article/10.3758/BF03205524)); the effect is cognitive, not only acoustic ([Bigand et al. 2003](https://lead.ube.fr/wp-content/uploads/2023/09/000001-sensory-versus-cognitive-components-in-harmonic-priming.pdf)). Expectation is well modelled as statistical learning of sequences, with a long-term model of the style and a short-term model of the piece ([Pearce 2018](https://doi.org/10.1111/nyas.13654); [Harrison et al. 2020](https://doi.org/10.1371/journal.pcbi.1008304)). Surprise and uncertainty shape the experience ([Huron 2006](https://doi.org/10.7551/mitpress/6575.001.0001); [Cheung et al. 2019](https://pubmed.ncbi.nlm.nih.gov/31708393/)), and cadences are the most predictable points of a phrase ([Sears et al. 2018](https://doi.org/10.1080/09298215.2017.1367010)).
- **Engine.** Expectation enters through particular rules: a dominant expects its tonic (`function.dominant_resolution`), an applied chord its target, an unconfirmed key its cadence. Some charge a cost when the expectation is raised and repay it when it is met. There is no general model of which chord follows which, and no measure of surprise in the output.
- **Verdict.** **Departs, and for accuracy it does not matter.** A chord-to-chord model learned from the experts' own labels prefers the expert's chord over the engine's in only half of the engine's chord errors (50% against 47% for roots; measured here), which agrees with round 14's finding from a textbook chart of progressions. The engine's wrong chords are as well-formed as the right ones. A surprise measure would still serve teaching, since it is what a student feels at a deceptive cadence.

### Revision

- **Known.** Listeners do reinterpret: melodies that mislead about their key cause measurable revision, in trained and untrained listeners alike ([Cecchetti, Herff and Rohrmeier 2022](https://doi.org/10.1111/cogs.13165)). Jackendoff argued that a listener must hold several analyses in parallel and select among them, since a single analysis that backtracks cannot explain how quickly an ambiguity resolves ([Jackendoff 1991](https://doi.org/10.2307/40285529)). Temperley's dynamic programming is such a parser ([Temperley 2001](https://penguinrandomhouse.com/books/659042/the-cognition-of-basic-musical-structures-by-david-temperley)). Analysts describe the same thing as retrospective reinterpretation ([Schmalfeldt 2011](https://www.mtosmt.org/issues/mto.11.17.3/mto.11.17.3.monahan.php)).
- **Engine.** Revision by promotion: a hypothesis that scored lower takes the lead when later music favours it. Later listening corrects 7.5% of the music and spoils 3.2% ([spoiling.md](spoiling.md)); the stretch still open to revision at the end of a piece is 7 quarter notes at the median.
- **Verdict.** **Matches**, and round 27 showed that the revision is driven by music heard soon after, not by distant hindsight. The engine's revision is free and immediate, though, where a listener holds a committed reading until the evidence is clear (proposal 5).

### Memory and attention

- **Known.** Working memory holds about four items ([Cowan 2001](https://pubmed.ncbi.nlm.nih.gov/11515286/)). Listeners are local: tension follows the cadence just heard, not the large plan ([Bigand and Parncutt 1999](https://doi.org/10.1007/s004260050053); [Tillmann and Bigand 2004](https://doi.org/10.1111/j.1540-594X.2004.00153.x)); the effect of returning to the home key is weak beyond short spans ([Cook 1987](https://www.taylorfrancis.com/chapters/mono/10.4324/9781315090757-2/perception-large-scale-tonal-closure-nicholas-cook)); even experts cannot tell whether a piece ends in the key it began in ([Marvin and Brinkman 1999](https://www.sciencegate.app/document/10.2307/40285801)).
- **Engine.** A beam of 80, but only about nine keys and four offered readings at a moment, and no memory of the home key apart from the key signature.
- **Verdict.** **Matches where it counts.** The beam is wider than a mind, but a beam sixteen times wider gains 0.09 full (round 11), and a reading that scores more than 1.75 below the best is an expert's less than one time in fifty. The lack of a home key matches the listener and costs little: the key is wrong at the opening on 0.29% of the music and at the end on 0.16% ([home-key.md](home-key.md)). Memory for repeated passages is absent and also does not matter (measured here: the engine already labels 93% of exactly repeated bars alike, and where it does not, the first hearing is right no more often than the later one).

### Metre, timing and grouping

- **Known.** Listeners hear a hierarchy of beats and prefer chord changes on strong ones ([Palmer and Krumhansl 1990](https://scilit.com/publications/d528df96c8371aec9f6daba31b81e889); [Temperley and Sleator 1999](https://doi.org/10.1162/014892699559616)). Memory runs in seconds, not note values, and key is found best at five to seven notes per second ([Farbood et al. 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4286482)). Phrase endings are heard as events: the brain marks them ([Knösche et al. 2005](https://www.cbs.mpg.de/meg-and-cortical-networks/signal-analysis-and-modelling/phrase-structure-music)), working memory is updated at boundaries ([Sridharan et al. 2007](https://www.pubmed.gov/17678862/); [Zacks et al. 2007](https://pubmed.ncbi.nlm.nih.gov/17338600/)), and tension is judged in a window that moves from cadence to cadence (Bigand and Parncutt 1999).
- **Engine.** Metric levels come from the time signature. Every span of memory and look-ahead is in quarter notes, and tempo is not read. Phrase boundaries limit the key rules' memory only where the score prints a fermata, which is to say in chorales; cadences and phrases are otherwise read after the search and change no reading.
- **Verdict.** Metre **matches**. The time unit **departs with small effect**: experts' chords last a median of one quarter note in 4/4, 3/4 and 2/4 but two in 2/2 and 3/2 and one and a half in 6/8 (measured here), so the harmony follows the beat while the engine's memory follows the quarter note; accuracy by metre shows no clear penalty (proposal 6). Grouping **departs and may matter**: the listener's memory is shaped by phrase endings in every style, the engine's only in chorales, where stopping the context at fermatas gained 2.8 points (round 2) (proposal 4).

### Hierarchy

- **Known.** Theories of tonal structure are hierarchical: harmonies are prolonged by other chords, and keys contain regions ([Lerdahl and Jackendoff 1983](https://doi.org/10.7551/mitpress/12513.001.0001); Lerdahl 2001; [Rohrmeier 2011](https://doi.org/10.1080/17459737.2011.573676)). Listeners respond to nested structure when local structure is held constant ([Koelsch et al. 2013](https://eprints.lancs.ac.uk/id/eprint/73828)), but the effect is shallow and short-range (Cook 1987; Tillmann and Bigand 2004).
- **Engine.** Flat sequences in both layers, with two devices that stand in for depth: applied chords, and a second "level of detail" for brief chords held beside the beam (round 15).
- **Verdict.** **Departs, and it matters** in the way the summary states. The evidence asks for a shallow hierarchy of two or three levels, which is also what experts' labels encode.

### Learning against fixed rules

- **Known.** Tonal knowledge is acquired implicitly from exposure (Tillmann, Bharucha and Bigand 2000), and untrained listeners match trained ones on most tasks ([Bigand and Poulin-Charronnat 2006](https://doi.org/10.1016/j.cognition.2005.11.007)). The systems closest to harmo in structure learn their parameters: a hidden Markov model of key and chord ([Raphael and Stoddard 2004](https://dblp1.uni-trier.de/rec/journals/comj/RaphaelS04.html)), a model that segments and labels together with hand-written features and fitted weights ([Masada and Bunescu 2019](https://doi.org/10.5334/tismir.18)), and a modular system with a beam search over learned chord and key models ([McLeod and Rohrmeier 2021](https://infoscience.epfl.ch/record/292857)). Neural models ([AugmentedNet](https://zenodo.org/records/5624533); [Micchi et al. 2020](https://doi.org/10.5334/tismir.45); [Chen and Su 2021](https://doi.org/10.5334/tismir.65); [ChordGNN](https://arxiv.org/abs/2307.03544); [RNBert](https://ismir2024program.ismir.net/poster_322.html)) read the music in both directions and learn each collection's habits with its labels.
- **Engine.** Cited rules with about forty weights and many constants, each set by hand and checked by sweeping it alone ([sweeps/](../../sweeps)).
- **Verdict.** Fixed, cited rules are the project's premise and are compatible with learning: Temperley's key profiles are already corpus counts. **How the weights are set departs from both the listener and the comparable systems, and plausibly matters** (proposal 2).

### The bass and the melody

- **Known.** The top voice is the most salient ([Trainor et al. 2014](https://doi.org/10.1016/j.heares.2013.07.014)); the bass carries timing and harmonic support ([Hove et al. 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC4104866), contested by a [replication](https://pmc.ncbi.nlm.nih.gov/articles/PMC5293018)); a chord's root is heard through the intervals above candidate roots ([Parncutt 1988](https://doi.org/10.2307/40285416)). Models that explain each note as a chord tone or an ornament of another note in its voice exist for free textures ([Finkensiep and Rohrmeier 2021](https://infoscience.epfl.ch/record/290874)).
- **Engine.** Notes are pooled across voices. The bass is the lowest chord tone of the segment under several rules; the melody matters only to cadences and phrases.
- **Verdict.** **Departs; the stake is real but the remedy is not voices as such.** Judging ornaments within their own voice lost 0.7 full in round 9. What the bass needs is a place in the model as something that moves while the harmony stays (proposal 1).

### The target: an analyst, not a listener

- **Known.** Analysis is done with the score, repeatedly and with hindsight; Lewin distinguished the perception at a moment from the later perception that revises it ([Lewin 1986](https://music.arts.uci.edu/abauer/4.3/readings/Lewin_Theory_Phenomenology_modes_of_perception.pdf)). Annotators differ in habit as well as hearing: four experts agreed on 73% of simple chord labels in popular songs and 54% of detailed ones ([Koops et al. 2019](https://dare.uva.nl/id/1857994f-43d8-4274-af15-8d6acb3637c0)); the annotation standard behind the Mozart sonata labels fixes many such choices by rule ([Hentschel, Neuwirth and Rohrmeier 2021](https://doi.org/10.5334/tismir.63)).
- **Engine.** Scored against written analyses, with full eq to credit differences of practice.
- **Verdict.** **A real mismatch that the listener model accepts on purpose.** It bounds what any causal design can reach (proposal 7). Habits of single collections are a small part of it: giving each collection its own preferred direction for every confusion would add 1.4 points over one direction for all (measured here).

## Where the remaining errors come from

On `tune`, 40.1% of the music differs from the expert and 26.3% still differs under full eq. The viewer surveys put about 6% of the music as wrong, 12% as defensible and 22% as practice ([inspection.md](inspection.md)). Against that:

- **Same harmony, another figure: 10.9% of the music** (measured here), of which 6.6 points are the inversion alone, 3.4 the seventh alone and 1.0 both. This is the largest single block, larger than all key errors that are not practice (3.8%). Full eq credits roughly two thirds of it. It is also where the engine offers both experts' readings least often: 24.7% when they differ in inversion.
- **Key differences that are grain, not hearing: 11.6% of the music.** The engine and the expert name the same chord and place a change of key differently, or one writes applied chords where the other changes key ([key-split.md](key-split.md)). Round 23 called these "errors of grain, not of timing".
- **Chord errors that are errors: about 3% of the music** ([chord-survey.md](chord-survey.md)), mostly in spans whose notes do not spell one chord clearly. Where two experts agree on the root of such a span, which they do in 90% of them, the engine has it in 74%. Rounds 20 to 28 found no evidence in the notes just heard that separates them ([retained-tones.md](retained-tones.md)), and the chord-succession test here finds none in the chords around them. No proposal below is aimed at these with confidence.

The first two blocks are what a flat model must get wrong when the target is written at varying depth. That is the basis for ranking the nested structures first and third.

## Proposals

### 1. Figures inside a harmony

**The idea.** Split the chord layer's unit in two. A **harmony** is a root and quality over a span. Inside it, a **figure** track records the bass and whether the seventh sounds, and may change while the harmony stays: I to I6, V to V7 to V42, the six-four to its dominant. Alternatives of figure are held inside the harmony's hypothesis and are not separate hypotheses in the beam.

**Cognitive basis.** A prolonged harmony whose bass moves is the simplest case of hierarchy in every theory cited above (Lerdahl and Jackendoff 1983; Lerdahl 2001; Rohrmeier 2011). The root and the bass are heard by different means (Parncutt 1988; Hove et al. 2014). Rameau's distinction between the fundamental bass and the sounding bass is the same split.

**What it changes.** `src/engine/model.rs` (a chord segment holds a list of figure spans); the `Bass` and `BassRival` hooks in `src/engine/chord_hooks.rs` become hooks of the figure track; `chord_bass*.rs`, `chord_seventh_*.rs`, `chord_six_four.rs` and `chord_cadential_bass.rs` move to it; `src/output/` renders one label per figure span. [layers-in-the-engine.md](layers-in-the-engine.md) describes how a layer is added. Key rules would no longer be offered a change of key at every change of inversion.

**What is at stake.**
- **Offers.** Chords both offered stands at 33.2%, the weakest of the three figures that judge a change. The inversion and seventh classes are 36% of all frames where two experts disagree, and both are offered on 24.7% and 57.6% of them. A rival bass is now a chord hypothesis of its own (`chord.bass_rivals`), so it takes one of the 40 places for chord hypotheses, and before the layers were split rival basses cost 6 points of keys offered ([layered-listener.md](layered-listener.md)). Of the inversion readings that are not offered, most were pruned or never formed. Held inside a harmony, a second figure would take no place. A gain of ten points or more in chords both offered is plausible.
- **Full.** 3.3% of the music is lost where the expert changes figure inside one engine label, against 0.8% the other way, and 3.5% where both give one figure to the same span and differ.

**Risks.** Experts follow both practices for the bass ([bass.md](bass.md)), and simple rules for when the figure changes have lost before: keeping the struck bass gained 11.5k frames and lost 40.8k (round 17). The layer makes the alternatives cheap to hold; it does not by itself say which the expert wrote. Full may move little.

**Constraints.** Fits all three: figure rules read only music heard, each is one of the existing cited rules, and the trace gains a statement students need ("the harmony is still the dominant; its bass has moved").

**Tried before.** Rival basses as chord hypotheses (kept, round 9), bass "as heard so far" (round 17, rejected), a seventh or bass entering inside a span (chord-survey idea 4, not built). None gave the figure its own unit.

**First experiment.** No engine change: within each harmony span of the final reading, read the figure beat by beat (the lowest chord tone struck on or held into the beat; the seventh from where it enters) and count frames turned right and wrong against the expert, and how often both experts' figures appear among the two best figure readings per beat. The bound is the 10.9%; the test is whether the gains on the 3.3% exceed the losses on frames now right. Beside it, rerun round 14's two oracles (`--oracle boundary` and `boundary-chord`): their difference bounds what hearing every change of figure would buy.

### 2. Fit the weights together, and report beliefs as sums

**The idea.** Keep every rule and citation. Treat the summed score as the log of a probability, and fit all weights together so that the experts' readings are as likely as possible, in place of sweeping one weight at a time. Then report the belief in a key or chord at a moment as the sum over the hypotheses that hold it.

**Cognitive basis.** Listeners' knowledge is statistical and jointly learned (Tillmann, Bharucha and Bigand 2000; Pearce 2018). Temperley recast his own preference rules as probabilities for this reason ([Temperley 2007](https://libcat.library.tamu.edu/Record/in00004601997); [Temperley 2009](https://doi.org/10.1080/09298210902928495)). Masada and Bunescu's model is harmo's structure (segments, hand-written features, one score) with fitted weights.

**What it changes.** A fitting command beside `sweep` in `src/bench/`; the path scorer that `probe-splice` already uses to score a reading the search did not keep; default weights in `src/rules/`, each with the fit as its provenance. For sums, the code in `src/output/` that names the key at the time.

**What is at stake.** A model of this kind fitted by maximum likelihood matches the expected and observed totals of each rule, so one-sided confusions shrink. They now cost 8.9% of the music net on held-out pieces: I6 read as I (12.0k frames against 6.2k the other way), V read as V7 (10.3k against 5.1k), a minor key read as its relative major (4.4k against 2.0k), and a long tail. The engine also changes chord less often than the experts (1.63 against 1.79 per bar). Not all of this is reachable, since a confusion can be one-sided because the evidence is missing. A gain of half a point to two points of full is a fair expectation, with every margin calibrated as a by-product.

**Risks.** Fitting to one expert's labels can learn habits; the project's check that a change is "not a convention" and the second-expert check apply unchanged and are the safeguard. Weights lose their one-line provenance. Sweeps may already sit near the joint optimum, in which case nothing moves.

**Constraints.** Rules stay cited and causal. Traces improve: a calibrated score can be shown as a probability.

**Tried before.** No. Every weight and constant was set one at a time (rounds 3 to 7 and since).

**First experiment.** Offline, with no change to the search. For each piece, take each rule's total along the final reading and along the best path constrained to the expert's labels (the oracle modes of round 13 reward the expert's reading; with a large weight on every frame they yield that path). Fit weights by a structured perceptron on four fifths of `tune` and run `bench --weights` on the rest. Keep going only if full on the held-out fifth rises outside its interval and the one-sided share falls. For sums: in `bench`, name the key at the time by the summed score of each key's hypotheses at a few temperatures and compare key at the time and the undone changes per bar.

### 3. Keys inside keys

**The idea.** A key reading becomes a short path: home key, an optional region inside it, an optional applied chord inside that. V/V for one chord, a four-bar turn to the dominant, and a modulation confirmed by a cadence are then one structure at three depths. Entering a region costs by how far it lies from the key around it; returning costs nothing. Whether a region is written as applied chords or as a change of key is decided when labels are written, and both are offered.

**Cognitive basis.** Regions nested in keys with distances between them are the core of tonal pitch space (Lerdahl 2001), and perceived key distance follows the circle of fifths and relative keys ([Krumhansl and Kessler 1982](https://bibbase.org/network/publication/krumhansl-kessler-tracingthedynamicchangesinperceivedtonalorganizationinaspatialrepresentationofmusicalkeys-1982); [Thompson and Cuddy 1989](https://doi.org/10.2307/40285455)). The original key stays in memory for 15 to 20 seconds (Farbood 2016), which is the listener's version of a region that has not yet replaced its home.

**What it changes.** `Function` in `src/engine/model.rs`; `function_vocabulary.rs`; `key_modulation.rs`, `key_confirmation.rs` and `key_absent_tonic.rs`, which now imitate nesting with charges and refunds; label rendering in `src/output/`; key eq in `src/bench/` becomes a property of the model, not of the measure. The viewer already draws tonicizations inside the surrounding key.

**What is at stake.**
- **The merge that spoils readings.** Round 27 found that 67.5% of spoiled frames are decided by the cost of a later change of key that both paths share, mostly `key.modulation`: a path that heard a stretch in another key must pay to come back. With nesting, coming back is free, so that comparison changes for 2.2% of the music spoiled and 4.6% corrected. The direction of the net is not known.
- **Offers and stability.** Tonicization against modulation is both offered on 80.5% of its frames and would be offered always. 18% of the flips of the key at the time were between an applied chord and the same chord in another key when round 8 counted them ([cadence-layer.md](cadence-layer.md)), and would not be flips.
- **Full.** Little. 5.96% of the music is pivot placement or an applied chord against a key, all credited as practice already; choosing the expert's depth is the judgment that rounds 10 to 12 and 23 could not make from causal evidence.

**Risks.** Every earlier change that made leaving a key cheaper helped wrong departures as much as right ones (rounds 10 to 12). Nesting changes the cost of returning, which was not tested, but may meet the same symmetry.

**Constraints.** Fits. It is the reading Kostka, Payne and Almén describe when they leave tonicization against modulation to the analyst, and the trace can say "heard inside C major".

**Tried before.** Not as a representation. `key.brief_return` (round 11) charged the opposite: returning from a short area. Nested keys exist only in the viewer's drawing.

**First experiment.** No search change: a probe on `agreement-tune` that takes each frame where the experts differ as tonicization against modulation or as a different key for the same chord, and asks whether the other expert's label can be derived from the final reading by rewriting a region as applied chords or the reverse. That bounds the offers gained. Then a rule-level trial of the one new cost: make `key.modulation` free when it returns to the key held before an area shorter than `established_area`, and read spoiled against corrected with `probe-spoils`.

### 4. Phrase endings as boundaries of memory, in every style

**The idea.** Let the phrase endings the engine hears, and not only printed fermatas, bound what the key rules remember and mark where a phrase's last chord is judged.

**Cognitive basis.** Bigand and Parncutt 1999; Knösche et al. 2005; Sridharan et al. 2007; Zacks et al. 2007, as above.

**What it changes.** `Slice.phrase` in `src/score/slicing.rs` is set from fermatas before the search; it would become part of a hypothesis, set by the phrase rules in `src/phrase/` as the music is heard. `key_context.rs`, `key_segment_profile.rs`, `key_phrase_close.rs` and `function_picardy_third.rs` read it.

**What is at stake.** The fermata stop gained 2.8 points on the chorales. Outside them the key is wrong on 5 to 27% of the music by collection. The cadence layer study found that key errors do not begin at cadences ([cadence-layer.md](cadence-layer.md)), which argues against a large effect; this proposal uses the boundary to limit memory, which that study did not test.

**Risks.** The phrase reader's endings at the time have an F1 of 45 to 55 outside chorales, so heard boundaries are noisy. A softer boundary gained less than a hard one in round 2.

**Tried before.** Cadence evidence added to the key rules (rounds 8, 11 and 13) and suspending the signature's pull after a cadence (round 10), all without gain. Not the memory boundary.

**First experiment.** An oracle: give the experts' phrase endings in MPS, BPS and TAVERN to `Slice.phrase` as if they were fermatas, for the two profile rules only, and bench those collections. If perfect boundaries gain less than half a point, stop.

### 5. A committed key at the time

**The idea.** Report at each moment the key the listener is committed to, and change it only when another key leads clearly, by sum (proposal 2) and by a margin.

**Cognitive basis.** A key once heard persists for many seconds (Farbood 2016), and revising a reading has a measurable cost (Cecchetti, Herff and Rohrmeier 2022). Working memory holds few items (Cowan 2001), so a listener is better described by one committed reading with a known rival than by a ranking that reorders at every chord.

**What is at stake.** The key at the time changes 0.21 times per bar against the experts' 0.10, and half of those changes are undone within four quarter notes; counted only where the key is settled, the rate is already 0.09. Accuracy may not rise: a flip moves toward the expert's key 51% of the time and away 28% ([tonicization.md](tonicization.md)).

**What it changes.** `src/output/` only; the search and final reading are untouched.

**Tried before.** Rules and search changes that hold a key against a near-tied rival were rejected (rounds 8 to 12). This is a report, not a rule.

**First experiment.** In `bench`, compute the committed key with the interpretive margin as the threshold and report key at the time, changes per bar and undone changes beside the present figures.

### 6. Memory in beats

**The idea.** Count the half-life of the key context, the length of an established key area and the other spans in beats of the metre.

**What is at stake.** Small, on the evidence: expert chords last twice as long in quarter notes in 2/2 as in 4/4, yet the engine's rate of chord changes relative to the expert's is similar across metres (0.86 to 1.06) and full differs by collection more than by metre. The look-ahead of two quarter notes is fixed by the project and is left alone.

**First experiment.** Bench the 2/2 and 3/2 pieces with `half_life`, `reach` and `established_area` doubled, and the 6/8 pieces with them at one and a half times, from a `--params` file.

### 7. A retrospective pass

A second pass that rereads the piece knowing its cadences, key areas and ending would model what an analyst does, and neural systems that read in both directions do the equivalent. It breaks the rule that no judgment may use music more than two quarter notes ahead, so it is recorded here only to size what that rule costs: between the reading at the time and the final reading lie 3.6 points of key and 4.3 of full, and the pedal study found cases that need both ends of a passage ([pedal.md](pedal.md)). It is not recommended unless the project decides to offer an analyst's reading beside the listener's.

## Ideas from the literature that the evidence here argues against

- **A learned model of chord succession** (in the manner of IDyOM). Measured here and in rounds 13 and 14: it does not separate the engine's wrong chords from the experts' right ones.
- **Memory of repeated passages.** Measured here: 10% of the music repeats an earlier bar exactly; the engine labels 93.0% of it as it did before and the experts 95.6%; where the engine differs from itself, the earlier label is right in 2.4k frames and the later in 2.9k.
- **A wider or differently pruned search.** Rounds 11, 12 and 22.
- **Evidence kept from notes just released.** Round 20.
- **A cadence layer to settle the key.** Rounds 8 and 13. It remains worth building for teaching and for cadence accuracy.
- **Labelling habits per collection.** Measured here: 1.4 points beyond what one calibration for all would give.
- **Explaining each note within its voice.** Round 9 lost 0.7 full with a simple form. A full note-level model (Finkensiep and Rohrmeier 2021) is a larger change than any above, with no measurement yet in its favour.

## Measurements made for this review

All are on `tune` with the default settings, from the binary built at commit 0c3c3e5. The scripts were throwaway and are not in the repository; each measurement is described closely enough to rebuild.

1. **Accuracy by delay.** `harmo bench --set tune --offer-lag N` for N of 0, 1, 4 and 8, with 2 and the final reading from RESULTS.md.

   | delay in quarter notes | key | full | full eq |
   |---|---:|---:|---:|
   | 0 | 76.3 | 50.4 | 63.2 |
   | 1 | 78.1 | 53.8 | 68.2 |
   | 2 (the reading at the time) | 79.6 | 55.6 | 70.5 |
   | 4 | 81.1 | 57.7 | 72.1 |
   | 8 | 82.3 | 59.0 | 73.0 |
   | end of piece (the final reading) | 83.2 | 59.9 | 73.7 |

2. **One-sided confusions.** From `harmo probe-runs --set tune`. A confusion is a pair of expert label and engine label with the relation of their keys. On half the pieces, find for each confusion which direction is more common; on the other half, subtract the frames of the rarer direction from those of the commoner; repeat with the halves exchanged. Net: 8.9% of frames with one direction for all collections, and 1.4% more where a collection's own direction differs.
3. **Chord succession.** From the same output: the experts' labels as sequences of mode and figure within a key, counted as single labels and as pairs on four fifths of the pieces. On the remaining fifth, for each run where the engine has the expert's key and another figure, compare the model's log probability of each label in its own reading's context. Roots differ (151k frames): the pair model prefers the expert on 50.1% and the engine on 46.8%. Inversion only (95k): 45.3% and 52.1%. Quality only (67k): 43.7% and 53.2%.
4. **Same harmony, another figure.** From the same output: frames where both readings have the same key, tonicized key and root, and different figures: 146,423 (10.91%). Seventh only 3.38%, inversion only 6.55%, both 0.98%. By span: the engine holds one label where the expert changes figure within the harmony 3.32%; the reverse 0.81%; the same span with another figure 3.52%; other 3.14%; both change at different places 0.12%.
5. **Repeated bars.** Each bar of each MusicXML score reduced to its set of notes (part, onset, duration, spelled pitch); a later bar identical to an earlier one, with at least three notes, is a repeat. 956 pieces whose bar lengths sum to the length of their labels were used. Repeats hold 134,944 frames. The expert's label equals the label at the same place in the first occurrence on 95.6% of them and the engine's on 93.0%. Where the expert's are equal, the engine is right on 67.1% of the first occurrences and 67.5% of the later ones.
6. **Metre.** By the first time signature of each piece: the median length of an expert label, and the ratio of the engine's changes of label to the expert's.

   | metre | pieces | key | full | median expert label, quarter notes | engine's label changes per expert's |
   |---|---:|---:|---:|---:|---:|
   | 4/4 | 628 | 79.4 | 61.0 | 1.0 | 0.90 |
   | 3/4 | 129 | 86.0 | 61.4 | 1.0 | 0.96 |
   | 2/2 | 45 | 85.1 | 58.3 | 2.0 | 0.94 |
   | 2/4 | 83 | 85.7 | 57.8 | 1.0 | 0.87 |
   | 6/8 | 46 | 85.6 | 59.8 | 1.5 | 0.86 |
   | 3/8 | 20 | 82.5 | 58.5 | 1.0 | 0.98 |
   | 3/2 | 5 | 85.0 | 57.3 | 2.0 | 1.06 |

## What the first experiments found (round 30)

Round 30 ran the first experiments of proposals 1, 2, 3 and 5. Each has its own record.
- **1. Figures inside a harmony** ([figures.md](figures.md)). Reading the figure beat by beat inside the final reading's harmonies loses 4.4 to 8.2 points of full, almost all through the bass: experts keep one figure while a walking or broken-chord bass moves through chord tones. Hearing every change of figure where the expert makes it would buy at most 2.1 points of full and 0.1 of full eq. As an offer, though, the figure heard at the beat pays: added to the chords offered, at an equal mean number offered, chords both offered rise from 33.2% to 38.0% on `agreement-tune`, the whole gain in the inversion and seventh classes. It is kept. A figure track to change the final reading is not recommended.
- **2. Weights fitted together** ([fitted-weights.md](fitted-weights.md)). A perceptron fitted on four fifths of `tune` and judged on the rest gains 0.42 full on held-out pieces but nothing under full eq, the one-sided confusions barely shrink, and a set fitted on all of `tune` fails the convention, stability and coverage checks. The hand-set weights sit near a joint optimum for full eq. Summing beliefs over hypotheses (tried under proposal 5) adds changes of key without adding accuracy.
- **3. Keys inside keys** ([nested-keys.md](nested-keys.md)). Rewriting brief areas of the final reading as the surrounding key would add 3.2 points to keys both offered, at 0.09 more keys per frame. Making the return from a brief area free lost key and full accuracy in all three forms, because it saves less spoiled music than it loses corrected music. The representation is not recommended.
- **5. A committed key at the time** ([committed-key.md](committed-key.md)). Holding the key until a rival leads by the interpretive margin brings key changes from 0.21 to 0.11 per bar, near the experts' 0.10, with almost none undone, but the key at the time is the expert's 2.5 points less often. It is reported, and changes no reading.

## A note on the sources

Paper pages could not be opened from the sandbox in which this review was written, so each source was checked against its abstract or catalogue record, not its full text. Three statements rest on memory of the source and should be checked before they are relied on: Jackendoff's argument for a parallel parser, Cook's limit of about a minute for tonal closure, and the form of Lerdahl's distance rules. No accuracy figure of another system is quoted here except AugmentedNet's, which are in RESULTS.md.
