# A survey of chord errors through the viewer

This record looks at places where the engine has the expert's key and another chord: another root, another quality or another inversion. Each place was read in the score viewer as a musician would read it, with the notes, the expert's labels, what the listener held at the moment and the rules behind the reading. It asks which of these differences are errors, what in the music misleads the engine, and what kind of change would address it. Nothing in the engine was changed.

The engine is that of `main` at commit 1bb7d81, whose figures are those of [RESULTS.md](../../RESULTS.md). The places were read in pages written by `harmo view --expert` (see [commands.md](../commands.md#view)). The screenshots are in `runs/chord-survey/`, which is not part of the repository; the links below point there. Each place has `NAME-final.png`, the final reading with the inspector open, and `NAME-moment.png`, what the listener held with the playhead at the place.

## Summary

- **The music at stake is 12.0% of `tune`.** These are the frames where the key is right, the chord differs, full eq gives no credit and a second analyst, where there is one, agrees with the first: 160,714 of 1,342,170 frames. Roots a third apart hold 3.7%, roots a fifth apart 2.8%, inversions 2.2%.
- **A quarter of it is wrong.** Of 24 places drawn at random from this music, a musician would call the engine's chord **wrong in 6**, a **defensible alternative in 8**, a **difference of labelling practice in 8**, and the **expert's label questionable in 2**. That puts a wrong chord in the right key on about 3% of the music (with 24 places, anywhere from 1% to 6%).
- **Four things in the music account for most of the wrong places:**
  - a tone that sounds in one part of a span decides the label of all of it (7 of the 40 places, 5 of them wrong);
  - a dominant is followed by the tonic the engine expects although the notes spell another chord (R02 and three places found by a probe, all wrong; two more places have the same shape);
  - a pedal under changing chords (6 places, 3 wrong);
  - a chromatic leading tone that the engine leaves out of the chord (1 place wrong, and it recurs beside two others).
- **The largest groups by frames are not errors.** Where the engine cuts the chords finer than the expert, where the notes fit both chords, where V stands against vii, and where one line sounds alone, the sampled places are defensible or practice.
- **The ideas that follow,** in order: let a dominant's resolution be earned by the notes of the arrival; count a chromatic tone that rises a semitone as a chord tone; treat a pedal as a pedal; let a seventh or a bass that enters inside a span change the figure from there on, not from the start; three small corrections (a fifth passed over as the bass, grace-note basses, five labels).

## How the places were chosen and judged

**The sample has 40 places on `tune`,** none on the test pieces.

- **24 at random.** A run is a stretch of the music at stake with one pair of labels. Runs were drawn with a chance proportional to their length, a fixed number from each collection: 7 from the Beethoven quartets, 3 each from the Beethoven sonatas and the lieder, 2 each from TAVERN, the Mozart sonatas, Haydn and the Bach chorales, and 1 each from Monteverdi, the Well-Tempered Clavier and the variations. This is roughly each collection's share of the music at stake. A moment was then drawn within each run.
- **16 chosen.** For each of the eight kinds of difference, the longest run in each of two collections, in a piece not yet drawn, so that every collection and texture is seen at its worst. These are not counted in the estimate above.
- **3 from a probe** (D01 to D03), added after the second pattern below was found, to see it in its plainest form.

`tools/chord_survey/sample.py` draws the same 40 places again, and `tools/chord_survey/places.json` lists all 43 with their verdicts.

**Each place was judged at the sampled moment** into one of the four verdicts of [inspection.md](inspection.md):

- **Wrong:** a competent musician would reject the engine's chord: it names a root, a quality or a bass that the notes do not support.
- **Defensible:** another analyst could give the engine's chord.
- **Practice:** the same hearing written another way: a six-four over the dominant, a passing seventh, V against vii of the same degree, how fine the chords are cut, which note of an arpeggiated bass is named.
- **Expert questionable:** the expert's label fits the notes worse than the engine's.

The judgements are one reader's. A second reader would move some places between defensible and practice. The line between wrong and the rest is firmer, and the notes on each place say what decided it.

## The places

Bars are those of the score. **Kind** is how the two chords differ. A name links to the screenshot of the final reading.

**The 24 random places**

| | piece, bar | expert | engine | kind | verdict | what decides it |
|---|---|---|---|---|---|---|
| [R01](../../runs/chord-survey/R01-final.png) | Beethoven, Op. 95/iv, m. 79 | f: V | f: V7 | seventh added | practice | Over a held C the chords alternate between V7 and a six-four. The engine keeps one V7 for the bar, so the B-flat of the beat before stays in the label of a beat that has only C, E and G. |
| [R02](../../runs/chord-survey/R02-final.png) | Beethoven, Op. 130/vi, m. 119 | Ab: I6 | Ab: viiø7/IV | root third | **wrong** | C in the bass with E-flat and a B-flat that rises to C: the tonic sixth chord with an appoggiatura. The engine completes C, E-flat and B-flat to a half-diminished seventh on C, whose G-flat never sounds; the IV that follows earns `function.applied_resolution`. The listener first held iii. |
| [R03](../../runs/chord-survey/R03-final.png) | Beethoven, Op. 127/i, m. 175 | Eb: V/ii | Eb: IV7 | root third | **wrong** | A chain of sixth chords. On the second eighth an E natural enters and leads to F, the root of the ii that follows. The engine keeps IV7 (A-flat, C, G) and counts the E natural as a dissonance. |
| [R04](../../runs/chord-survey/R04-final.png) | Beethoven, Op. 130/vi, m. 143 | Ab: I | Ab: IV6 | root fifth | defensible | Viola and cello run down a scale in octaves under two long notes. The expert writes one chord a bar, the engine one a beat. Neither is clearly right. |
| [R05](../../runs/chord-survey/R05-final.png) | Beethoven, Op. 59 no. 2/i, m. 110 | C: V | C: V2 | seventh added | practice | Parallel sixth chords run down over an implied dominant. The expert writes V for the bar; the engine cuts it into V2, I6 and V43 and takes the passing F as a seventh. |
| [R06](../../runs/chord-survey/R06-final.png) | Beethoven, Op. 130/i, m. 94 | Gb: IV | Gb: IV64 | inversion | practice | All four instruments in octaves. The line ends on a low G-flat, which the engine takes as the bass of the chord of C-flat it has read from the line. |
| [R07](../../runs/chord-survey/R07-final.png) | Beethoven, Op. 18 no. 5/iv, m. 186 | A: I6 | A: V65/IV | seventh added | practice | C-sharp and E under a held A, and a beat later E and G. The engine reads both beats as one V65/IV, so the G of the second beat names the first. The listener held I6 for the first beat and the final reading replaced it. |
| [R08](../../runs/chord-survey/R08-final.png) | Beethoven, Op. 27 no. 1/i, m. 65 | Eb: I | Eb: I64 | inversion | **wrong** | A tonic chord over E-flat. Two beats later the left hand begins a scale on the B-flat below, which leads to the next bar. The engine takes that B-flat as the bass of the three beats before it (I64). The listener held I and the final reading replaced it. |
| [R09](../../runs/chord-survey/R09-final.png) | Beethoven, Op. 81a/i, m. 95 | c: i6 | c: viio43 | root step | expert questionable | B, D, F and A-flat sound for the whole bar and resolve to the tonic sixth chord in m. 96. The expert's i6 belongs to m. 96; the engine's viio43 fits m. 95. |
| [R10](../../runs/chord-survey/R10-final.png) | Beethoven, Op. 2 no. 3/i, m. 204 | C: ii | C: IV43 | root third | **wrong** | The right hand falls in octaves and sixths on the beats, the left answers in octaves off the beats: F major, C major over E, D minor, A minor over C. The engine joins the last two beats into one major seventh chord on F in third inversion and counts the bass D as a dissonance. |
| [R11](../../runs/chord-survey/R11-final.png) | Clara Schumann, Op. 13 no. 6, m. 4 | Ab: viio2/iii | Ab: IV64 | root third | **wrong** | A diminished seventh (B, D, F, A-flat) over the tonic A-flat, between two tonic chords. The engine reads IV64, whose D-flat does not sound on this beat, while D natural does. Its four closest readings are I, IV64, V43 and i: none holds the B and D natural. |
| [R12](../../runs/chord-survey/R12-final.png) | Schubert, Erstarrung, m. 4 | c: V64 | c: III | root third | defensible | Only E-flat and G sound over a bass that walks G, F, E-flat, D, E-flat. The expert hears the tonic of C minor without its root and labels each bass note; the engine reads the two notes as III. |
| [R13](../../runs/chord-survey/R13-final.png) | Schubert, Einsamkeit, m. 22 | b: V7 | b: viio2 | root third | practice | A line in octaves: F-sharp, then G, A-sharp, C-sharp, E. The expert keeps V7 with a ninth; the engine changes to viio7 when the F-sharp is left. |
| [R14](../../runs/chord-survey/R14-final.png) | Beethoven, WoO 66, m. 213 | A: V | A: I64 | root fifth | practice | A six-four over E before the dominant. The experts write V; the engine writes I64. |
| [R15](../../runs/chord-survey/R15-final.png) | Beethoven, WoO 68, m. 133 | C: V43 | C: ii | root fifth | defensible | D and F between a tonic and a tonic sixth chord, with bass and melody rising in tenths. The experts hear the passing V43; the engine reads the two notes as ii. |
| [R16](../../runs/chord-survey/R16-final.png) | Mozart, K. 280/iii, m. 48 | C: ii6 | C: IV | root third | defensible | F and A in the left hand under E falling to D. The experts read ii6 with an appoggiatura, the engine IV with a passing D. On the next beat F-sharp leads to G and the engine keeps IV, which is the pattern of R03. |
| [R17](../../runs/chord-survey/R17-final.png) | Mozart, K. 282/ii, m. 17 | Bb: viiø7/V | Bb: V65/V | root third | defensible | E, B-flat and D, with C and E-flat as a sixteenth-note neighbour. Both experts read viiø7/V; the engine takes the neighbour's C as the root of V65/V. The function and the bass are the same. |
| [R18](../../runs/chord-survey/R18-final.png) | Haydn, Op. 20 no. 1/iii, m. 2 | Ab: IV64 | Ab: viio6 | root fifth | defensible | A tonic pedal with neighbour chords above it. The expert writes one IV64 for three bars; the engine follows the chords above the pedal and names their own lowest note as the bass. |
| [R19](../../runs/chord-survey/R19-final.png) | Haydn, Op. 20 no. 6/i, m. 145 | A: V | A: V43 | seventh added | practice | Over the dominant the first violin falls by semitones from E through D-sharp and D to C-sharp. The engine takes the D as the chord's seventh. |
| [R20](../../runs/chord-survey/R20-final.png) | Bach, chorale 123, m. 12 | a: iv6 | a: iv | inversion | **wrong** | The bass moves F, E, D, F under iv6, a passing six-four, viio43 and iv6. The engine reads one iv for the two beats and names it root position from the D in the middle. The listener held iv6 and the final reading replaced it. |
| [R21](../../runs/chord-survey/R21-final.png) | Bach, chorale 360, m. 9 | f#: V6/III | f#: VII | inversion | practice | The bass strikes G-sharp and then E within one beat of an E major chord. The expert labels each eighth note; the engine names the lower. |
| [R22](../../runs/chord-survey/R22-final.png) | Monteverdi, Book 3 no. 11, m. 46 | F: iii6 | F: V | root third | defensible | Parallel sixth chords rise by step: I6, ii6, iii6, IV6. The third is a complete A minor triad over C, and the engine reads it as V with the A as a dissonance. The listener held iii6 and the final reading replaced it. |
| [R23](../../runs/chord-survey/R23-final.png) | Bach, WTC I no. 13, m. 11 | d#: iiø65 | d#: iv | root third | defensible | Two voices: G-sharp in the bass, D-sharp held above, E-sharp passing. The expert reads iiø65, the engine iv. |
| [R24](../../runs/chord-survey/R24-final.png) | Bach, Chaconne BWV 1004, m. 151 | D: v43 | D: V7 | quality other | expert questionable | A, C-sharp, E and G over the bar, with passing notes. The expert's `v43` names a minor dominant where C-sharp sounds. |

**The 16 chosen places**

| | piece, bar | expert | engine | kind | verdict | what decides it |
|---|---|---|---|---|---|---|
| [C01](../../runs/chord-survey/C01-final.png) | Beethoven, Op. 106/i, m. 59 | G: I64 | G: I | inversion | **wrong** | A G major chord with D at the bottom, three bars of figuration, then V7 and I: a cadential six-four. Ten beats in, the left hand's figure touches the G below the D, and the engine reads the whole span as I in root position. The listener held I64 and the final reading replaced it. |
| [C02](../../runs/chord-survey/C02-final.png) | Holmès, L’Heure d’Azur, m. 69 | B: I | B: I64 | inversion | **wrong** | The last tonic chord. Its bass, B in two octaves, is written as grace notes before a rolled chord whose lowest note is F-sharp. The engine does not read grace notes and writes I64. |
| [C03](../../runs/chord-survey/C03-final.png) | Beethoven, Op. 130/ii, m. 58 | Bb: bVI | Bb: iv6 | root third | defensible | All four instruments hold G-flat alone for six beats, then E-flat alone. The expert reads bVI, the engine iv6. |
| [C04](../../runs/chord-survey/C04-final.png) | Bach, chorale 7, m. 26 | D: viiø7 | D: V65 | root third | defensible | C-sharp in the bass under B, G and E; the tenor then passes from B through A to G. Both experts read viiø7, the engine V65 with the B as a dissonance. |
| [C05](../../runs/chord-survey/C05-final.png) | Mozart, K. 281/iii, m. 118 | Bb: V | Bb: I64 | root fifth | **wrong** | After V6 and viio6/V the music arrives on F alone, runs up and down a fifth and repeats the F for a bar and a half: a half cadence. Six beats later D and F sound, and the engine reads the whole stretch as I64. The listener held V until then. |
| [C06](../../runs/chord-survey/C06-final.png) | Monteverdi, Book 4 no. 1, m. 1 | a: i | a: V | root fifth | defensible | The piece opens on a single E for three bars. The expert reads it as the fifth of the tonic, the engine as the root of the dominant. |
| [C07](../../runs/chord-survey/C07-final.png) | Haydn, Op. 20 no. 3/i, m. 257 | g: viio7/V | g: V | root step | defensible | A line alone: C-sharp, D, E-flat, D, C-sharp, D. The expert reads viio7/V, the engine a D with neighbours, which is the plainer reading. |
| [C08](../../runs/chord-survey/C08-final.png) | Brahms, Op. 48 no. 3, m. 22 | B: viio7 | B: I7 | root step | **wrong** | A-sharp repeated in the bass under E and G, D-sharp and F-sharp, C-sharp and E, resolving to the tonic: viio7. The engine reads a major seventh chord on B, whose root does not sound, and counts E, G and C-sharp as dissonances. |
| [C09](../../runs/chord-survey/C09-final.png) | Bach, chorale 16, m. 3 | b: V | b: V7 | seventh added | practice | Three beats of V, then V65 with the seventh. The engine reads four beats of V7 in root position. The listener held V for the first three. |
| [C10](../../runs/chord-survey/C10-final.png) | Beethoven, WoO 73, m. 368 | Bb: I | Bb: I2 | seventh added | **wrong** | A low B-flat with a sixteenth-note neighbour A, and above it chords of A, E-flat and F: the dominant seventh over a tonic pedal. The engine reads fifteen beats of a major seventh chord on B-flat in third inversion, with the neighbour A as its bass. |
| [C11](../../runs/chord-survey/C11-final.png) | Bach, WTC I no. 10, m. 2 | e: iiø2 | e: iio6 | seventh missing | **wrong** | E in the bass on each strong beat under A, C and F-sharp, with the left hand running above the E. The expert reads iiø2. The engine sets the E aside and reads iio6 with A as the bass. The listener held iiø2 and the final reading replaced it. |
| [C12](../../runs/chord-survey/C12-final.png) | Beethoven, Op. 131/iv, m. 191 | A: viio65/V | A: viio6/V | seventh missing | practice | F-sharp, A and D-sharp for nine beats. The expert adds a seventh, C, which does not sound here. |
| [C13](../../runs/chord-survey/C13-final.png) | Beethoven, Op. 13/i, m. 279 | c: V65/V | c: iiø65 | quality other | expert questionable | F is held in the bass under C and D. The expert's V65/V needs F-sharp. |
| [C14](../../runs/chord-survey/C14-final.png) | Monteverdi, Book 5 no. 4, m. 67 | d: I | d: i | quality other | expert questionable | The score has F natural from m. 67 on, and the expert keeps the major tonic of m. 66. In m. 66, where F-sharp sounds, the engine's minor tonic is wrong: it joins the bar to the three that follow. |
| [C15](../../runs/chord-survey/C15-final.png) | Burleigh, The Jungle Flower, m. 31 | Ab: viio65/vi | Ab: V7 | root other | defensible | E natural, G, B-flat and D-flat over E-flat in two octaves in the bass. The expert reads viio65/vi; the engine reads V7 and counts the E natural, the dominant's minor ninth, as a dissonance. |
| [C16](../../runs/chord-survey/C16-final.png) | Bach, WTC I no. 4, m. 11 | g#: vii | g#: viio | root other | expert questionable | A-sharp, F-double-sharp and A-sharp. The expert's `vii` is a minor triad on F-sharp, which the notes do not spell. |

**The 3 places from the probe**

| | piece, bar | expert | engine | kind | verdict | what decides it |
|---|---|---|---|---|---|---|
| [D01](../../runs/chord-survey/D01-final.png) | Bach, chorale 2, m. 10 | A: vi | A: I | root third | **wrong** | V65, then a complete F-sharp minor triad over F-sharp: the deceptive progression. The engine reads I and counts the bass as a dissonance. `function.dominant_resolution` gives it 0.75, more than the 0.61 the two chord rules take. |
| [D02](../../runs/chord-survey/D02-final.png) | Bach, chorale 11, m. 21 | d: VI | d: i | root third | **wrong** | V7, then a complete B-flat major triad over B-flat: a deceptive cadence. The engine reads i, marks the span as settled, does not offer VI, and reports a perfect authentic cadence. |
| [D03](../../runs/chord-survey/D03-final.png) | Beethoven, Op. 18 no. 4/i, m. 83 | g: VI | g: i | root third | **wrong** | V7, then a complete E-flat major triad over E-flat. The engine reads i and counts the bass as a dissonance; VI is offered third. |

| | wrong | defensible | practice | expert questionable |
|---|---:|---:|---:|---:|
| 24 random places | 6 | 8 | 8 | 2 |
| 16 chosen places | 6 | 5 | 2 | 3 |

## The music at stake, by what sounds under it

`tools/chord_survey/patterns.py` sorts every frame at stake by how the notes fit the two chords. "Under the label" means the stretch that the expert's label and the engine's span share.

| what sounds under the expert's label | frames | share of `tune` |
|---|---:|---:|
| Root: neither chord holds every note, and the engine's span is as short as the expert's label or shorter | 36,535 | 2.72% |
| Root: neither chord holds every note, and the engine's span is longer | 19,864 | 1.48% |
| Inversion: the lowest note is the engine's bass | 17,714 | 1.32% |
| Root: every note fits the engine's chord and not the expert's | 15,255 | 1.14% |
| Root: every note fits the expert's chord and not the engine's | 11,138 | 0.83% |
| Root: V against vii of the same degree | 10,365 | 0.77% |
| Inversion: the lowest note is the expert's bass | 7,889 | 0.59% |
| Root: every note fits both chords | 6,845 | 0.51% |
| One pitch class sounds | 6,224 | 0.46% |
| Seventh added: it sounds under the label | 5,798 | 0.43% |
| Seventh added: it does not sound under the label | 5,371 | 0.40% |
| Seventh missing: it sounds under the label | 4,924 | 0.37% |
| An augmented sixth, or a chord outside the templates | 4,771 | 0.36% |
| Seventh missing: it does not sound under the label | 4,545 | 0.34% |
| Inversion: the lowest note is neither bass | 3,476 | 0.26% |

Two rows deserve a note before the patterns.

- **The largest row is the engine cutting as fine as the expert or finer,** over music that neither label fits note for note. Together with the row where every note fits the engine's chord, this is 3.9% of `tune`. The four sampled places of this kind (R04, R05, R18, C07) are defensible or practice: the expert reads one chord through figuration and the engine follows the figuration.
- **In 0.83% of `tune` the expert's chord holds every note and the engine's does not.** This row is where the engine contradicts the notes, and the first two patterns come from it.

## What recurs

### A tone from elsewhere in the span decides the whole label

**Seven places, five of them wrong** (R08, R10, R20, C01, C05 wrong; R07, C09 practice), and the first bar of C14.

A span of the reading has one chord, one bass and one figure from its first frame to its last. A tone that sounds anywhere in it counts for all of it:

- **A bass.** A lower chord tone that arrives later, in a scale (R08), in a figure ten beats on (C01) or as the bass of a passing chord (R20), renames the beats before it. In C01 this turns a cadential six-four into a root-position tonic. This is the fault of T01 and R12 in [inspection.md](inspection.md).
- **A seventh.** A seventh that enters on the second beat (R07) or the fourth (C09) labels the first.
- **A root.** Two notes six beats after a half cadence turn its dominant into I64 (C05). The tones of two chords a beat apart make one major seventh chord (R10).

`patterns.py` counts the frames where **no tone that separates the engine's chord from the expert's sounds under the expert's label**: 30,828 frames, 2.30% of `tune` and 19% of the music at stake.

| where the engine's own tones sound | root or quality | seventh |
|---|---:|---:|
| Earlier in the engine's span | 7,707 | 2,016 |
| Only later in the engine's span | 6,036 | 3,347 |
| Nowhere in the engine's span | 11,714 | 8 |

For the bass, `tools/chord_survey/bass.py` gives the matching count: in 6,513 uncredited frames (0.49%) and 18,008 more that full eq credits, the expert's bass is the lowest note under the label and a lower chord tone sounds elsewhere in the engine's span.

**In five of these places the listener held the expert's chord at the moment** and the final reading replaced it (R07, R08, R20, C01, C09), and in C05 it held the dominant until the two late notes. This is the spoiling that round 27 is studying, seen from the chord's side: the final reading does not choose a worse chord so much as extend a span until its later notes rename its beginning.

### A dominant resolves to the tonic the engine expects, whatever sounds

**Three places, two wrong** (R02, C08 wrong; R22 defensible), and D01 to D03, which a probe found.

The 11,714 frames in the last row of the table above are chords named by tones that never sound in their span, while other notes sound that the chord does not hold. Their most frequent pairs are a submediant read as the tonic (`vi` as `I`, `VI` as `i`) and a mediant read as the dominant. The places show one cause plainly:

- **In D01, D02 and D03 a dominant seventh moves to a complete submediant triad over its own root,** the deceptive progression of every textbook. The engine reads the tonic and counts the bass as a dissonance. `function.dominant_resolution` pays 0.75 for a dominant followed by its tonic, and the two chord rules charge 0.61 for the notes that do not fit (D01). In D02 the span is marked settled, VI is not among the readings offered, and the cadence detector reports a perfect authentic cadence on a deceptive one.
- **In R02 the same happens with an applied chord.** C, E-flat and B-flat are completed to viiø7/IV, whose G-flat never sounds, and the IV that follows earns `function.applied_resolution`, which offsets most of the charge for an applied chord. Over `tune` the engine reads `viio/IV` in 328 frames where the expert has `I` and no chromatic tone of the chord sounds.
- **C08 and R22 have the same shape:** a complete chord sounds (a diminished seventh, a mediant sixth chord) and the engine names a commoner one (I7, V) with the sounding tones as dissonances. Which rule decides them was not traced.

`tools/chord_survey/resolution.py` counts the tonics the engine reads after their dominant, by what sounds at the arrival. It leaves out arrivals where the bass is held over, which are pedals and suspensions.

| at the arrival | expert has another root | expert has the same root |
|---|---:|---:|
| The bass struck is outside the engine's chord, and the notes spell another complete chord | 2,325 | 908 |
| The bass struck is outside the engine's chord, and the notes spell no other chord | 1,180 | 1,602 |
| The bass struck is in the engine's chord | 15,871 | 208,551 |

**Where the bass struck at the arrival is outside the chord and the notes spell another complete chord, the expert has another root in 72% of the frames,** against 7% where the bass is in the chord. Counted as arrivals and not as frames, the first row is 300 against 60. With the second row there are 433 arrivals where the expert has another root, 146 of them in the Bach chorales and 140 in the Beethoven quartets.

### A pedal under changing chords

**Six places, three wrong** (R11, C10, C11 wrong; R18, C15 defensible; R01 practice).

A bass note that stays while the chords above it change is in the chord at first, then outside it, then in it again. The engine has no such note. It must either count the pedal as a dissonance, or fit a chord around it:

- **The pedal is fitted into the chord.** A dominant seventh over a tonic pedal becomes a major seventh chord on the tonic (C10). A diminished seventh over the tonic becomes IV64 (R11).
- **The pedal is set aside and the bass is taken from above it.** In C11 the bass E, struck on every strong beat, belongs to the chord as its seventh, and the engine names a triad with the tenor's A as bass.
- **The seventh of one chord stays in the label of the next** (R01).

`tools/chord_survey/context.py` finds the labels whose lowest note is also the lowest note of a neighbouring label with another root, over two quarter notes or more, where the note is outside one of the two chords. **They hold 6.6% of `tune`, and 18.9% of their frames are at stake, against 12.0% of all frames:** 16,682 frames, of which about 6,100 are the excess over the usual rate.

### A chromatic leading tone left out of the chord

**One place wrong** (R03), and the same beside R16 (m. 48, second beat) and R19 (m. 146).

A tone outside the key enters and rises a semitone to the root of the next chord: E natural to F before ii (R03), F-sharp to G before V (R16). The expert reads an applied chord. The engine keeps the diatonic chord it had and counts the chromatic tone as a dissonance.

`context.py` counts the frames where the expert reads an applied chord, the engine a diatonic chord on another root, and a tone of the applied chord outside the key's scale sounds under the label: **5,677 frames, 0.42% of `tune`.** The most frequent are `viio/V` read as `i` (811), as `vi` (468) and as `I` (268), `viio/vi` read as `V` (348), and `V/V` read as `V` (312). The reverse, an applied chord of the engine's with its chromatic tone sounding where the expert is diatonic, holds 3,989 frames, so a change here must tell the two apart.

### Two or three notes that fit more than one chord

**Four places, all defensible** (R12, R15, R16, R23), and 0.51% of `tune` where every note fits both chords.

A third alone is a root and third, or a third and fifth (R12: III or i6). A bass on the fourth degree with a fifth and a sixth above it is IV or ii65 (R16, R23). The experts decide by the progression: a passing dominant between I and I6 (R15), the tonic prolonged under a walking bass (R12). The engine takes the lower note as the root, which is what a textbook says of an incomplete triad (Kostka, Payne and Almén 2023, pp. 82 and 94: the fifth is the tone left out). Neither side is wrong.

### V against vii, single lines, and the bass of an arpeggio

These were known before and the places add nothing against the earlier conclusions.

- **V against vii of the same degree** (R13, R17, C04, C15): 10,365 frames, 0.77%. [dominant-vii.md](dominant-vii.md) found that no evidence in the notes predicts the analysts' side. In C15 the engine's V7 with a minor ninth is the better reading.
- **One line or one note alone** (R06, C03, C06, C07, and C05 above): 6,224 frames, 0.46%. All but C05 are defensible or practice, as [single-lines.md](single-lines.md) found.
- **The bass of an arpeggio or a figure** (R21, and the largest row of `bass.py`): in 14,781 uncredited frames (1.10%) the engine names the lowest note and the expert a note that sounds above it. This is the practice that [bass.md](bass.md) could not move.

### Smaller findings

- **The lowest note of a whole span is sometimes not named as its bass.** `bass.py` counts 1,540 uncredited frames (0.11%) where the expert's bass is the lowest note of the engine's whole span and the engine names a higher one; `I64` read as `I` is 464 of them, `V43` as `V7` 276 and `i64` as `i` 214. In each of these pairs the note passed over is the chord's fifth, which `chord.bass_note` sets aside when it lies under an accented root. No sampled place shows it, so the cause is an inference from the pairs.
- **A bass written as a grace note is not read** (C02). The last chord of the song has its bass, B in two octaves, as grace notes. `bass.py` finds 244 frames in 6 pieces where the expert's bass is a grace note below every other note. The count is small because few scores write the bass this way; where they do, it is often the final tonic.
- **The engine reads a major seventh chord 1.26 times as often as the experts,** and 2,762 frames at stake are a major seventh chord of the engine's where the expert has another chord (R03, R10, C08, C10). In each place it is made of the tones of two chords, or of a pedal and the chord above it.
- **Five of the 40 places are the expert's** (R09, R24, C13, C14, C16): a label a bar early, two that name a quality the notes do not have, a mode that the score's accidentals contradict, and a figure that needs a note the bass does not play.

## What would address them

Ordered by how clean the target is and how much it could gain. The frames given are the music where the pattern holds, which is an upper bound on a gain.

### 1. Let the notes of the arrival earn a dominant's resolution

**The problem.** A reading is paid for following a dominant with its tonic even when the bass struck at the arrival is not in that tonic and the notes spell another chord. The payment is larger than what the chord rules charge for the misfit, so the expected chord wins against a complete triad.

**The direction.** `function.dominant_resolution` and `function.applied_resolution` should pay only where the arrival sounds like the chord of resolution. The plainest test, fixed before measuring: the bass struck where the span begins belongs to the chord. A narrower one: no payment where the notes of the arrival spell another complete chord. Both use only the arrival itself, so no hindsight is involved. The deceptive resolution should also be among the readings offered, which it is not in D02.

**At stake.** 3,505 frames (0.26%) where the bass is outside the chord and the expert has another root, against 2,510 where the expert agrees with the engine; in the narrower form 2,325 against 908. The second figure in each pair is the risk. The cadence layer gains as well, since each of these arrivals can be reported as an authentic cadence.

**Sources.** Kostka, Payne and Almén 2023, p. 88 (V–vi is the deceptive progression, with the leading tone rising and the bass moving by step) and p. 147 (a deceptive cadence is heard when the ear expects V–I and hears V–? instead); Burstein and Straus 2016, ch. 19 (VI after V, the deceptive cadence); Caplin 2024, sec. 4.1 (the deceptive cadence).

**How this differs.** Round 14 tested expectations of chord succession and found that they reward having a change and not the right one. This removes a reward where the notes contradict it and adds no new expectation. Round 14's heavier charge for a struck bass outside the chord works on the chord layer and is outweighed here by the function layer (0.61 against 0.75 in D01). Round 21's `function.applied_resolution` widened what counts as resolved; this narrows it.

**Done in round 28.** The narrow form, applied to both rules, was kept: full +0.02, chord +0.04, and D01 to D03 now read as the experts read them. [earned-resolution.md](earned-resolution.md) records it and the forms rejected.

### 2. A chromatic tone that rises a semitone belongs to the chord

**The problem.** A tone outside the key that moves up a semitone to a member of the next chord is a leading tone, and the experts read the chord that holds it. The engine may count it as an ornament of the chord before.

**The direction.** Because chord rules do not see the key, this is a rule of the function layer: a reading that leaves a tone foreign to its key out of the chord pays when that tone rises a semitone, within two quarter notes, to the root or third of the chord that follows. Test cheaply first: over `tune`, count the chromatic tones that rise a semitone by whether the expert's chord contains them, split by length and beat. Chromatic lower neighbours that return (C07) are the case that must not be caught.

**At stake.** 5,677 frames (0.42%), with 3,989 frames of the reverse error as the risk.

**Sources.** Kostka, Payne and Almén 2023, p. 256 (most of the accidentals of secondary dominants create a leading tone to the root of the chord being tonicized) and pp. 273–276 (secondary leading-tone chords).

**How this differs.** Round 21 repaid `key.raised_fourth` across a span boundary (no gain) and rounds 21 and 23 let a diminished seventh stand without its root (rejected twice: it read more diminished sevenths, not better ones). Both changed how a chord already read is scored. This uses evidence that neither used: a sounding chromatic tone and where it goes next.

**Counted in round 28, not built.** The rule would charge three right readings for every one it could fix. See [The chromatic leading tone counted](#the-chromatic-leading-tone-counted).

### 3. A pedal is a pedal

**The problem.** Under a held or repeated bass the engine has two bad choices: fit the pedal into every chord above it, or set it aside and take the bass from the upper parts.

**The direction.** Let a chord hypothesis mark its lowest note as a pedal once a chord above it has changed while the note stayed. From then on the pedal does not count for or against the chords it is outside of, and the label keeps the pedal as the bass only where it belongs to the chord. The listener can know this at the first change of chord over the held note, so it is causal. Test cheaply first: on the labels `context.py` finds, score the chords with the pedal note removed and see how often the expert's chord then leads.

**At stake.** 16,682 frames at stake lie over pedals (1.24%), about 6,100 more than the usual rate would give.

**Sources.** Kostka, Payne and Almén 2023, p. 210 (a pedal point begins as a chord tone, becomes a non-chord tone as the harmonies change, and ends as a chord tone); Burstein and Straus 2016, ch. 20 (pedal point); Temperley 2001, p. 163 (pedal tones are a stated limit of the preference-rule model the chord rules follow).

**How this differs.** Round 22's held dominant is a rule of the key layer for a dominant held at length. Round 24's `chord.bass_restruck` asked which of two chord tones is the bass. Round 20's retained tones kept released notes as evidence and broke more than it fixed. None gave the chord layer a note that is in the texture and outside the chord for a stretch.

**Tried in round 28 and rejected.** Five forms, none passing the accuracy check; see [pedal.md](pedal.md).

### 4. A seventh or a bass that enters inside a span changes the figure from there

**The problem.** A span has one figure, so a seventh or a lower chord tone that enters late renames the music before it, and one that has gone stays in the label.

**The direction.** Keep the root of a span as it is, and let its figure change inside it: `V` then `V7`, `I` then `I6`, written as two labels with one harmony and no charge for a change of chord. The seventh counts from where it sounds, and the bass is the lowest chord tone heard so far in the span, not in all of it.

**At stake.** Sevenths: 5,371 frames (0.40%). Bass: 6,513 uncredited frames (0.49%), and 18,008 that full eq already credits and `full` would gain.

**Sources.** Kostka, Payne and Almén 2023, p. 115 (bass arpeggiation: one harmony, with a primary bass and the inversions it passes through) and p. 131.

**How this differs.** Round 17's "bass as heard so far" renamed the bass inside one label and lost on TAVERN; round 24's rules for a restruck bass and a lone line were narrow and rejected; round 26's held chord taking a line's seventh moved toward holding more. Those kept one label for the span. Here the span keeps its harmony and the label is allowed to change inside it, which is what the experts write (C09: `V`, then `V65`). **Round 27 is working on what the final reading spoils, and five of these places are spoiled readings, so this should wait for its findings.** `patterns.py` and `bass.py` give it two more measures of the same thing.

### 5. Three small corrections

- **Look at the six-fours and four-threes whose bass is passed over:** at most 1,540 frames. Read a few of the places `bass.py` counts before deciding whether the fifth that `chord.bass_note` sets aside should be kept when it is struck on a strong beat where the span begins.
- **Read a grace note below a chord as its bass** (C02): 244 frames in 6 pieces, and often the last chord of the piece.
- **Check five labels** (R09, R24, C13, C14, C16) in the corpus, as round 18 did for slips of inversion.

### What not to pursue

- **Cutting coarser where the expert reads through figuration:** the largest group by frames, and the engine's reading is defensible in every sampled place. [missed-chords.md](missed-chords.md) reached the same conclusion from the other side.
- **The root of two or three notes that fit both chords:** the experts decide by progression, and a rule that did so would be the succession expectation that round 14 found wanting.
- **V against vii, single lines, and which note of an arpeggiated bass is named:** as before.

## The chromatic leading tone counted

Round 28 counted idea 2 before building it, on round 28's head (commit 597b839), with `tools/chord_survey/leading_tones.py`. It found that the rule would put at risk about three times as many right chords as it could correct, in every group large enough to matter, so **the rule was not built**.

**What was counted.** A chromatic tone here is a note outside the scale of the main analyst's key (a minor key's scale has both forms of its sixth and seventh), at a time when harmo's final reading is in the same key. It rises when a note a semitone higher starts within two quarter notes after it ends, and that note is the root or third of the expert's chord then. Two quarter notes is the lag a rule may wait for, so a rule could hear the rise in time. Each frame under such a tone falls in one of these rows:

| row | frames | share of `tune` |
|---|---:|---:|
| harmo's chord holds the tone | 23,765 | 1.77% |
| **could fix:** the expert's chord holds it, harmo's leaves it out, full eq gives no credit | 3,393 | 0.25% |
| the same, but full eq already credits harmo's chord or the analysts disagree | 3,162 | 0.24% |
| **at risk:** both chords leave it out and harmo's is the expert's | 9,623 | 0.72% |
| both leave it out and harmo's chord is wrong anyway | 6,305 | 0.47% |

A rule that charges readings that leave the tone out acts only in the last four rows. It could correct at most the 3,393 frames that count under full eq, and 3,162 more under full alone, against 9,623 frames whose right chord it would charge. The count is an upper bound on both sides: a charge turns a frame only where a reading that holds the tone is close behind.

**No group tips the balance.** Split by the tone's length, its beat, how it was approached (from a semitone above, the lower neighbour of C07; from a semitone below, passing; or otherwise, free) and whether it reaches the root or the third:

| group | could fix | at risk |
|---|---:|---:|
| lower neighbours | 700 | 4,487 |
| passing and free tones of an eighth or longer | 2,285 | 3,330 |
| passing and free tones of a quarter or longer | 1,194 | 1,444 |
| passing tones of a quarter or longer on a beat | 428 | 308 |
| rising to the root of harmo's next chord | 1,780 | 5,458 |
| rising to the third of harmo's next chord | 1,001 | 3,845 |

Leaving out lower neighbours, as the survey asked, removes most of the risk but leaves more at risk than to fix. The only group that leans the other way, long passing tones on a beat, holds 428 frames (0.03% of `tune`), too few to move full by a measurable amount.

**Why the balance is so uneven.** Most chromatic tones that rise a semitone are ornaments that the experts leave out of the chord too. The frames at risk are led by I, V, V7 and IV read alike by both: chromatic passing tones and chromatic lower neighbours, each of which Kostka, Payne and Almén describe as an embellishment of a single chord (2023, p. 187 for chromatic passing tones; p. 195, where a chromatic lower neighbour "acts as a leading tone to the tone it ornaments"). The leading tone of an applied chord (p. 256) and of a secondary leading-tone chord (pp. 273–276) rises in the same way, so the rise alone does not tell the two apart. The places the survey found, R03 among them, are in the "could fix" row, which confirms that the count finds them; they are simply outnumbered.

**What would be needed.** A signal that separates an applied chord's leading tone from a chromatic ornament before the rise: for instance, whether the other tones sounding with it complete an applied chord, or whether the chord it reaches lasts and is stressed. Those are properties of the chord proposed, not of the function layer, and the chord layer already proposes applied chords from the notes. This record leaves idea 2 closed unless such a signal is found.

## Reproducing this

The tools are in `tools/chord_survey/`. They read the harmo binary from `HARMO` and the corpus from `HARMO_DATA`.

```sh
export HARMO=target/release/harmo HARMO_DATA=data
uv run tools/chord_survey/population.py WORK            # one file per piece of tune, under a minute
uv run tools/chord_survey/patterns.py WORK              # the music at stake by kind, collection and what sounds
uv run tools/chord_survey/bass.py WORK                  # inversions by where each bass sounds; grace-note basses
uv run tools/chord_survey/resolution.py WORK            # tonics read after their dominant, by the arrival
uv run tools/chord_survey/context.py WORK               # applied chords, pedals, how often each chord is read
uv run tools/chord_survey/pedal.py WORK                 # round 28: the cheap test of setting a held bass aside
uv run tools/chord_survey/leading_tones.py WORK         # chromatic tones that rise a semitone, by which chord holds them
uv run tools/chord_survey/sample.py WORK > places.json  # the 40 places
uv run tools/chord_survey/pages.py tools/chord_survey/places.json runs/chord-survey/pages
cd viewer && HARMO_BROWSER=/path/to/chromium node e2e/placeShots.mjs ../tools/chord_survey/places.json ../runs/chord-survey/pages ../runs/chord-survey
uv run tools/inspection/place.py WORK PIECE_ID TIME     # one place as text: labels, notes, offers, rules
```

The tools count frames as the viewer page marks them, which is the bench's own comparison, so the 160,714 frames at stake are frames that `bench` counts wrong on `tune`. They are fewer than the sum of the chord kinds of `harmo diagnose` because frames where two analysts disagree and frames with the same chord under another function are left out.
