# Results

harmo reads a score from beginning to end, the way a listener hears it, and labels the harmony: the key at each point, and each chord as a Roman numeral in that key. Where more than one reading fits, it offers a few alternatives beside its main answer.

We check its labels against analyses written by music experts. Every figure below is a share of the music's length.

## How often it is right

We sort the engine's labels into four groups:

- **Right:** the same label an expert wrote.
- **Same reading, written differently:** for example V7 where the expert wrote V for a chord whose seventh sounds only briefly.
- **A defensible alternative:** a different reading that the textbooks accept, such as placing a key change a chord earlier.
- **Unexplained:** a difference that none of our rules accounts for. Not all of these are mistakes; many are readings a musician would also accept.

| | Right | Written differently | Defensible | Unexplained |
|---|---:|---:|---:|---:|
| Its main answer, after hearing the whole piece | 61% | 14% | 15% | 10% |
| Its answer at the time, before hearing what follows | 57% | 15% | 14% | 14% |
| The best of the readings it still offers two bars later | 67% | 13% | 13% | 8% |

The last row takes, at each moment, the best of the readings the engine still offers for that moment two bars later, its main answer among them.

These are the 975 pieces we develop on. On 60 pieces held back for testing, the main answer is 58% right and 12% unexplained.

To estimate how much is actually wrong, we had a random sample of 96 places judged against the score. About 3% of the music was judged wrong, or about 6% by a stricter standard we used earlier. This is an estimate from a small sample, judged by AI models rather than people.

## Where it is weak

- **Keys** cause the most differences from the experts, mostly by choosing a closely related key, such as the dominant or the relative minor.
- **Its alternatives are often poor.** Of the extra readings it still offers two bars later, 39% are unexplained, which matters if a student is shown them as plausible.
- **It drops most of its alternatives within two bars.** Two quarter notes after a moment, it offers about three readings of it; two bars later, 1.4 on average, counting its main answer.
- **It is less accurate while listening than after the piece ends** (57% right against 61%). Some of this is expected: the experts wrote their analyses with the whole score in front of them.
- **Two experts agree with each other more than the engine agrees with either.** On the 150 pieces with two analyses, the experts give the same label for 82% of the music, and the engine matches one of them for 68%.
- **Cadences are harder than chords.** Its cadences match the experts' about 64% of the time in Mozart's sonatas and 53% in Beethoven's, counting both missed cadences and false ones.

## Compared with other systems

AugmentedNet, a neural network trained for the same task, reports exact matches with one expert on the 60 test pieces. On that stricter measure the engine is right for 57% of the music, and higher than AugmentedNet on 5 of the 6 collections it reports.

| Collection | harmo | AugmentedNet |
|---|---:|---:|
| Songs, chorales and madrigals | 61% | 56% |
| Beethoven string quartets | 51% | 44% |
| Mozart piano sonatas | 65% | – |
| Bach, The Well-Tempered Clavier | 51% | 46% |
| Haydn string quartets, Op. 20 | 49% | 49% |
| Mozart and Beethoven variations | 62% | 43% |
| Beethoven piano sonatas, first movements | 59% | 45% |

A dash means AugmentedNet reports no figure for that collection.

## How these figures are made

The expert analyses come from published collections: Bach's chorales, the piano sonatas of Mozart and Beethoven, string quartets, songs, and others. We compare the engine's label with the expert's at every thirty-second note, so a chord that lasts longer counts for more. The rules that decide what counts as written differently or defensible, and the sources behind each, are in [How we measure](docs/measures.md).

All figures on this page are produced by `harmo results`; the numbers change each time it runs, and the text is not edited by hand.
