# Results

harmo reads a score from beginning to end, the way a listener hears it, and labels the harmony: the key at each point, and each chord as a Roman numeral in that key. Where more than one reading fits the music, it offers each of them, up to four at a time.

We check the readings against analyses written by music experts. Most figures below are shares of the music's length.

## How good the readings are

We sort each reading into four groups:

- **Right:** the label an expert wrote.
- **Same reading, written differently:** for example V7 where the expert wrote V for a chord whose seventh sounds only briefly.
- **A defensible alternative:** a different reading that the textbooks accept, such as placing a key change a chord earlier.
- **Unexplained:** a difference that none of our rules accounts for. Not all of these are mistakes; many are readings a musician would also accept.

| | Right | Written differently | Defensible | Unexplained |
|---|---:|---:|---:|---:|
| The best of the readings it offers as it hears each moment, about three | 76% | 10% | 9% | 6% |
| The best of the readings it still offers two bars later, 1.4 on average | 67% | 12% | 11% | 10% |
| Every reading it still offers two bars later | 47% | 14% | 16% | 22% |

The first two rows take, at each moment, the best of the readings offered for it. The last row counts every reading offered, each on its own, so its shares are of all the readings offered rather than of the music.

These are the 975 pieces we develop on. On 60 pieces held back for testing, the best of the readings still offered two bars later is 64% right and 12% unexplained.

## Where it is weak

- **Where nothing it offers is acceptable, the chord is usually the problem, not the key.** Two bars after a moment, none of its readings has an acceptable chord for 7.8% of the music, and none has an acceptable key for 1.0%.
- **Some of the readings it offers are poor.** Of every reading it still offers two bars later, 22% are unexplained, which matters if a student is shown them as plausible.
- **It drops most of its readings within two bars.** Two quarter notes after a moment, it offers about three readings of it; two bars later, 1.4 on average.
- **Where two experts disagree, it often offers only one of their readings.** On the 150 pieces with two analyses, where the experts differ, it offers both their keys for 73% of the music, both their chords for 38%, and both whole labels for 29%.

## Compared with other systems

AugmentedNet, a neural network trained for the same task, gives one label for each moment and reports how often it is exactly the expert's, on the 60 test pieces. To compare, we take one of our engine's readings at each moment: the one its rules score highest once the whole piece is heard. The scores only put the readings it offers in order, so this comparison leaves out the others. On this measure the engine is right for 57% of the music, and higher than AugmentedNet on 5 of the 6 collections it reports.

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

The expert analyses come from published collections: Bach's chorales, the piano sonatas of Mozart and Beethoven, string quartets, songs, and others. We compare each reading with the expert's label at every thirty-second note, so a chord that lasts longer counts for more. Every reading is put in its group by the same rules, whatever its place in the list. [How we measure](docs/measures.md) says what each group means; the rules that decide what counts as written differently or defensible, with the sources behind each, are in [Practical measures](docs/design/practical-measures.md).

All figures on this page are produced by `harmo results`; the numbers change each time it runs, and the text is not edited by hand.
