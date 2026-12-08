# Defensible readings

Almost every measure of the engine asks whether it gives the reading an expert gave. The project's aim is different: to find where harmonic analysis is determined and where it is open to interpretation, and to give readings a competent analyst could defend. This record sets out what "defensible" can mean, what evidence can judge it without leaning on the engine's own rules, what was measured, and what was built. Round 20's engine is measured throughout. [measures.md](../measures.md#the-engine-as-a-third-analyst) defines the measures that came of it.

## The question

The question is whether a competent teacher would accept a reading, not whether it is the reading a particular expert wrote. The sources treat the two as different:
- Kostka, Payne and Almén tell students that "in many cases, more than one correct answer is possible" (2023, p. xvi), and of a passage that may tonicize or modulate, that "there is no right or wrong here—there are just the interpretations of different listeners" (p. 299).
- Temperley, testing his program against Kostka's analyses, sets apart a difference that "is hardly an error" because "the program's interpretation is a well-established one" (2001, p. 163), an analysis that "is not ridiculous" though a note "might better be treated as ornamental" (p. 164), and output he considers "definitely incorrect" (p. 154). Of his key program's errors on tonicized passages he says most "seemed quite reasonable and arguably correct" (2007, p. 93).
- Schultz et al. hold that "harmonic indeterminacy is not simply a matter of random error, but rather reflects fundamental disagreements concerning the nature, meaning, and purpose of harmonic analysis", so that "the 'correct answer' is not clear cut" (2018, p. 67).

A reading is **defensible** here when a competent teacher would accept it as an analysis of the passage. Three kinds of evidence could show that without consulting the engine's rules, scores or margins:
1. **Another expert gives it.** A second analysis of the same piece is the strongest evidence the corpora hold. It shows what experts write, which is less than what a teacher accepts: a teacher marking an analysis accepts readings they would not have chosen.
2. **It passes a test** drawn from the textbooks, of the reading against the notes or against the expert's label. Such a test is only as good as its record on experts' own labels, since those are competent by assumption: a test that experts fail is not a test of competence.
3. **A teacher judges it,** without knowing where it came from.

Full eq is not one of these. It counts two labels as one reading written two ways, and deliberately leaves out readings that differ in substance.

## What a second analysis shows

