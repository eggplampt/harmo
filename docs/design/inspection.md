# Inspecting the engine's shortfalls through the viewer

This record looks at places where the engine's top reading differs from the expert's analysis, one place at a time, as a musician would: with the score, the engine's reading, the readings it offered, what the listener held as the music went on, and the rules behind each. It asks how severe the differences are and what kind of change would address them. Nothing in the engine was changed.

The engine is the one of branch `viz-polish` (commit 9cc505a), whose figures are those of [RESULTS.md](../../RESULTS.md). The places were read in the score viewer (`harmo view`, see [commands.md](../commands.md#view)), with the expert's labels drawn in a lane of their own by the screenshot script described under [Reproducing this](#reproducing-this). The screenshots are in `runs/inspect/shots/`, which is not part of the repository; the links below point there.

## Summary

- **Most of the difference from the expert is not error.** Of 20 moments drawn at random from the music where the top reading differs from the expert, a musician would call the engine's label **wrong in 3**, a **defensible alternative in 6** and a **difference of labelling practice in 11**. The top reading differs from the expert on 40% of `tune`, so about 6% of the music is wrong in this sense (with 20 moments, anywhere from 2% to 14%), 12% is a reading another analyst could give, and 22% is the same hearing written another way.
- **The largest error group, the key, is the least severe.** Of the 12 random moments with the key wrong, one is wrong. In 73% of the music where the key differs, the chord is the same in root, quality and inversion: the two readings differ in where a change of key is placed, in whether a short area is a key of its own or an applied chord, or in the mode named for a shared tonic.
- **The errors that would mislead a student are few and of a few kinds:** a bass taken from a note that is not the bass, a key held where its tonic never sounds or where the tonic of the piece is read as another degree, and chords read out of a single line.
- **Later listening spoils some readings the listener had right.** In 4 of the 7 wrong places of the whole sample, the listener held the expert's reading at the moment and the top reading replaced it. Over `tune`, the top reading corrects 7.2% of the music that was wrong at the moment and spoils 3.1% that was right. No earlier round measured the two apart.
- **The ideas that follow from this,** in order: report the kinds of key difference and judge key rules on the part that is error; report what later listening spoils and look for the rules that do it; three narrow rules for the bass; a rule for the key a piece opens and ends in; and correcting the few analyses that do not fit their scores.

## How the places were chosen and judged

**The sample has 32 places on `tune`,** none on the test pieces, so that looking at them does not tune the engine to the figures it reports.

- **20 at random.** Every stretch where the top reading differs from the main analysis is a run. Runs were drawn with a chance proportional to their length, a fixed number from each group of collections (4 from the Beethoven quartets, 3 each from early choral music and the lieder, 2 each from the Beethoven sonatas, the Mozart sonatas and TAVERN, 1 each from the Haydn quartets, the textbooks, the Well-Tempered Clavier and the remaining pieces), which is roughly each group's share of the differing music. A moment was then drawn within each run. `tools/inspection/sample.py` draws the same sample again.
- **12 chosen.** For each of the eight largest error kinds of `harmo diagnose` outside timing and disagreement, the place of its largest example, taking the first-listed example in a piece not already chosen; and the longest differing run in the worst piece of four collections (lieder, early choral, Well-Tempered Clavier, Haydn quartets). These show the worst cases and are not counted in the estimates above.

**Each place was judged at the sampled moment** into one of four verdicts:

- **Wrong:** a competent musician would reject the engine's label: it names a chord, a bass or a key that the music does not support.
- **Defensible:** another analyst could give the engine's label; it hears the passage differently from the expert.
- **Practice:** the same hearing written another way: a tonicization against a short modulation, where a pivot is placed, how a six-four over the dominant is named, whether a passing seventh belongs to the chord, how fine the chords are cut, which mode names a shared tonic.
- **Expert questionable:** the expert's label fits the notes worse than the engine's, or does not belong to this place in the score.

The judgements are one reader's. A second reader would move some places between defensible and practice; the line between wrong and the rest is firmer, and the notes on each place say what decided it.

## The places

Bars are those of the score. **Offered** says whether the expert's reading was among the readings offered at the place, and **held** whether the listener held it at the moment. A name links to the screenshot of the final reading.

**The 20 random places**

| | piece, bar | expert | engine | verdict | what decides it |
|---|---|---|---|---|---|
| [R01](../../runs/inspect/shots/R01-final.png) | Beethoven, Op. 74/i, m. 213 | Eb: viio | c: iio | practice | Ten bars around a C minor triad reached by its own diminished seventh. The expert writes them as vi of E-flat, the engine as C minor. The chords are the same. Offered. |
| [R02](../../runs/inspect/shots/R02-final.png) | Beethoven, Op. 95/ii, m. 32 | D: vi | D: I | practice | The cello descends through the tonic triad and the expert labels each eighth note (I6, IV6, vi, I6). The engine reads one tonic chord. Not offered. |
| [R03](../../runs/inspect/shots/R03-final.png) | Beethoven, Op. 59 no. 1/iv, m. 46 | F: viio7 | C: I6 | defensible | A transition that alternates G7 and C: on the dominant of F for the expert until m. 48, in C for the engine from m. 42. At the moment itself a C-sharp passes between C and D, which the expert labels as a chord. Offered. |
| [R04](../../runs/inspect/shots/R04-final.png) | Beethoven, Op. 18 no. 5/iv, m. 140 | C: V65 | C: V7 | practice | The bass strikes B and then drops to G. The expert keeps the first bass, the engine the lowest. Offered. |
| [R05](../../runs/inspect/shots/R05-final.png) | Beethoven, Op. 109/i, m. 34 | B: V | F#: I | defensible | A sequence by fifths. Over a held F-sharp the expert hears a dominant with six-fours above it, the engine a tonic with neighbouring IV64 chords. Offered. |
| [R06](../../runs/inspect/shots/R06-final.png) | Beethoven, Op. 110/i, m. 60 | Ab: I6 | Ab: I | practice | The left hand strikes C and then A-flat below it; at the moment sampled A-flat is the lowest note. Offered. |
| [R07](../../runs/inspect/shots/R07-final.png) | Bach, chorale 288, m. 10 | A: IV | D: I | defensible | A Mixolydian chorale that begins in D and ends on A. The expert ends it IV–I in A, the engine I–V in D. Offered. |
| [R08](../../runs/inspect/shots/R08-final.png) | Monteverdi, Book 3 no. 7, m. 42 | Bb: V | d: III | **wrong** | Five bars of F and B-flat chords in alternation, with no D minor chord. The engine names them III and VI of D minor. Offered; [held for six beats and then revised](../../runs/inspect/shots/R08-moment.png). |
| [R09](../../runs/inspect/shots/R09-final.png) | Bach, chorale 58, m. 17 | D: V6 | b: VII6 | practice | Three beats on A and D chords inside B minor. Both analysts write a modulation to D, the engine VII6–III. Offered. |
| [R10](../../runs/inspect/shots/R10-final.png) | Haydn, Op. 20 no. 4/i, m. 183 | b: V | b: i64 | practice | F-sharp in the bass under B and F-sharp only. A six-four over the dominant, named either way. Not offered. |
| [R11](../../runs/inspect/shots/R11-final.png) | Mozart, K. 533/ii, m. 97 | Bb: bvii64 | Eb: iv64 | defensible | A chromatic passage through an A-flat minor six-four. Neither key gives it a function; the chords are the same. The engine cannot produce the expert's label. |
| [R12](../../runs/inspect/shots/R12-final.png) | Mozart, K. 533/i, m. 59 | C: I6 | C: I64 | **wrong** | A C major chord over E, then a scale that runs down alone to G. The engine takes the scale's G as the chord's bass. Offered; [held at first and then revised](../../runs/inspect/shots/R12-moment.png). |
| [R13](../../runs/inspect/shots/R13-final.png) | Schubert, Gute Nacht, m. 88 | D: II2 | D: V2/V | practice | Two ways to write one chord. |
| [R14](../../runs/inspect/shots/R14-final.png) | Brahms, Op. 22 no. 1, m. 13 | Bb: vi6 | F: ii6 | practice | The engine places the pivot into F three chords before the expert does. [The listener held the expert's reading](../../runs/inspect/shots/R14-moment.png) until the cadence in F. |
| [R15](../../runs/inspect/shots/R15-final.png) | Schubert, Einsamkeit, m. 43 | C: I64 | G: IV64 | defensible | Eight bars over a held G that begin and end on a G chord: a dominant with six-fours for the expert, a tonic with its V7/IV and IV64 for the engine. Offered. Just after, the engine reads the German sixth of m. 44 as a plain G chord, which is wrong. |
| [R16](../../runs/inspect/shots/R16-final.png) | Beethoven, WoO 73, m. 163 | Bb: V7 | Bb: I | **wrong** | A six-four over F before the dominant seventh. Both analysts name the bar V7; I64 would be the other usual name. The engine continues the tonic of the bar before and calls it root position. Not offered. |
| [R17](../../runs/inspect/shots/R17-final.png) | Beethoven, WoO 69, m. 82 | A: V43 | A: V65 | practice | The two analysts differ here, and the engine gives the second analyst's label. |
| [R18](../../runs/inspect/shots/R18-final.png) | Tchaikovsky, ex. 185b, m. 3 | F: V | d: VII | defensible | A modulating exercise. The expert passes through F (ii65–V–vi) before D minor; the engine takes D minor three chords earlier. [The listener held the expert's reading](../../runs/inspect/shots/R18-moment.png) until the next bar. |
| [R19](../../runs/inspect/shots/R19-final.png) | Bach, WTC I no. 20, m. 19 | d: viio7 | a: V6/iv | practice | A bar over C-sharp that leads to a D minor chord: a modulation for the expert, an applied dominant for the engine. Held at the moment. |
| [R20](../../runs/inspect/shots/R20-final.png) | Purcell, Z. 807, m. 130 | c: ii | g: v | practice | Seven bars around C minor over a ground in G minor: a modulation for the expert, V7/iv and iv for the engine. Offered. |

**The 12 chosen places**

| | piece, bar | expert | engine | verdict | what decides it |
|---|---|---|---|---|---|
| [T01](../../runs/inspect/shots/T01-final.png) | Beethoven, Op. 31 no. 2/i, m. 217 | d: i | d: i6 | **wrong** | The last twelve bars, the final tonic. D is struck on every downbeat; an arpeggio beneath it touches a lower F on a weak eighth note, and the engine takes that F as the bass of the whole chord, from m. 217 on. [Held as i for two bars](../../runs/inspect/shots/T01-moment.png), then revised. |
| [T02](../../runs/inspect/shots/T02-final.png) | Beethoven, Op. 131/v, m. 28 | E: i6 | E: bIII | defensible | Only G and B sound. E minor without its root or G major without its fifth. Held at the moment. |
| [T03](../../runs/inspect/shots/T03-final.png) | Beethoven, Op. 59 no. 2/iv, m. 97 | C: V6 | b: i | **wrong** | After a B minor chord in m. 89 a single line repeats B–C-sharp–D, and from m. 93 B–C–D, which leads back to the theme in C. The engine keeps the tonic of B minor for the four bars with C natural, which is not in that key's scale. Not offered. |
| [T04](../../runs/inspect/shots/T04-final.png) | Schubert, Die Stadt, m. 19 | c: viio43/V | g: viio43 | **wrong** | A diminished seventh over the tonic C that never resolves. The engine reads the passage in G minor, whose tonic never sounds. Offered; [the listener held C minor](../../runs/inspect/shots/T04-moment.png) and later music revised it. |
| [T05](../../runs/inspect/shots/T05-final.png) | Beethoven, Op. 18 no. 6/i, m. 102 | D: I | g: V | expert questionable | E-flat, G, A and C-sharp resolve to four bars of D major, and G minor follows. The engine reads a French sixth and the dominant of G minor. The expert calls the first chord V43 of D. |
| [T06](../../runs/inspect/shots/T06-final.png) | Monteverdi, Book 3 no. 3, m. 62 | a: V | a: V7 | practice | Sevenths pass over a held E chord. |
| [T07](../../runs/inspect/shots/T07-final.png) | Monteverdi, Book 3 no. 10, m. 13 | a: III | C: I | defensible | Three bars of C major. The expert keeps the mode's final as the key. Not offered. |
| [T08](../../runs/inspect/shots/T08-final.png) | Beethoven, Op. 18 no. 4/iv, m. 209 | c: I | C: I | practice | A coda in the major: C minor with a major tonic, or C major. |
| [T09](../../runs/inspect/shots/T09-final.png) | Coleridge-Taylor, Op. 57 no. 3, m. 28 | f: i | Ab: vi | **wrong** | The song is in F minor: it begins and ends on F minor over an F in the bass, and four bars of C7 lead to it. The engine reads all of it in A-flat major. Offered third; never held. |
| [T10](../../runs/inspect/shots/T10-final.png) | Bach, chorale 179, m. 8–10 | Eb: I | Eb: ii7 | expert questionable | The analysis does not fit the score from m. 2 on: its labels fall on other chords. `harmo labelfit` gives it the lowest fit of its collection. |
| [T11](../../runs/inspect/shots/T11-final.png) | Bach, WTC I no. 11, m. 12 | Bb: v7/ii | F: ii | expert questionable | A sequence by fifths in a piece in F. The engine's ii–V7–V7/IV–IV7 is the plainer reading. |
| [T12](../../runs/inspect/shots/T12-final.png) | Haydn, Op. 20 no. 4/ii, m. 63 | d: viio65/iv | g: viio6 | practice | The expert keeps the theme's key and writes applied chords; the engine modulates. Three bars later the engine is still in G minor where the cadence returns to D minor, which is wrong. |

| | wrong | defensible | practice | expert questionable |
|---|---:|---:|---:|---:|
| 20 random places | 3 | 6 | 11 | 0 |
| 12 chosen places | 4 | 2 | 3 | 3 |

## What recurs

### The key differs and the chord does not

**Twelve of the 20 random places differ in key, and one of them is wrong.** The others are a short area written as a key of its own or as applied chords (R01, R09, R19, R20), a change of key placed some chords earlier or later (R03, R14, R18), a held bass note heard as tonic or as dominant (R05, R15), a modal piece (R07), and a chromatic passage that no key explains (R11).

`tools/inspection/key_split.py` counts the same thing over `tune`. The top reading has another key than the expert on 16.9% of the labelled music:

| kind of difference | share of the music |
|---|---:|
| The chord differs too | 4.6% |
| Same chord, and the expert has the engine's key within eight quarter notes: a change placed earlier or later | 4.4% |
| Same chord, another key, not near | 4.2% |
| Same chord, and one side writes it as an applied chord | 2.3% |
| Same chord, same tonic in the other mode | 1.3% |

The inspector's key evidence shows why the rules cannot settle these. At R09 the engine's reading in B minor leads the expert's in D by 0.25, and what separates them is the charge for a change of key (`key.modulation`, 1.00) against the resolved dominant in the new key (`function.dominant_resolution`, 0.75). Both are right about the music; the analysts chose to write a modulation.

### Later listening spoils a reading the listener had right

**In four of the seven wrong places the listener held the expert's reading and lost it.** The viewer shows this directly: with the playhead on the moment, the label carries a folded corner, and the inspector says "Held at the time, revised later" and names what replaced it.

- **R12, K. 533/i, m. 59.** The listener hears [I6 on the downbeat](../../runs/inspect/shots/R12-moment.png). A scale then runs down alone to G, the span grows to hold it, and the [final reading](../../runs/inspect/shots/R12-final.png) is I64.
- **T01, Op. 31 no. 2/i, m. 217.** The listener holds i [for two bars](../../runs/inspect/shots/T01-moment.png). When the arpeggio touches the low F, the whole span, back to m. 217, becomes i6. The inspector of the [final reading](../../runs/inspect/shots/T01-final.png) says of i6 that it "was not among them at that time".
- **R08, Monteverdi, m. 42.** The listener holds V of B-flat from m. 42 to m. 44. D minor returns two bars later, and the reading that never left D minor wins: `key.modulation` (1.00) and `key.signature` (1.10) outweigh what the notes of the five bars say (`key.segment_profile`, 1.26 for B-flat).
- **T04, Die Stadt, m. 19.** The listener holds C minor; the final reading has G minor.

`tools/inspection/flows.py` compares both readings with the expert over `tune`, at every change in the notes:

| | share of the music |
|---|---:|
| Right at the moment and in the top reading | 52.0% |
| Wrong at the moment, right in the top reading | 7.2% |
| **Right at the moment, wrong in the top reading** | **3.1%** |
| Wrong in both | 37.7% |

The 3.1% that later listening spoils divides into the key (1.8%) and the chord within the right key (1.2%):

| what the top reading has wrong | share of the music |
|---|---:|
| In the key: another chord | 0.7% |
| In the key: only the inversion | 0.5% |
| Key: another key | 0.6% |
| Key: the next key, taken early | 0.5% |
| Key: the key on both sides, so that the excursion is not taken | 0.5% |
| Key: the previous key, kept late | 0.2% |

Not all of it is error. "The next key, taken early" is the pivot of R14 and R18, which the expert places later, and part of "the excursion is not taken" is the practice of R09. T01 and R12 are in "only the inversion", R08 in "the excursion is not taken".

### The bass is taken from a note that is not the bass

**Both wrong places among the eight random places with the key right are about the bass,** and so is the chosen place of the inversion kind.

- **A lower chord tone that arrives later becomes the bass of the whole span** (R12, T01). `chord.bass_note` takes the lowest chord tone heard anywhere in a segment. In R12 that tone belongs to a single line that sounds after the chord has stopped; in T01 it falls on a weak eighth note under a bass that is struck again on every downbeat.
- **A six-four keeps the root-position label of the chord before it** (R16). The F under the six-four is read as a fifth below the root, which the rule sets aside, so the span continues as I.
- **Where the bass strikes one chord tone and then a lower one, the experts keep the first** (R04, R06). This is the practice that [bass.md](bass.md) describes, and the engine's label is what sounds at the sampled moment.

### A key without footing

- **A key whose tonic never sounds** (T04, R08). Over `tune`, the top reading has 300 key areas in which it labels no chord as the tonic. They hold 2.6% of the music, and the key is right in 43% of it, against 84% where the tonic sounds. `key.absent_tonic` already charges such an area when it is left. These are what it does not catch, and they hold about 1.5% of the music with the key wrong.
- **The tonic of the piece read as another degree** (T09). The song opens with thirds alone, A-flat and C, then G and B-flat, which the engine reads as I and viio of A-flat; each return to the first third earns `function.dominant_resolution`. The F minor chord over F arrives in m. 3. From then on, leaving A-flat would cost `key.modulation`, and four bars of C7 leading to F minor are read as V7/vi and vi, which costs nothing more than V7 and i would earn. The inspector shows F minor 1.0 to 1.6 behind throughout, never close enough for the key to be marked open.
- **The last chord.** In 41 pieces of `tune` the expert reads the last chord as the tonic of a key the top reading does not end in. In 29 the two name the same tonic in the other mode, which is practice. In the other 12 the top reading ends the piece on a dominant or a submediant: Beethoven's Op. 111/i and Chopin's Op. 10 no. 12 end on a major tonic that the engine reads as V of the subdominant, T09 ends on vi, and four Bach chorales end as R07 does.

### A single line read as chords and keys

T02 and T03 are passages for one line or two notes. T02 is a fair reading of two notes. T03 is not: `chord.implied_harmony` keeps the harmony already heard under a single line, here a B minor chord, and the engine keeps it for four more bars after the line has turned C-sharp into C natural. `diagnose` counts 15% of `tune` as monophonic, and the top reading is right there nearly as often as elsewhere, so this is a rare failure and not a general one.

### The experts cut the chords finer

In R02, and beside the sampled moment in R06 and R12, the expert labels chords an eighth note long: each bass note of an arpeggiated triad, a passing chord, a run of parallel sixth chords. The engine reads the harmony they prolong. Full eq already credits part of this as a level of detail. The parallel sixth chords of K. 533/i, m. 58, which the engine joins into one V2, are the case where the coarser reading is wrong and not only coarser.

### The analysis does not fit the score

Three of the 12 chosen places are the expert's, not the engine's. Chorale 179 is the worst early choral piece by the figures (81% of it differs) because its labels are displaced, and `harmo labelfit --piece early-choral-bach-johann-sebastian-chorales-179` proposes moving the labels of m. 8–17 seven bars earlier. The chosen places are the worst cases, so this says nothing about how common such analyses are; none of the 20 random places is one.

## How severe the shortfalls are

**For an education tool,** what matters is what a student would be told that is false. About 6% of the music, by the random sample, carries a label a teacher would mark wrong; the sample is small, and the share could be 2% or 14%. The cases differ in weight:

- **Severe: a whole piece in the wrong key** (T09). Every label of the song is true of its chord and false of its function. This is rare: the worst piece of each collection was looked at, and one of the four is of this kind.
- **Moderate: a false statement about something basic,** such as a first inversion for the final tonic of a movement (T01), or five bars in a key that has no chord of its own there (R08), or a tonic kept under a line that has left its key (T03).
- **Mild: an inversion or a key that a teacher would correct in passing** (R12, R16, T04).

The 12% that is defensible matters less when the other reading is shown. The expert's reading was among those offered in 6 of the 8 defensible places of the whole sample, and in 5 of the 7 wrong ones. The 22% that is practice would not mislead a student, though a tool that marks work against the expert's labels would need to accept both ways of writing.

**Against an expert listener,** the fair comparison is with how experts differ from each other, which RESULTS.md gives for the pieces with two analyses under [Agreement with two experts](../../RESULTS.md#agreement-with-two-experts): they give different labels on about a sixth of the music. Practice and defensible readings together are about a third of the music here, on harder repertoire than the chorales and Mozart sonatas those figures come from. What sets the engine apart from an expert is the wrong 6%: an expert does not take a passing low note for the bass, does not lose the key of a song, and does not undo a reading that later music confirms.

**The figures overstate the shortfall and hide where it is.** Full on `tune` counts all 40% alike. Full eq credits about a third of it. The largest group in the tables, the key, is mostly practice, while the errors a musician would mark are spread thinly across the inversion, root and key kinds.

## What would address them

In order of what each could gain. Each says how it differs from what rounds 8 to 23 tried, as the other records in this folder describe them.

### 1. Split the key errors by kind, and judge key rules on the part that is error

**The problem.** Key rules have been judged by full and by the key figures over all of `tune`. About three quarters of the music with the key wrong has the expert's chord, and 11 of 12 such places in the sample are not errors. A rule that hears a real error better moves a small part of that music, and it moves the larger part, where analysts differ by habit, in whichever direction the rule happens to push. This fits what the earlier rounds found: every reform of the key signature rule lost (round 10), stronger confirmation and later changes lost (rounds 11 and 12), held dominants lost by as much as they gained on the subdominant side (round 22), and causal features of key timing "point toward the engine's errors" (round 23).

**The direction.** Report the kinds of key difference in `diagnose`, as the surface split reports clear and hard spans: a change placed earlier or later, an applied chord against a key, the other mode of the same tonic, and the rest. Then judge a key rule first on the rest, and on the others only as a guard. Whether full eq should credit a pivot placed a few chords away is a separate question for [measures.md](../measures.md); it credits a shift of up to a quarter note now.

**How this differs.** Round 23 measured when keys change and found that most differences were tonicizations and short areas; it did not separate the music where the chord is the same, and it kept judging on all of it. The criterion "not a convention" guards against a gain that is only practice, but it cannot point a search at the errors.

### 2. Measure what later listening spoils, and find the rules that do it

**The problem.** The top reading is better than the reading at the moment by 4 points, and that net figure hides 3.1% of the music that the listener had right and lost. Of the seven wrong places, four are of this kind.

**The direction.** Report the two flows in `diagnose`, by error kind. Then ask of each rule whose value for a span changes as the span grows whether the change should reach back to the start of the span. The bass is the clear case: a span's bass is the lowest chord tone anywhere in it, so a note at the end of a long span renames its beginning (T01, R12), and "only the inversion" holds 0.5% of the music, about as much as an accepted round gains. For the key, the 1.8% needs the split of idea 1 first, since part of it is pivot placement.

**How this differs.** Round 17's "bass as heard so far" is close: it gained 3.6k frames and lost 2.5k. That was judged over all inversion errors, where the two practices cancel. Here the target is only the music where the listener's own earlier reading matched the expert, which is a narrower and cleaner set, and the measure says how large it is. Rounds 21 and 22 asked whether the search or the rules prefer the top reading (the rules do, at 89% of frames) and whether more hypotheses in the final ranking help (they do not); neither asked which of the final ranking's revisions are for the worse.

### 3. Three narrow rules for the bass

**The problem.** The three wrong inversions of the sample each have a cause that can be stated without touching the practice that round 17 could not move.

- **A single line that follows a chord does not give it a new bass** (R12). `chord.implied_harmony` already keeps the harmony under such a line; the bass should stay as well.
- **A bass struck again on each strong beat is not replaced by a lower chord tone between the beats** (T01).
- **A fifth below the root on a strong beat, held until a dominant, is a six-four** (R16), and not the unaccented fifth that `chord.bass_note` sets aside.

**How this differs.** Round 17 tested blanket choices between the struck bass and the lowest one and lost three frames for each one gained, and round 23's bass-part rival put the analyst's chord in the beam without changing the top reading. These are specific figures of the kind that recent accepted rules address, such as the applied chord before a six-four in round 21. Each will gain little, perhaps a tenth of a point.

### 4. The key a piece opens in and ends in

**The problem.** A key chosen from the first second of thin music can last the whole piece (T09), and 12 pieces of `tune` end on a chord that the top reading does not call a tonic.

**The direction.** Let the opening key wait for the first full chord, where `key.opening_tonic` now judges whatever sounds first; and give the final ranking, which may use the whole piece, a reason to prefer a reading that ends on its tonic. The four modal chorales show that this must stay a preference.

**How this differs.** Round 10 narrowed the opening key by the opening bass and found no gain from modal finals in Monteverdi. This is about the tonic chord at the two ends of a tonal piece. The music at stake is small, about 0.2%, but T09 is the kind of error a reader notices first.

**Tested in round 25 and rejected** ([home-key.md](home-key.md)): neither waiting for the first full chord nor preferring a reading that ends on its home tonic gains, and in T09 the right reading does not survive to the end.

### 5. Correct the analyses that do not fit

Chorale 179 costs as much as a small rule gains, and `labelfit` already finds it. Looking through the lowest-fitting analysis of each collection, as round 18 did for slips of inversion, is a day's work. The odd labels of T05 and T11 are judgement and should stay.

### What not to pursue

- **Single lines** (T02, T03): rare, and where the engine is wrong the notes offer little to hear.
- **The level of detail** (R02): a practice, already credited in part.
- **Making the key rules prefer a modulation over a long applied area, or the reverse:** the collections disagree. The Haydn quartets and TAVERN write long areas as applied chords (T12), the lieder and chorales write short ones as keys (R09). One weight cannot serve both, which is the reason for idea 1.

## What the viewer showed, and what it lacks

- **The whole-piece map changed two verdicts.** R07 looked like a modulation at the wrong moment until the map showed a piece that begins in D and ends on A. R18 looked like a missed key until the lanes showed the engine's D minor as the next key taken early.
- **The playhead and the folded corner make the spoiled readings visible,** which is how the second pattern was found.
- **The viewer has no lane for the expert's labels.** The screenshot script draws one from `harmo inspect`. A lane in the viewer itself, given an analysis file, would make this kind of inspection routine.
- **A score of many staves pushes the lanes below the window** (the five-part madrigals), so the reader must scroll between the notes and the labels.
- **Some titles are file names or missing** ("madrigal.3.7", "bps_17_01", "Untitled" for the TAVERN pieces).

## Reproducing this

The tools are in `tools/inspection/`. They read the harmo binary from `HARMO` and the corpus from `HARMO_DATA`, and keep the output of `harmo inspect` in a work directory.

```sh
export HARMO=target/release/harmo HARMO_DATA=data
uv run tools/inspection/sample.py WORK                  # the 20 random places
uv run tools/inspection/place.py WORK PIECE_ID TIME     # one place as text: labels, notes, offers, rules
uv run tools/inspection/key_split.py WORK               # the kinds of key difference, key areas, last chords
uv run tools/inspection/flows.py WORK                   # what later listening corrects and spoils
uv run tools/inspection/key_ends.py WORK                # the key wrong at the start and the end of each piece
uv run tools/inspection/pages.py WORK runs/inspect/pages
cd viewer && HARMO_BROWSER=/path/to/chromium node e2e/expertShots.mjs ../tools/inspection/places.json ../runs/inspect/pages ../runs/inspect/shots
```

`tools/inspection/places.json` lists the 32 places with their verdicts. The times are in quarter notes from the start of the piece, as `harmo inspect` prints them.

The counts of `key_split.py` and `flows.py` weigh music by its length between changes of label or of notes, where the bench counts frames of a thirty-second note, and they match labels as `inspect` writes them. Their totals differ from RESULTS.md by under a point (the top reading right on 59.2% here).
