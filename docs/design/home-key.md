# The key a piece opens and ends in (round 25)

This record follows idea 4 of [inspection.md](inspection.md#4-the-key-a-piece-opens-in-and-ends-in): a key chosen from the first notes of thin music can last a whole piece, as in Coleridge-Taylor's Op. 57 no. 3, which the engine reads in A-flat major from beginning to end although it is in F minor; and some pieces end on a chord that the top reading does not call a tonic. It measures how much music has the key wrong at the two ends of a piece, reads examples in the score, and tests the two changes the inspection proposed. **Both were rejected**, and no rule was changed.

The engine is that of `main` at 22e2c72. The figures of the first part come from `tools/inspection/key_ends.py` (see [Reproducing this](#reproducing-this)), which weighs music by its length in quarter notes between changes of label, as the other inspection tools do; a quarter note is about 8 frames of the bench.

## What is at stake

**Very little music, as the inspection expected.** On `tune`:

| | pieces | share of the music |
|---|---:|---:|
| the first label in another key | 88 of 974 | |
| key wrong from the start of the piece until the top reading first has the expert's key | | 0.29% (about 3,900 frames) |
| the last label in another key | 57 | |
| key wrong from the last place the top reading has the expert's key to the end | | 0.54% |
| the same, without the endings where the two keys share a tonic | | 0.16% (about 2,100 frames) |
| the whole piece in another key (over half the piece, both ends wrong) | 3 | 0.17% |

- **The opening errors are of many kinds.** Of the 88 openings, 47 are in a key with no simple relation to the expert's, 22 a fifth away, 11 relative and 8 parallel. The longest stretches are a slow introduction built on diminished sevenths (Beethoven, Op. 59 no. 3/i, 84 quarter notes, read in B-flat minor where the expert has C), Coleridge-Taylor's song (40), five madrigals of Monteverdi whose first chord the expert reads as a dominant and the engine as a tonic, a song that opens on its dominant (Chausson, Op. 2 no. 7), chorale pickups whose chord the engine reads differently, and short modulating exercises that the engine reads in their second key throughout.
- **Most closing errors are a matter of mode.** Of the 57 endings, 33 name the same tonic in the other mode, nearly all a major tonic that the expert writes in the minor key (a Picardy third) and the engine in the major key; the key split counts these as practice. Of the other 24, the largest group ends on a major tonic that the engine reads as the dominant of the subdominant key: Beethoven's Op. 111/i, Chopin's Op. 10 no. 12, Monteverdi's Book 4 no. 19, and the Bach chorales 160, 197 and 358.
- **The expert's key is usually offered.** On the first span of the 88 pieces the expert's key is among the keys offered by layer in 64, and on the last span of the 57 in 40. In 42 and 21 of these its shortfall is under 1.

## The places

- **Coleridge-Taylor, Op. 57 no. 3, mm. 1–4.** The piano opens with thirds alone, A-flat–C, then G–B-flat, F–A-flat, G–B-flat, twice; the F minor chord over F enters in m. 3. Each return of the thirds to A-flat–C is heard as viio–I in A-flat and earns `function.dominant_resolution`, while reading A-flat–C as the tonic of F minor costs `chord.compatibility`, since F does not sound. When the F minor chord arrives, it is vi in A-flat at no cost. The F minor reading is offered on the first span, 1.0 behind. At the end of the song the best hypothesis in F minor parted from A-flat only in m. 59, so no hypothesis that read the whole song in F minor survived to the final ranking.
- **Bach, chorale 115, m. 0.** The pickup is a B minor chord, B–D–F#, with a passing G in the soprano at its end. The engine takes the G into the chord and reads G: I6, then opens in G until the music settles in D in m. 2; the expert reads b: i and D. This is a chord read differently, not a key chosen too early.
- **Bach, chorale 358, mm. 19–22.** The last phrase tonicizes C minor over a G in the bass and ends on a G major chord: g: V2/iv, iv6, iv, iv64, I for the expert, a plagal close with a Picardy third, and c: V2, i6, i, i64, V for the engine, a half cadence in C minor. The chorale opens in G minor in both readings. Caplin hears the plagal progression as a prolongation of the tonic after the cadence and not as a cadence that confirms a key (*Cadence*, p. 24), which is the expert's hearing here.
- **Chopin, Op. 10 no. 12, and Beethoven, Op. 111/i, the last bars.** Both end over a long C major chord after F minor harmony; the expert reads c: I, the engine f: V.

## What the sources say

- **A piece begins and ends in one key.** "Almost all compositions from the tonal era begin and end in the same key"; the mode may change, but "a piece that begins in c minor and ends in C major is still in C" (Kostka, Payne and Almén 2023, p. 298; also Burstein and Straus 2016, p. 368, which `key.opening_tonic` cites). In the classical forms the final section "always closes with a PAC in the home key" (Caplin, *Cadence*, p. 118).
- **The first chord is usually the tonic or the dominant** (Kostka, Payne and Almén 2023, p. 180). The engine already prefers keys in which the first chord is the tonic (`key.opening_tonic`).
- **Key-finding from the first notes is unreliable.** Temperley reviews tests of a key-finding algorithm on the first four notes of preludes, which found the key of 92% of Bach's but under half of Chopin's, and allows that "judging the key after four notes is unrealistic" in music of a more complex tonal language (2001, pp. 175–176). He also argues that a listener holds several hearings of an ambiguous opening at once and lets the continuation choose among them, rather than building a new hearing afterwards (pp. 207–208), which is how the engine's search revises a reading.

## Waiting for the first full chord

**The change.** `key.opening_tonic` credited a key whose tonic is the first chord, whatever sounds first. The test credited instead the first chord that sounds full, its root, third, and fifth or seventh, and no chord before it: on the slice that opens its segment if the chord is full there, or when its segment ends if it fills out within it.

**Targeted before benching:** the music with the key wrong from the start, 0.29% of `tune`, about 3,900 frames, chiefly openings of one or two voices (Coleridge-Taylor, the madrigals). The kind is the key with another key at the opening; the closing stretches serve as a guard.

**Rejected.** Against the same engine on `tune`:
- **Accuracy:** full −0.02 [−0.04, +0.00], key −0.01 [−0.03, +0.00], full eq −0.02 [−0.04, +0.00], key eq −0.01 [−0.03, +0.01], full now −0.03 [−0.06, +0.00]. No gain.
- **The targeted kind grows.** The key is wrong from the start on 0.33% of the music, against 0.29%, and the error part of the key split grows by 128 frames. 96 pieces change, most by a few frames: where a piece opens with a single note or a broken chord, the credit now comes a chord later or when the first segment ends, and the readings kept in the beam at the start change.
- **Coleridge-Taylor is not fixed.** The A-flat reading loses the credit for its thirds and the F minor reading gains it at m. 3, which brings the two within 0.3 of each other, but the returns of the thirds to A-flat–C keep A-flat ahead.
- **No corpus harmed** passes (the textbooks fall most, full −0.68 [−1.31, −0.16]).

**The weight of the present rule is at its best.** With `key.opening_tonic` at 0.75, 2 or 3 instead of 1.25, full on `tune` changes by −0.02 [−0.05, +0.01], −0.01 [−0.03, +0.01] and −0.03 [−0.05, −0.00], and key now falls at 0.75 (−0.03 [−0.06, −0.01]).

## Preferring a reading that ends on its home tonic

**The change.** A rule of the final ranking: at the end of the piece, a reading whose last chord is the tonic of its home key scores more, in either mode, following Kostka, Payne and Almén's "still in C". It scores only the complete hypotheses that reach the end, each with its own past, as the closing rules already do when the final hypotheses are ranked. It changes nothing in the beam, so the reading held at the moment is unchanged (full now changed by 0.00 in every variant). The home key was taken in two ways: the key of the reading's first chord, and the tonic the reading holds longest. A third variant also credited ending on the home key's dominant, at half the tonic's credit, as `key.phrase_close` does for a half cadence.

**Targeted before benching:** the music with the key wrong to the end, apart from a change of mode, 0.16% of `tune`, about 2,100 frames; chiefly the endings read as the dominant of the subdominant key in pieces that the reading opens in the right key (Monteverdi Book 4 no. 19, chorales 160, 197 and 358, Chopin Op. 10 no. 12), about 900 frames. The kind is the key a fifth below at the end.

**Rejected.** Against the same engine on `tune`:

| home key | weight | full | key | full eq | pieces changed |
|---|---:|---|---|---|---:|
| first chord's key | 0.5 | +0.01 [−0.00, +0.03] | +0.01 [−0.00, +0.04] | +0.01 [−0.01, +0.02] | 4 |
| first chord's key | 1 | +0.00 [−0.01, +0.03] | +0.01 [−0.01, +0.03] | −0.00 [−0.01, +0.02] | 10 |
| first chord's key | 2 | −0.00 [−0.02, +0.02] | +0.00 [−0.01, +0.03] | −0.01 [−0.02, +0.01] | 14 |
| tonic held longest | 1 | −0.00 [−0.01, +0.01] | +0.00 [−0.01, +0.01] | +0.00 [−0.01, +0.01] | 7 |
| first chord's key, dominant at 0.5 | 1 | −0.00 [−0.02, +0.02] | +0.00 [−0.02, +0.03] | −0.01 [−0.02, +0.01] | 15 |
| tonic held longest, dominant at 0.5 | 1 | −0.02 [−0.03, −0.00] | −0.01 [−0.03, +0.00] | −0.01 [−0.03, −0.00] | 12 |

- **Accuracy fails in every variant:** no interval excludes zero on the side of a gain.
- **The pieces it fixes are few, and it breaks as many.** With the first chord's key at weight 1, Monteverdi Book 4 no. 19 gains 128 frames of key and chorales 197 and 160 gain 44 and 16; chorales 214, 132 and 187, which end on a Phrygian half cadence that the expert writes as a: V, lose 68, because a reading that opened in E now prefers to end on E: I.
- **Where it changes the last chord, it mostly changes the mode.** Op. 10 no. 12 and Op. 111/i move from f: V to C: I, against the expert's c: I: the right tonic, but in the parallel key, which the key measures do not credit. The error part of the key split falls by 4 frames.
- **The home key is uncertain where it is needed.** The first chord's key is wrong in 88 pieces, which is the other half of the same problem, and the tonic held longest is not the expert's in chorales that modulate often (chorale 358 holds C minor longer than G minor in its top reading).

## What this leaves

The music at stake is about 0.3% at the start and 0.2% at the end, and neither rule moved it. Where a whole piece is in the wrong key, as in Coleridge-Taylor's song, the cause lies in the evidence of the music itself, a figure of thirds that the rules hear as viio–I in A-flat all through the song, and the right reading does not survive to the end, so neither a rule at the opening nor a preference at the end can reach it. The modal chorales and madrigals show, as the inspection expected, that ending on the opening key can only be a preference. Of the closing errors, more than half are a Picardy third written in the major key, which the key split already counts as practice.

## Reproducing this

```sh
export HARMO=target/release/harmo HARMO_DATA=data
uv run tools/inspection/key_ends.py WORK                # the figures of "What is at stake"
uv run tools/inspection/place.py WORK PIECE_ID TIME     # one place as text
```

The rules tested were written as rules of weight 0 and benched with `--weights` and `--params`; they are not kept in the code.