173 pieces of `tune` and `test` have two analyses: Bach chorales, Mozart's sonatas and TAVERN's variations. On them the engine can be scored as one more analyst, and the figures are in [RESULTS.md](../../RESULTS.md#the-engine-as-a-third-analyst). On `agreement`, with labels compared under full eq:
- **The engine differs from an expert far more often than experts differ from each other.** The two experts match on 90.7% of the music, and the engine matches each of them on 78.3% and 78.0%, a gap of 12.6 points.
- **It has not learned one analyst's habits.** It is developed against the main analyses, and matches the second analysts as often. A measure that rewarded moving toward particular analysts would show here first, as a rate with the main analyst above the rate with the second.
- **A second analysis clears about a fifth of its departures.** Where the engine departs from one expert, it matches the other 19.3% of the time. The top reading is some expert's reading on 82.3% of the music, 4 points more than its agreement with either one. On a piece with one analysis, about that share of what is counted as error would be cleared by a second analysis, and more by a third.
- **Its departures are mostly unlike experts'.** Counted kind by kind, 8.7 points of the engine's 21.9 points of departure are within the rates at which experts depart from each other and 13.1 are beyond them. It departs by a root a step away 8.5 times as often as experts do, by a root a third or a fifth away about 3 times as often, and in the relative key or a key a fifth below more than 3 times as often. It departs about as often as they do in adding or dropping an applied reading (1.4), leaving out a seventh (1.3) and reading a key a fifth above (1.5), and less often than they do in reading the parallel key (0.6). Where the ratio is near 1, moving the engine further toward the main analyst would fit that analyst and not the music.

These figures say how often, not which. A departure of a kind that experts often make is not thereby defensible, and they give no verdict on a piece with one analysis.

## The target where two experts agree

Where two experts agree, the target for the engine has been the square root of their rate of agreement. The reasoning is that if each expert matches one ideal analysis at a rate *p*, independently, two agree at *p*² and a third expert matches their shared reading at *p*. The arithmetic is right. Its assumptions were tested as far as two analyses allow:
- **Independence holds as far as the engine can test it.** With the engine as a third reader, the three pairwise rates fix each reader's rate of matching the ideal, and all three should then agree at the product of those rates. On `agreement` they agree on 60.6% of frames against 59.9% predicted under full, and 73.5% against 74.4% under full eq; no set is further than 1.1 points from its prediction. The engine's departures are thus spread about evenly over the music where experts agree and where they differ, as errors made without regard to the experts would be.
- **Uneven difficulty moves the target little.** If some music is harder than the rest, experts agree mostly on the easier music, and a third expert would match them there more often than the square root says, so the target is a floor. Taking the square root within each corpus, within each class of the surface split or within each piece, and averaging over the frames where the experts agree, raises the full target on `agreement` from 90.7 to at most 91.0, and the full eq target from 95.2 to at most 95.4. Difficulty that varies from chord to chord cannot be measured without a third analysis.
- **One ideal analysis is not needed.** Under the project's view that several readings can be valid, *p* can be read as the rate at which an expert gives the reading most experts give. The target then asks the engine to give the common reading as often as an expert does. It cannot tell a defensible minority reading from an error, but it bounds them: a third expert would miss the shared reading on about 4.8% of the frames where two agree under full eq, and the engine misses it on 18.9%. At most 5 of those 19 points are the kind of variation experts show.
- **A target without the assumption gives the same answer.** If the engine read as one more analyst, it would match an expert as often as experts match each other, whatever makes them differ. That gap is 12.6 points under full eq and 16.2 under full, against 13.1 and 17.0 for the square-root target.

What cannot be checked is whether the two analysts of a piece worked independently of each other. Under full eq, the chorales' two analyses match on 97.9% of frames, TAVERN's on 93.7% and the Mozart sonatas' on 89.1%; if a pair shared a draft or a convention, their agreement overstates how often an independent expert would match them, and the target is too high for that corpus.

## Tests of a single reading that were rejected

Two tests that would have classed each departure on its own were measured on the two-analysis pieces of `tune` and rejected. Each was asked to do two things: pass the readings on which experts depart from each other, which are competent by assumption, and pick out the engine's departures that a second expert shares.

**Support from the notes.** The test compared how well the reading's chord and the expert's chord fit the notes of the span (the fit of the [surface split](../measures.md#the-surface-split)), the share of the sounding time that belongs to the chord, and the share taken by tones outside it that are neither left by step nor otherwise ornamental in Temperley's sense (2001, p. 152) or Schultz et al.'s (2018, pp. 68–69). Experts fail it more often than the engine does:

| where one reading's chord differs from an expert's | the engine's departures | experts' departures from each other |
|---|---:|---:|
| the chord fits the notes worse than the other expert's | 33.8% | 41.0% |
| under half of the sounding time belongs to the chord | 6.0% | 16.0% |
| a fifth or more is taken by unexplained tones outside the chord | 7.1% | 13.4% |

The engine's departures that pass are shared by a second expert 14.5% of the time and those that fail 10.1%, too small a difference to class a frame. Fitting the notes is what the engine's chord rules already do, so the test is circular in effect as well as invalid: experts depart from each other where they hear past the notes, and the engine departs where the notes mislead it.

**Kinds of difference that the textbooks leave open.** The test licensed a departure when its relation to the expert's label is one a source calls a matter of interpretation: the same chord read in a key that the other reading tonicizes nearby (Kostka, Payne and Almén 2023, pp. 298–299; Temperley 2007, p. 93), the same chord read in the key of the neighbouring key area, as when two readings place a change of key at different chords (pp. 312, 314), the same key and chord with and without an applied reading (p. 288), and two chords that the sounding notes cannot tell apart (pp. 121–122, 240; Schultz et al. 2018, p. 67). These licences cover half of the experts' departures from each other (50.1%) and a third of the engine's (35.1%). A second expert shares 20.4% of the licensed departures and 14.2% of the rest. The other half of the experts' own departures lies in kinds no source licenses as such, roots a third or a fifth apart and inversions among them, so a label's relation to the expert's does not decide whether it is defensible.

The engine's own score gap, which marks a span as open to interpretation, was not considered as a test, since it is the engine's rules judging themselves.

## Judging the reading directly

The remaining evidence is a judge. `harmo review` writes a blind sheet ([measures.md](../measures.md#blind-review)): the engine's readings where it departs from the experts, mixed with experts' own readings, which a sound judge accepts, and with labels moved from another bar, which a sound judge rejects.

No teacher was available, so the sheets were first read by language-model judges told to judge as a teacher of harmony would. That tests the method and gives a first figure. It is not a teacher's judgment, and the figures below are not in RESULTS.md because no command can reproduce a judge. Two sheets were written with seed 1 from `tune`: one from the pieces with two analyses, and one from five corpora with one analysis each (the Beethoven quartets and sonatas, Haydn's quartets, the lieder and the Well-Tempered Clavier).

| readings accepted | two analyses, one judge | one analysis, first judge | one analysis, second judge |
|---|---:|---:|---:|
| misplaced labels | 1 of 20 | 2 of 20 | 2 of 20 |
| experts' readings where two experts differ | 22 of 24 | | |
| experts' readings where the engine differs | | 20 of 24 | 20 of 24 |
| the engine's readings that a second expert gives | 8 of 8 | | |
| the engine's readings that no expert gives | 24 of 36 | 30 of 36 | 29 of 36 |

- **The controls separate.** The judges reject nearly all misplaced labels and accept most experts' readings, so their verdicts carry information. The two judges of the second sheet agree on 77 of 80 items. An earlier sheet of 88 items from the two-analysis pieces, built by hand before the command existed, gave the same picture from two judges: 22 and 24 of 36 of the engine's readings accepted, 1 of 20 misplaced labels each.
- **Most of the engine's departures are accepted.** Two thirds of the spans where it differs from both experts are accepted, and about four fifths of those where it differs from the only expert, which is as often as that expert's own reading is accepted there. Every reading that a second expert gives is accepted, as it should be.
- **The acceptance rate is an upper view, and the gap to experts a lower one.** A teacher accepts more than they would write, the engine's reading is shown within the engine's own analysis, where it is consistent with its neighbours, and the judges are lenient to an unknown degree: the experts' readings they reject (2 of 24 and 4 of 24) show some strictness, and the three misplaced labels they accept, among them a dominant seventh over a cadential six-four, are readings a teacher might indeed let stand. What the controls cannot show is whether the judges catch a wrong reading that fits most of the notes. The truth for the engine lies between the two views: it departs from an expert about 2.4 times as often as a second expert does, and most of those departures are tenable on their face.
- **A span is not a frame.** The sheets hold spans of a quarter note or more in which the engine's reading and the analyst's both stand still. Shorter departures, and those where a change of chord is timed differently, are not sampled.

The judges being language models of one family is the main weakness. The sheet and the key are plain files so that a teacher, or several, can judge the same items.

## What follows

- **Report, alongside accuracy, the gap to the experts' own agreement and the kinds of departure against theirs.** They are in `bench` and RESULTS.md. The gap now also stands beside the target in the expert agreement tables.
- **Blind review is the measure of defensibility,** and the only one that reaches pieces with one analysis. It needs a judge and gives a rate for a sample, so it suits the end of a round, not each change.
- **Three changes to how a change is judged were proposed.** The first two were adopted and the third was replaced:
  1. **The square-root target is kept, and described as the rate at which another expert gives the experts' common reading,** an expert's rate and not a ceiling, which the measured unevenness of difficulty raises by under half a point. The gap to the experts' own agreement, which says the same without that assumption, is reported beside it ([measures.md](../measures.md#expert-agreement)).
  2. **A change aimed at a kind of departure that the engine already makes about as often as experts do must also gain against the second analyst** ([Keeping a change](../measures.md#keeping-a-change)). "About as often" is read from the departures table's own uncertainty: the kind's ratio has a 95% interval, from resampling the pieces, that reaches 1 or lies below it. No fixed tolerance was chosen, since none could be justified apart from how often the kind occurs and how it is spread over the pieces.
  3. **A teacher's review at the end of each round was proposed, but no teacher is available.** It is replaced by language-model judges, used only as a stand-in and kept out of the checks, as set out below.

### A language-model judge in place of a teacher

The stand-in is cheap: `harmo review` already writes the sheet and scores the verdicts, a sheet takes one prompt per judge, and the trial above shows the method working. It is sound only within limits, and these decide how it is used:
- **The controls are the evidence that the judge reads music,** and they show only that it rejects plainly misplaced labels and accepts most experts' readings. They cannot show whether it catches a wrong reading that fits most of the notes, which is the kind of error the engine makes. Its acceptance rate is therefore a measure of how tenable the engine's departures look, not of whether a teacher would mark them right.
- **The judges share the blind spots of their family,** which may also be the family of the agent that develops the engine. A change could please both for the same wrong reason, so a judge's verdict must never decide whether a change is kept.
- **A sheet is small.** With 36 of the engine's readings, a difference in acceptance of under about 20 points between two rounds is within chance, so only a large shift means anything.
- **No command reproduces a verdict,** so the figures cannot enter RESULTS.md, which holds only what `harmo results` computes.

The stand-in is therefore used as follows. At the end of a round, two judges of different model families, where available, read the sheets of seed 1 from `tune`, one from the pieces with two analyses and one from the corpora with one analysis, as in the trial above. The engine's acceptance rate is recorded beside the controls' in the round's notes, labelled as the verdict of language-model judges standing in for a teacher. It is void for the round if the controls do not separate, that is, if the judges reject most experts' readings or accept more than a few misplaced labels. It is read only for large shifts between rounds, and never enters [Keeping a change](../measures.md#keeping-a-change). The sheets stay plain files, so that a teacher's verdicts can replace the stand-in's whenever one is available.
