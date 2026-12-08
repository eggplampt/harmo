# /// script
# requires-python = ">=3.12"
# dependencies = ["music21==10.5.2"]
# ///
"""Downloads the benchmark corpora and converts their RomanText analyses to JSON ground truth.

This script is the only part of the project that uses Python. It runs once, offline, and writes:
- data/sources/: pinned clones of When in Rome, the Chorale Corpus and AugmentedNet (for its splits),
  plus the AugmentedNet submodules that hold the HaydnSun, TAVERN and BPS scores.
- data/scores/: scores converted to MusicXML.
- data/groundtruth/<piece>/<analyst>.json: one harmony list per analysis file.
- data/manifest.json: every piece with its score, its analyses and the benchmark sets it belongs to,
  and the analysis files that carry cadence labels or phrase endings (see prepare_corpus_cadences.py).

Usage: uv run tools/prepare_corpus.py [--jobs N] [--data DIR] [--manifest PATH] [--no-corrections]

--data writes into another data directory, such as a copy of data/ whose sources are already downloaded.
--no-corrections writes the analyses as published, without KEY_CORRECTIONS, MEASURE_SHIFTS or EXCLUDED_SPANS,
for comparison with figures scored on the published labels. Use it only with --data.
"""

import argparse
import json
import multiprocessing
import os
import re
import subprocess
import unicodedata
from pathlib import Path

import prepare_corpus_anet
import prepare_corpus_cadences
from prepare_corpus_anet import discover_anet_pieces, load_anet_module
from prepare_corpus_cadences import (
    attach_dcml_cadences,
    dcml_table,
    fetch_dcml_sources,
    has_labels,
    mark_phrase_ends,
    phrase_end_rule,
    phrase_marks,
)
from prepare_corpus_scores import corrected_score

SOURCES = {
    "When-in-Rome": (
        "https://github.com/MarkGotham/When-in-Rome.git",
        "1c61fe41b8c2910296d7d2bcbf6476c7c1f2fe35",
    ),
    "AugmentedNet": (
        "https://github.com/napulen/AugmentedNet.git",
        "46d3475651346fd9053db29bc2bfb7943a869b74",
    ),
    "Chorale-Corpus": ("https://github.com/MarkGotham/Chorale-Corpus.git", None),
}
# Machine-generated analyses are not ground truth.
EXCLUDED_ANALYSES = {"analysis_automatic.rntxt"}
# Spans of ground truth that are known to be wrong, by piece and analyst: the first and last excluded
# measures (None for the end of the piece) and why. The bench skips their frames.
EXCLUDED_SPANS = {
    ("quartets-beethoven-ludwig-van-op059-no3-1", "main"): (
        175,
        None,
        "The DCML source keeps the local key in C minor through the C-major recapitulation and coda.",
    ),
    ("quartets-beethoven-ludwig-van-op059-no3-4", "main"): (
        326,
        None,
        "The local key stays C minor over the closing C-major cadences (I, ii, IV in the score).",
    ),
    ("quartets-beethoven-ludwig-van-op132-1", "main"): (
        231,
        None,
        "The local key stays A major for the A-minor close, so VI is read as F# major over F major.",
    ),
    ("quartets-beethoven-ludwig-van-op135-4", "main"): (
        13,
        44,
        "The local key stays F minor through the F-major Allegro.",
    ),
}
# Analyses whose measure numbers disagree with their score from some measure on, by piece and analyst:
# the first measure to move and how many bars to add, applied in order.
MEASURE_SHIFTS = {
    # The analysis folds the repeat that the score writes out.
    ("early-choral-bach-johann-sebastian-chorales-253", "main"): [(6, 2)],
    ("early-choral-bach-johann-sebastian-chorales-272", "main"): [(7, 2)],
    ("early-choral-bach-johann-sebastian-chorales-333", "main"): [(7, 1)],
    # The analysis marks m208a-m209a but no second ending, and its numbering skips the score's
    # four-bar first ending (mm. 211-214).
    ("quartets-beethoven-ludwig-van-op059-no2-1", "main"): [(210, 4)],
    # The main analysis has m174a and m174b; this one writes the repeat as "m175-194 = m1-20" without them.
    ("piano-sonatas-mozart-wolfgang-amadeus-k310-3", "DT"): [(175, 1)],
    # The score numbers its first full bar 0; the analysis calls it m1.
    ("openscore-liedercorpus-schumann-robert-dichterliebe-op-48-10-hor-ich-das-liedchen-klingen", "main"): [
        (1, -1)
    ],
    # The analysis leaves out the first ending (score mm. 52-55) and a bar that its DCML source omits, so from
    # m50 on its labels sit five bars early: the E-major Maggiore is labeled from score m54, but starts after m58.
    # Chord-tone fit over mm. 50-133: 0.46 as placed, 0.83 five bars later.
    ("quartets-beethoven-ludwig-van-op059-no2-3", "main"): [(50, 5)],
}
# Corrections to the RomanText of analyses, by piece and analyst: each replaces text that occurs once.
KEY_CORRECTIONS = {
    # The Humdrum source moves to G, but the figures and the music stay in C (m137 is E-G-B, "iii").
    ("quartets-haydn-franz-joseph-op20-no2-4", "main"): [("m137 G: iii", "m137 C: iii")],
    # Titled "C Major to A- minor"; the chords are those of A-flat minor a fifth above the labels.
    ("textbooks-reger-max-modulation-38", "main"): [("db: IV6", "ab: IV6")],
    # Titled "C# Major to G- minor"; the target key is written as G-flat major yet ends on i.
    ("textbooks-reger-max-modulation-45b", "main"): [("Gb: V7", "gb: V7")],
    # The figures are those of G minor (V43/V is A-C#-E-G over E), and the repeat at m283 is labeled "g: i".
    ("quartets-beethoven-ludwig-van-op074-3", "main"): [("m114 c: i", "m114 g: i")],
    # "m32-34 = m16-18" copies E-major labels; the score repeats mm. 16-18 a major third higher, in G-sharp.
    ("openscore-liedercorpus-schumann-robert-dichterliebe-op-48-16-die-alten-bosen-lieder", "main"): [
        ("m32-34 = m16-18", "m32 G#: I\nm34 V")
    ],
    # The conversion folds the second ending (score m67) into "m66a I I", so later labels sit a bar early.
    ("quartets-beethoven-ludwig-van-op135-2", "main"): [("m66a I I b2 V2/IV", "m66a I b2 V2/IV\nm66b I")],
    # In the analyses below, the figures fit another key than the one named. In parentheses: the chord-tone fit
    # of the measures concerned as labeled and as corrected, from `harmo labelfit`.
    # mm. 126-129 sound F#-A#-C#-E then D-F#-B: V43 and i6 of B minor, not of B-flat (0.00 -> 1.00).
    ("piano-sonatas-beethoven-ludwig-van-op053-1", "main"): [("m126 Bb: V43", "m126 b: V43")],
    # mm. 116-121 alternate B-D#-F#-A and E-G-B, V7 and i64 of E minor; read in A they would be E7 and A minor
    # (0.46 -> 0.99). m121's viio/V/ii (B#-D#-F#) leads to the F-sharp minor of m122.
    ("quartets-haydn-franz-joseph-op20-no4-1", "main"): [("m116 V7", "m116 e: V7")],
    # viio, viiø2 and V7 over the closing C pedal are F#-A-C, E-F#-A-C and D-F#-A-C: G major, not D (0.20 -> 0.93).
    ("quartets-beethoven-ludwig-van-op018-no2-3", "main"): [("m84 D: viio", "m84 G: viio")],
    # Ger6, Cad64, V7 and I in mm. 350-354 are B-flat-D-F-G#, A-D-F#, A-C#-E-G and D-F#-A, so they lead to D
    # (0.27 -> 0.95); G returns at m355, whose viio7/vi is D#-F#-A-C.
    # mm. 299-321 bring back G major (I is G-B-D, IV C-E-G, vi7 E-G-B-D) after the G-minor passage, but the
    # labels stay in G minor; m332's Cad64 is D-G-B too. See the mode check of `harmo labelfit`.
    ("quartets-beethoven-ludwig-van-op018-no2-4", "main"): [
        ("m299 I6", "m299 G: I6"),
        ("m350 G: Ger6", "m350 D: Ger6"),
        ("m355 #viio7/vi", "m355 G: #viio7/vi"),
    ],
    # The Allegretto quasi Allegro at m45 is in B-flat major (I is B-flat-D-F, IV E-flat-G-B-flat), while the
    # labels keep the B-flat minor of La Malinconia until F major at m62.
    ("quartets-beethoven-ludwig-van-op018-no6-4", "main"): [("m45 I b1.33 I64", "m45 Bb: I b1.33 I64")],
    # The pivot at m10 writes "d:" for D major: the chorale is in D, and mm. 11-16 use I, IV and vi of D
    # (D-F#-A, G-B-D, B-D-F#).
    ("early-choral-bach-johann-sebastian-chorales-135", "main"): [("b4 IV6 d: V6", "b4 IV6 D: V6")],
    # The A-major episode over the A pedal, mm. 143-154 (I is A-C#-E, IV D-F#-A), stays labeled in A minor;
    # the main analysis moves to A major there.
    ("piano-sonatas-mozart-wolfgang-amadeus-k310-3", "DT"): [("m143 I", "m143 A: I")],
    # "m41-60 = m1-20" repeats the opening without its key, which the pickup m0 states, so the F-major repeat
    # (I is F-A-C) is read in the F minor of m35-40; the main analysis moves to F major at m40.
    ("piano-sonatas-mozart-wolfgang-amadeus-k330-2", "DT"): [
        ("m41-60 = m1-20", "m41 F: I b3 V7\nm42-60 = m2-20")
    ],
    # The passages that follow V2/iii are in G-sharp minor (i64 is D#-G#-B, V is D#-F##-A#), not E minor
    # (mm. 34-35 0.32 -> 0.89, mm. 41-43 0.44 -> 0.90).
    ("quartets-beethoven-ludwig-van-op131-1", "main"): [
        ("m34 e: i64", "m34 g#: i64"),
        ("m41 e: V", "m41 g#: V"),
    ],
    # The analysis counts four dotted-quarter beats to the bar, in 12/8 and then 9/8, while the score writes
    # the chorale in 4/4 and 3/4 with the same bars, so 15 of its 43 labels fell past the end of their bar.
    # Reading its beats as quarter notes raises the chord-tone fit from 0.53 to 0.90.
    ("early-choral-bach-johann-sebastian-chorales-344", "main"): [
        ("Time Signature: 12/8", "Time Signature: 4/4"),
        ("Time Signature: 9/8", "Time Signature: 3/4"),
    ],
    # The BCMH analyses below leave out a change of key, or name the wrong one, where the main analysis and the
    # notes agree on the key that the figures are written in.
    # m4 moves to C minor, as in the main analysis: VI is A-flat-C-E-flat (0.34 -> 0.97).
    ("early-choral-bach-johann-sebastian-chorales-087", "BCMH"): [("m4 b2 VI b4 i6", "m4 b2 c: VI b4 i6")],
    # mm. 7-10 are in A minor (VI is F-A-C, V is E-G#-B), as in the main analysis (0.24 -> 0.90).
    ("early-choral-bach-johann-sebastian-chorales-003", "BCMH"): [
        ("m7 VI b2 i6 b3 V b4 i", "m7 a: VI b2 i6 b3 V b4 i")
    ],
    # m1 b3 to m3 b1 is in C major (I is C-E-G), as in the main analysis, before "a: iv" (0.48 -> 0.88).
    ("early-choral-bach-johann-sebastian-chorales-041", "BCMH"): [
        ("m1 v b2 VI b3 I b4 I6", "m1 v b2 VI b3 C: I b4 I6")
    ],
    # m7 b2.5 moves to D, not E (ii6 is G-B-E, V2 G-A-C#-E), as in the main analysis (0.29 -> 0.95).
    ("early-choral-bach-johann-sebastian-chorales-046", "BCMH"): [("b2.5 E: ii6", "b2.5 D: ii6")],
    # m11 b2 moves to D minor, not A minor (V65 is C#-E-G-A), as in the main analysis (0.41 -> 0.92).
    ("early-choral-bach-johann-sebastian-chorales-047", "BCMH"): [("m11 i b2 a: V65", "m11 i b2 d: V65")],
    # m3 b3 moves to A minor (IV65 is F#-A-C-D, viio G#-B-D), as in the main analysis (0.47 -> 0.91).
    ("early-choral-bach-johann-sebastian-chorales-048", "BCMH"): [
        ("b3 IV65 b3.5 viio b4 i", "b3 a: IV65 b3.5 viio b4 i")
    ],
    # m8 b4 moves to G, not D again (V2 is C-D-F#-A), as in the main analysis (0.48 -> 0.92).
    ("early-choral-bach-johann-sebastian-chorales-069", "BCMH"): [("m8 I b4 D: V2", "m8 I b4 G: V2")],
    # m9 b3 to m10 b2 is in A major (V65 is G#-B-D-E, IV D-F#-A), as in the main analysis (0.50 -> 0.84).
    ("early-choral-bach-johann-sebastian-chorales-045", "BCMH"): [
        ("m9 V b2 i b3 V65 b4 I b4.5 V2/IV", "m9 V b2 i b3 A: V65 b4 I b4.5 V2/IV")
    ],
    # m2 is in F major (IV is B-flat-D-F), as in the main analysis (0.44 -> 0.94).
    ("early-choral-bach-johann-sebastian-chorales-011", "BCMH"): [
        ("m2 I6 b2 I b3 IV b4 C: V6/V", "m2 F: I6 b2 I b3 IV b4 C: V6/V")
    ],
    # The chorale opens in F-sharp minor (i is F#-A-C#), as in the main analysis, not A (0.50 -> 0.94).
    ("early-choral-bach-johann-sebastian-chorales-083", "BCMH"): [
        ("m1 A: i b2 V6 b3 i b4 A: V6", "m1 f#: i b2 V6 b3 i b4 A: V6")
    ],
    # The analyses below name the wrong chord rather than the wrong key.
    # mm. 79-80 and 259-260 sound F#-A-C-E-flat and B-D-F-A-flat, the vii°7/V of C and of F that lead to the
    # cadential I64 after them; vii°7/vi would be G#-B-D-F and C#-E-G-B-flat (0.05 -> 1.00).
    ("piano-sonatas-beethoven-ludwig-van-op007-1", "main"): [
        ("m79 C: viio7/vi", "m79 C: viio7/V"),
        ("m259 F: viio7/vi", "m259 F: viio7/V"),
    ],
    # In minor, music21 reads "ii" and "ii7" with the raised sixth degree (D-F-A-C in C minor), but these
    # supertonics sound the lowered one (A-flat in C minor, D-flat in F minor): ii°, iiø65 and iiø7.
    ("openscore-liedercorpus-schumann-robert-frauenliebe-und-leben-op-42-3-ich-kanns-nicht-fassen", "main"): [
        ("m13 ii65", "m13 iiø65"),
        ("m71 ii7", "m71 iiø7"),
        ("m75 ii7", "m75 iiø7"),
        ("m79 ii7", "m79 iiø7"),
    ],
    # The same holds for the vi of m132 (D-flat-F-A-flat, VI) and for the iii after it, whose C-E-flat sounds
    # with A-flat (III). mm. 145-146 sound E-G#-B-D and E-A-C#, the V7/bIII and bIII of G-flat (F-flat major
    # is the lowered third degree); "III" would be B-flat major (0.00 -> 1.00).
    ("quartets-haydn-franz-joseph-op20-no5-1", "main"): [
        ("m89 ii6", "m89 iio6"),
        ("m107 i b3 ii7", "m107 i b3 iiø7"),
        ("m110 ii b2 V7 b3 i", "m110 iio b2 V7 b3 i"),
        ("m111 ii7", "m111 iiø7"),
        ("m130 ii", "m130 iio"),
        ("m132 vi b3 iii", "m132 VI b3 III"),
        ("m133 ii b3 i6", "m133 iio b3 i6"),
        ("m134 V43 b2 i b3 ii", "m134 V43 b2 i b3 iio"),
        ("m145 V7/III b3 III", "m145 V7/bIII b3 bIII"),
        ("m156 V7 b2 i b3 ii", "m156 V7 b2 i b3 iio"),
        ("m159 V7 b2 i b3 ii", "m159 V7 b2 i b3 iio"),
    ],
    ("quartets-beethoven-ludwig-van-op095-4", "main"): [("m92 ii65", "m92 iiø65")],
    ("quartets-beethoven-ludwig-van-op130-2", "main"): [
        ("m100 VI b2 ii6", "m100 VI b2 iio6"),
        ("m102 VI b2 ii6", "m102 VI b2 iio6"),
        ("m104 VI b2 ii6", "m104 VI b2 iio6"),
        ("m106 VI b2 ii6", "m106 VI b2 iio6"),
    ],
    ("quartets-beethoven-ludwig-van-op132-5", "main"): [("m230 b3 ii7", "m230 b3 iiø7")],
    ("quartets-beethoven-ludwig-van-op018-no3-1", "main"): [("m44 iv b1.5 ii65", "m44 iv b1.5 iiø65")],
    ("quartets-beethoven-ludwig-van-op018-no4-1", "main"): [
        ("m7 ii6[no1][add2] b1.5 ii6", "m7 iio6[no1][add2] b1.5 iio6"),
        ("m142 ii6[no1][add2] b1.5 ii6", "m142 iio6[no1][add2] b1.5 iio6"),
    ],
    ("quartets-haydn-franz-joseph-op20-no2-1", "main"): [("b4.5 ii6", "b4.5 iio6")],
    ("quartets-haydn-franz-joseph-op20-no3-1", "main"): [("m6 ii65", "m6 iiø65")],
    ("quartets-haydn-franz-joseph-op20-no6-1", "main"): [("m88 ii", "m88 iio")],
    ("openscore-liedercorpus-schumann-clara-6-lieder-op-13-6-die-stille-lotosblume", "main"): [
        ("m41 f: ii7", "m41 f: iiø7")
    ],
    ("openscore-liedercorpus-schumann-robert-dichterliebe-op-48-06-im-rhein-im-heiligen-strome", "main"): [
        ("m37 VI6 b2 ii", "m37 VI6 b2 iio"),
        ("m38 b2.75 ii7", "m38 b2.75 iiø7"),
    ],
    ("openscore-liedercorpus-schubert-franz-winterreise-d-911-21-das-wirthshaus", "main"): [
        ("m25 c: i b2 VI b2.5 ii6", "m25 c: i b2 VI b2.5 iio6"),
        ("m27 i b2 VI b2.5 ii6", "m27 i b2 VI b2.5 iio6"),
    ],
    ("textbooks-reger-max-modulation-35", "main"): [("b3 ii6 b4 V", "b3 iio6 b4 V")],
    ("variations-and-grounds-mozart-wolfgang-amadeus-k613", "B"): [("m321 ii6", "m321 iio6")],
    # The same reading of "vi" in minor gives B-D-F# in D minor, where the passage sounds B-flat-D (VI).
    ("textbooks-kostka-stefan-tonal-harmony-ex18-6", "main"): [("m5 vi b3", "m5 VI b3")],
    # Lowercase numerals that contradict the notes: the opening tonic of this B-flat-major example is
    # B-flat-D-F (I, not i); in A-flat major the supertonic sounds B-flat-D-flat-F (ii6, not ii°6 with F-flat).
    ("textbooks-kostka-stefan-tonal-harmony-ex18-2", "main"): [("m1 Bb: i b3", "m1 Bb: I b3")],
    ("textbooks-aldwell-edward-harmony-and-voice-leading-4a", "main"): [("Ab: iio6", "Ab: ii6")],
    # "vii" without a diminished sign is read as a minor triad on the natural seventh degree, but the Chaconne
    # sounds C#-E-G-B-flat over B-flat (m18) and E (m115): vii°2 and vii°65 of D minor.
    ("variations-and-grounds-bach-johann-sebastian-partita-no2-bwv1004-5-chaconne", "main"): [
        ("m18 IV65 b2 vii2", "m18 IV65 b2 viio2"),
        ("m115 vii65", "m115 viio65"),
    ],
    # In WoO 73, mm. 215-218 arpeggiate D-F#-A over F# in the bass, the dominant of the G minor (vi) that frames
    # them, as in m212; the figures V6/V (C-E-G) and V65/V/vi (A-C#-E-G) contradict the notes (0.05 and
    # 0.32 -> 0.95). In the B analysis, "vii43" reads as A-C-E-G over E, but m139 sounds E-flat-G-A over
    # E-flat, the viiø43.
    ("variations-and-grounds-beethoven-ludwig-van-woo-73", "B"): [
        ("m139 vii43", "m139 viiø43"),
        ("m215 V6/V", "m215 V6/vi"),
        ("m216 V6/V", "m216 V6/vi"),
        ("m217 V6/V", "m217 V6/vi"),
        ("m218 V65/V", "m218 V65/vi"),
    ],
    ("variations-and-grounds-beethoven-ludwig-van-woo-73", "main"): [
        ("m215 V65/V/vi", "m215 V65/vi"),
        ("m216 V65/V/vi", "m216 V65/vi"),
        ("m217 V65/V/vi", "m217 V65/vi"),
        ("m218 V65/V/vi", "m218 V65/vi"),
    ],
    # mm. 48-49 tonicize C, as in the main analysis (vi/V, ii6/V, V7/V); written in F, the figures sound
    # D-F-A, B-flat-D-G and C-E-G-B-flat over C-E-G, A-C-F and D-G-B-F (0.34 -> 0.90).
    ("variations-and-grounds-beethoven-ludwig-van-woo-64", "B"): [
        ("m48 vi\nm49 ii6 b3 V7 ||", "m48 vi/V\nm49 ii6/V b3 V7/V ||")
    ],
    # The analysis leaves out score mm. 81-92, which repeat mm. 69-80 note for note, so from m81 on its labels sit
    # twelve bars early: its m89 "I" with the note "final six measures ... echo the preceding music a fifth lower"
    # is the A-major chord of score m101 (chord-tone fit of mm. 81-108 0.39 as placed, 0.95 with the repeat).
    ("early-choral-monteverdi-claudio-madrigals-book-4-01", "main"): [
        (
            "m81 V b3 VI\nm82 V6/iv b3 iv\nm82var1 I6 b3 iv",
            "m81-92 = m69-80\nm93 V b3 VI\nm94 V6/iv b3 iv\nm94var1 I6 b3 iv",
        ),
        (
            "m83 v \nm84 i64 b3 V\nm85 = m84\nm86 = m84\nm87 b3 i64\nm88 V",
            "m95 v \nm96 i64 b3 V\nm97 = m96\nm98 = m96\nm99 b3 i64\nm100 V",
        ),
        ("m89 I\nm90 b3 iv64\nm91 I b3 iv64\nm92 = m91", "m101 I\nm102 b3 iv64\nm103 I b3 iv64\nm104 = m103"),
        ("m93 = m91\nm94 I\nm95 iv\nm96 I", "m105 = m103\nm106 I\nm107 iv\nm108 I"),
    ],
    # TAVERN analyses converted to RomanText lose some labels, leaving a blank line or no line for the measure,
    # so the previous chord runs on over a chord that contradicts it; the lost labels are often cadential
    # six-fours, augmented sixths and Neapolitans. Those added here are read from the notes. In WoO 68, m260
    # sounds G-C-E over G, the I64 that the other analysis writes. In K. 455, mm. 298-299 sound A-flat-C-E-flat
    # over C and then A-flat, the Neapolitan of G, and mm. 315 (both) and 270 (B, as in the main analysis) sound
    # D-G-B over D, the I64 before V7.
    ("variations-and-grounds-beethoven-ludwig-van-woo-68", "main"): [
        ("m258 ii65\n", "m258 ii65\nm260 I64\n")
    ],
    ("variations-and-grounds-mozart-wolfgang-amadeus-k455", "main"): [
        ("m297 iv6\n", "m297 iv6\nm298 bII6\nm299 bII\n"),
        ("m314 IV b1.67 V65/V\n", "m314 IV b1.67 V65/V\nm315 I64\n"),
    ],
    ("variations-and-grounds-mozart-wolfgang-amadeus-k455", "B"): [
        ("m269 V7\n", "m269 V7\nm270 I64\n"),
        ("m297 iv6\n", "m297 iv6\nm298 bII6\nm299 bII\n"),
        ("m314 IV b1.67 V65/V\n", "m314 IV b1.67 V65/V\nm315 I64\n"),
    ],
    # Bach chorales, Monteverdi madrigals and lieder: chords that the notes contradict, found while checking
    # the inversion list of `harmo labelfit`.
    # m8 b4 sounds B-D#-F#: the major tonic I6 that the main analysis writes.
    ("early-choral-bach-johann-sebastian-chorales-043", "BCMH"): [
        ("m8 b2 i6 b3 B: V2 b4 i6", "m8 b2 i6 b3 B: V2 b4 I6")
    ],
    # m1 b3 sounds A2 (bass), C4, E-flat4 and F4: the IV65 of the main analysis. No F# sounds.
    ("early-choral-bach-johann-sebastian-chorales-100", "BCMH"): [
        ("m1 i b2 i6 b3 V65/V b4 V6", "m1 i b2 i6 b3 IV65 b4 V6")
    ],
    # m61 b2: the basso enters on F3 under A3 and C4. b4 sounds E3 (basso), G3 and C4: V6 of F, not I6.
    ("early-choral-monteverdi-claudio-madrigals-book-3-12", "main"): [
        ("m61 iii b2 I6 b4 I6", "m61 iii b2 I b4 V6")
    ],
    # "m32-33 = m30-31" copies m31, whose b3 has B3 in the basso; m33 has the basso on E3, C3 and G3 under C-E-G.
    ("early-choral-monteverdi-claudio-madrigals-book-4-11", "main"): [
        ("m32-33 = m30-31", "m32 = m30\nm33 I b3 V")
    ],
    # m15 b3 sounds E3 in the left hand under C4 and G4 with C natural: the Neapolitan sixth before I64, not
    # iio64. "m91-102 = m5-16" carries the correction to m101.
    ("openscore-liedercorpus-wolf-hugo-eichendorff-lieder-20-waldmadchen", "main"): [
        ("m15 I b3 iio64", "m15 I b3 bII6")
    ],
}
# Labels lost in the conversion of both TAVERN analyses of a piece (see above), read from the notes:
# - six-fours over the dominant (I64) after vii°7/V, V7 and V65/V, and a tonic D-F#-A (WoO 65 m374);
# - augmented sixths: A-flat-C-E-flat-F# over A-flat (Ger65) and A-flat-C-F# (It6) in the bar before each
#   variation's six-four of C minor (WoO 80), G-flat-B-flat-D-flat-E (Ger65) before I64 of B-flat (WoO 73 m326);
# - Neapolitans: E-flat-G-B-flat over G in D minor (bII6, K. 573), A-flat-C-E-flat in G (K. 455 mm. 298-299);
# - vii°7/iii in C (D#-F#-A-C over D#, WoO 80 m101).
TAVERN_LOST_LABELS = {
    "variations-and-grounds-beethoven-ludwig-van-woo-65": [
        ("\nm13 V7\n", "\nm13 V7\nm14 I64\n"),
        ("\nm29 V7\n", "\nm29 V7\nm30 I64\n"),
        ("\nm197 V7\n", "\nm197 V7\nm198 I64\n"),
        ("\nm373 V7\n", "\nm373 V7\nm374 I\n"),
    ],
    "variations-and-grounds-beethoven-ludwig-van-woo-71": [
        ("m304 Ab: viio7/V\n", "m304 Ab: viio7/V\nm305 I64\n"),
        ("m320 viio65/V\n", "m320 viio65/V\nm321 I64\n"),
    ],
    "variations-and-grounds-beethoven-ludwig-van-woo-72": [
        ("Form: Variation 5 d\n", "Form: Variation 5 d\nm183 I64\n"),
    ],
    "variations-and-grounds-beethoven-ludwig-van-woo-73": [
        ("\nm325 i\n", "\nm325 i\nm326 Ger65\nm327 I64\n"),
        ("m365 V65/V\n", "m365 V65/V\nm366 I64\n"),
    ],
    "variations-and-grounds-beethoven-ludwig-van-woo-76": [("m312 ii6\n", "m312 ii6\nm313 I64\n")],
    "variations-and-grounds-beethoven-ludwig-van-woo-80": [
        ("m4 IV6\nm6 iv", "m4 IV6\nm5 Ger65\nm6 iv"),
        ("m12 IV6\nm14 iv", "m12 IV6\nm13 Ger65\nm14 iv"),
        ("m20 IV6\nm22 V", "m20 IV6\nm21 Ger65\nm22 V"),
        ("m36 IV6\nm38 iiø65", "m36 IV6\nm37 Ger65\nm38 iiø65"),
        ("m52 IV6\nm54 V", "m52 IV6\nm53 Ger65\nm54 V"),
        ("m102 I6 b2 ii65", "m101 viio7/iii\nm102 I6 b2 ii65"),
        ("m190 V b2 V42", "m189 It6\nm190 V b2 V42"),
        ("m238 iiø65", "m237 Ger65\nm238 iiø65"),
        ("m246 V b2 viio43", "m245 Ger65\nm246 V b2 viio43"),
        ("m280 iiø65", "m279 Ger65\nm280 iiø65"),
    ],
    "variations-and-grounds-mozart-wolfgang-amadeus-k354": [("m306 viio7/V\n", "m306 viio7/V\nm307 I64\n")],
    "variations-and-grounds-mozart-wolfgang-amadeus-k573": [("\nm165 i\n", "\nm165 i\nm166 bII6\n")],
}
for _piece, _corrections in TAVERN_LOST_LABELS.items():
    for _analyst in ("main", "B"):
        KEY_CORRECTIONS.setdefault((_piece, _analyst), []).extend(_corrections)
# WoO 71 writes ii6 in A minor (B-D-F# by music21's reading) where the notes sound B-D-F: m69 in the main
# analysis and m146 in both.
KEY_CORRECTIONS[("variations-and-grounds-beethoven-ludwig-van-woo-71", "main")].append(
    ("m69 ii6", "m69 iio6")
)
for _analyst in ("main", "B"):
    KEY_CORRECTIONS[("variations-and-grounds-beethoven-ludwig-van-woo-71", _analyst)].append(
        ("m146 V65 b1.5 i b2 ii6", "m146 V65 b1.5 i b2 iio6")
    )
# Inversions that every part contradicts, found with the inversion check of `harmo labelfit`.
INVERSION_CORRECTIONS = {
    # The cello holds G2 under E-G-B-flat-D-flat (B-flat is in the second violin): viio65, not viio43.
    ("quartets-beethoven-ludwig-van-op135-4", "main"): [("m6 #viio43", "m6 #viio65")],
    # The cello holds F#2 under D#-F#-A-C (D# is in the second violin): viio65/V, not root position.
    ("quartets-beethoven-ludwig-van-op131-4", "main"): [("m191 viio7/V", "m191 viio65/V")],
    # The cello descends F-E-flat-D-flat-C under parallel sixth chords, then plays B-flat under E-flat-G-B-flat,
    # D-flat under B-flat-D-flat-F and D under B-flat-D-F-A-flat.
    ("quartets-haydn-franz-joseph-op20-no5-1", "main"): [
        ("m22 IV b3 iii", "m22 IV6 b3 iii6"),
        ("m23 ii b3 I", "m23 ii6 b3 I6"),
        ("m24 V b2 I b3 ii b4 V7/V", "m24 V64 b2 I b3 ii6 b4 V65/V"),
    ],
    # Bach chorales, Monteverdi madrigals and lieder. In the chorales the bass part is the bass; where the
    # madrigals' basso rests or crosses above another voice, the lowest sounding voice is.
    # Bach chorales. Most corrections below follow the other analyst, whose figure fits the bass part.
    # The bass part plays C#3 under B-flat3, E4 and G4.
    ("early-choral-bach-johann-sebastian-chorales-021", "BCMH"): [
        ("m1 i6 b2 viio6/iv b3 iv", "m1 i6 b2 viio/iv b3 iv")
    ],
    # The bass part plays G3 under B-flat3, E-flat4 and G4.
    ("early-choral-bach-johann-sebastian-chorales-027", "BCMH"): [("m9 I b2 IV b3 V7", "m9 I b2 IV6 b3 V7")],
    # The bass part plays B2 under A3, D4 and F#4: B-D-F#-A in root position.
    ("early-choral-bach-johann-sebastian-chorales-052", "BCMH"): [("m4 ii65 b2 V7", "m4 ii7 b2 V7")],
    # The bass part holds D4 over the beat and resolves to C#4 under E4 and A4.
    ("early-choral-bach-johann-sebastian-chorales-078", "BCMH"): [
        ("m5 IV6 b2 V65 b3 V b4", "m5 IV6 b2 V65 b3 V6 b4")
    ],
    # The bass part plays A3 under F4: D-F-A over its fifth.
    ("early-choral-bach-johann-sebastian-chorales-079", "BCMH"): [
        ("m14 V b2 V6 b3 a: iv6", "m14 V b2 V6 b3 a: iv64")
    ],
    # The bass part plays G3 (then F#3) under B3 and D4.
    ("early-choral-bach-johann-sebastian-chorales-080", "BCMH"): [
        ("m5 D: viio6 b2 I6 b3 IV6 b4", "m5 D: viio6 b2 I6 b3 IV b4")
    ],
    # The bass part plays G#3 under B3 and D4 or B4 at m3 b3.5 and m9 b4.5.
    ("early-choral-bach-johann-sebastian-chorales-083", "BCMH"): [
        ("m3 IV b2 iii6 b3 IV65 b3.5 viio6", "m3 IV b2 iii6 b3 IV65 b3.5 viio"),
        ("b4 A: IV6 b4.5 viio6", "b4 A: IV6 b4.5 viio"),
    ],
    # The bass part plays G#3 under B3 and B4 at b2.5.
    ("early-choral-bach-johann-sebastian-chorales-084", "BCMH"): [
        ("b2 IV65 b2.5 viio6 b3 I b4 E: ii43", "b2 IV65 b2.5 viio b3 I b4 E: ii43")
    ],
    # The bass part plays A#3 under C#4: F#-A#-C# over its third.
    ("early-choral-bach-johann-sebastian-chorales-085", "BCMH"): [("m2 IV b4 V/V", "m2 IV b4 V6/V")],
    # The bass part plays C#3 under E4 at b3.5.
    ("early-choral-bach-johann-sebastian-chorales-086", "BCMH"): [
        ("b3 D: IV65 b3.5 viio6 b4 I", "b3 D: IV65 b3.5 viio b4 I")
    ],
    # A bare "N" is read as N6; the bass part plays G3 under B3 and D4 (m3 b2, chorale 58; m9 b3, chorale 360).
    ("early-choral-bach-johann-sebastian-chorales-058", "main"): [("m3 i b2 N b3", "m3 i b2 bII b3")],
    ("early-choral-bach-johann-sebastian-chorales-360", "main"): [("b2.5 VI b3 N b4", "b2.5 VI b3 bII b4")],
    # The bass part plays G2 under E4 and F4 (or D4): G-B-D-F in root position.
    ("early-choral-bach-johann-sebastian-chorales-337", "main"): [("b1.5 V6/5/V b2 V", "b1.5 V7/V b2 V")],
    # The bass part plays A2 under E4 and A4 at b4 (score m9, after the folded repeat).
    ("early-choral-bach-johann-sebastian-chorales-333", "main"): [
        ("m8 I6 b2 ii b2.5 viio6 b3 I || b4 V6", "m8 I6 b2 ii b2.5 viio6 b3 I || b4 V")
    ],
    # The bass part plays E3 under G#3 at m8 b4.
    ("early-choral-bach-johann-sebastian-chorales-259", "main"): [
        ("m8 VI b2 iv b3 i || b4 A: V6", "m8 VI b2 iv b3 i || b4 A: V")
    ],
    # The bass part plays A3, G#3, A3 under the dominant at m6 b4.5: its third is lowest.
    ("early-choral-bach-johann-sebastian-chorales-046", "main"): [
        (
            "m6 IV6 b1.5 I64 b2 ii6/5 b2.5 V b3 I || b4 ii b4.5 V7",
            "m6 IV6 b1.5 I64 b2 ii6/5 b2.5 V b3 I || b4 ii b4.5 V65",
        )
    ],
    ("early-choral-bach-johann-sebastian-chorales-046", "BCMH"): [
        (
            "m6 IV6 b1.5 I64 b2 ii65 b2.5 V b3 I b4 ii b4.5 V7",
            "m6 IV6 b1.5 I64 b2 ii65 b2.5 V b3 I b4 ii b4.5 V65",
        )
    ],
    # m6 (score m7): the bass part plays G3, G2, C3, B2, A2, G2; F and E never sound in it. m7: F2, then D2.
    ("early-choral-bach-johann-sebastian-chorales-339", "main"): [
        ("b2.5 V2 b3 I6 b4 I b4.5 V7/IV", "b2.5 V7 b3 I b4 I b4.5 V43/IV"),
        ("m7 ii b1.5 ii6", "m7 ii6 b1.5 ii"),
    ],
    # The bass part plays F3 under C-F-A at m4 b4; A sounds only in the soprano.
    ("early-choral-bach-johann-sebastian-chorales-006", "main"): [
        ("m4 I || b4 I6 C: IV6", "m4 I || b4 I C: IV")
    ],
    ("early-choral-bach-johann-sebastian-chorales-006", "BCMH"): [("m4 I b4 C: IV6", "m4 I b4 C: IV")],
    # The bass part plays F#3 under A3 in the tenor: B-D-F#-A over its fifth.
    ("early-choral-bach-johann-sebastian-chorales-017", "main"): [("m2 ii2", "m2 ii43")],
    ("early-choral-bach-johann-sebastian-chorales-017", "BCMH"): [("m2 A: ii2", "m2 A: ii43")],
    # The bass part plays A2 at m3 b3 and D under B-flat-D-F# at m7 b3, as the main analysis has them.
    ("early-choral-bach-johann-sebastian-chorales-026", "BCMH"): [
        ("b3 iii6 b4 vi7", "b3 iii b4 vi7"),
        ("m7 viio b2 g: iiø43 b3 III+ b4", "m7 viio b2 g: iiø43 b3 III+6 b4"),
    ],
    # The bass part plays B-flat2 for two beats, with B-flat3 in the tenor and G and D above.
    ("early-choral-bach-johann-sebastian-chorales-218", "main"): [("m3 i :||", "m3 i6 :||")],
    # The bass part plays C3 at m8 b2.
    ("early-choral-bach-johann-sebastian-chorales-289", "main"): [("m8 iv b2 viio6/5", "m8 iv b2 viio4/3")],
    # The bass part plays G3 under B3, C#4 and A#3 (score m11).
    ("early-choral-bach-johann-sebastian-chorales-290", "main"): [("m10 viio7/V b2 V", "m10 viio42/V b2 V")],
    # The bass part plays E3, then D3, under the label; no B or F sounds below it.
    ("early-choral-bach-johann-sebastian-chorales-029", "BCMH"): [("m7 I b2 V65/IV", "m7 I b2 V64/IV")],
    # The bass part plays G3 under the tonic at m7 b1.
    ("early-choral-bach-johann-sebastian-chorales-362", "main"): [("m7 I6 b2 iii", "m7 I b2 iii")],
    # Monteverdi madrigals. Where no voice is named, the basso is the lowest voice.
    # The basso plays E3 under the tenor's G3 at m8 b2.
    ("early-choral-monteverdi-claudio-madrigals-book-3-04", "main"): [
        ("m8 V b2 I64 b2.5", "m8 V b2 I6 b2.5")
    ],
    # The basso plays E3 under the tenor's C4 at m93 b1.
    ("early-choral-monteverdi-claudio-madrigals-book-3-05", "main"): [("m93 IV b2 V6", "m93 IV6 b2 V6")],
    # m54: the basso and alto rest and the canto's D4 is lowest. m9 b2: the tenor's C4 is lowest under A4 and C5.
    ("early-choral-monteverdi-claudio-madrigals-book-3-06", "main"): [
        ("m54 V6 b3 I", "m54 V b3 I"),
        ("m9 VI b2 iio64 b3 V", "m9 VI b2 iio6 b3 V"),
    ],
    # The basso rests; the quinto's F3 is lowest under D4 and F4 at m78 b4.
    ("early-choral-monteverdi-claudio-madrigals-book-3-07", "main"): [
        ("m78 i6 b3 v b4 i", "m78 i6 b3 v b4 i6")
    ],
    # The basso rests; the alto's A3 is lowest under F4, A4 and C5 at m51 b3.
    ("early-choral-monteverdi-claudio-madrigals-book-3-11", "main"): [("m51 V b3 I b4", "m51 V b3 I6 b4")],
    # The basso rests; the tenor's B-flat3 is lowest under G4, B-flat4 and D5 at m54 b4.
    ("early-choral-monteverdi-claudio-madrigals-book-3-18", "main"): [("m54 V b4 i", "m54 V b4 i6")],
    # The basso plays F#3 for two beats under the tenor's D4.
    ("early-choral-monteverdi-claudio-madrigals-book-3-19", "main"): [("m16 b3 V", "m16 b3 V6")],
    # m10 b4: the basso rests and the tenor's B-flat3 is lowest under D4, F4 and D5. m35 b4: three voices, with
    # the tenor's C4 and B-flat3 under G4 and B-flat4.
    ("early-choral-monteverdi-claudio-madrigals-book-4-06", "main"): [
        ("m10 V || b4 III6 ", "m10 V || b4 III "),
        ("m35 b4 i64", "m35 b4 i6"),
    ],
    # m5 b3: three voices; the alto's B-flat3 is lowest under G4 and D4. m55: the basso plays F#3 for two beats.
    ("early-choral-monteverdi-claudio-madrigals-book-4-07", "main"): [
        ("m5 b2.5 IV b3 i", "m5 b2.5 IV b3 i6"),
        ("m55 V7 b3 vio6 d: iio6", "m55 V65 b3 vio6 d: iio6"),
    ],
    # The basso plays D3 under F3 and A3 at m55 b1.
    ("early-choral-monteverdi-claudio-madrigals-book-4-09", "main"): [("m55 iv6 b2 i6", "m55 iv b2 i6")],
    # The basso plays B2 for two beats, then A2 under viio6 and G2.
    ("early-choral-monteverdi-claudio-madrigals-book-4-10", "main"): [
        ("m37 b2 IV b3 G: I", "m37 b2 IV b3 G: I6")
    ],
    # Three voices in parallel sixth chords; the alto's B-flat3 is lowest at b3 of m45 and m54.
    ("early-choral-monteverdi-claudio-madrigals-book-4-14", "main"): [
        ("m45 III6 b2.5 ii6 b3 i b4 VII6", "m45 III6 b2.5 ii6 b3 i6 b4 VII6"),
        ("m54 III6 b2.5 ii6 b3 i b4 VII6", "m54 III6 b2.5 ii6 b3 i6 b4 VII6"),
    ],
    # The basso plays C#3 under the tenor's E3 and the alto's A3.
    ("early-choral-monteverdi-claudio-madrigals-book-4-18", "main"): [("m3 b3 V", "m3 b3 V6")],
    # The basso rests; the tenor holds F3 for the whole bar under A3 and C4.
    ("early-choral-monteverdi-claudio-madrigals-book-4-19", "main"): [("m55 I6", "m55 I")],
    # m29: three voices, the tenor's D4 lowest. m41: the tenor and quinto sound G4 under the canto's B-flat4.
    ("early-choral-monteverdi-claudio-madrigals-book-5-06", "main"): [
        ("m29 v b3 VI", "m29 v b3 VI6"),
        ("m41 b2 iv6 b3 III", "m41 b2 iv b3 III"),
    ],
    # Lieder. The piano's left hand holds the bass in each.
    # The analyst's own "#5-6" and "7-6" are figures over C, the left hand's note; "m31-60 = m1-30" carries the
    # correction to mm. 36-37.
    (
        "openscore-liedercorpus-coleridge-taylor-samuel-6-sorrow-songs-op-57-2-when-i-am-dead-my-dearest",
        "main",
    ): [
        ("m6 ii\n", "m6 ii6\n"),
        ("m7 ii\n", "m7 ii6\n"),
    ],
    # The left hand plays A3 and C4 under D#, F# and A.
    ("openscore-liedercorpus-schumann-robert-dichterliebe-op-48-15-aus-alten-marchen-winkt-es", "main"): [
        ("m98 viio7", "m98 viio43")
    ],
    # The left hand plays F2 under C-flat3, A-flat3 and D5: F-A-flat-C-flat-D in root position.
    ("openscore-liedercorpus-schumann-robert-dichterliebe-op-48-11-ein-jungling-liebt-ein-madchen", "main"): [
        ("m31 Eb: iio65", "m31 Eb: iio7")
    ],
    # The left hand plays B3 under D4, G4 and B4 at m11 b1.5.
    ("openscore-liedercorpus-schumann-robert-dichterliebe-op-48-03-die-rose-die-lilie", "main"): [
        ("m11 b1.5 I64 b2 V43", "m11 b1.5 I6 b2 V43")
    ],
    # The left hand rises B-flat2, C3, C#3, D3; it plays D3, F3 and D4 under the tonic.
    ("openscore-liedercorpus-schubert-franz-schwanengesang-d-957-03-fruhlingssehnsucht", "main"): [
        ("m8 viio7/iii b2 I", "m8 viio7/iii b2 I6")
    ],
    # mm. 23 and 27: the left hand plays F3 under the tonic, then C#3. m26: C3, B-flat2, A2 under I, iv6 and V7.
    ("openscore-liedercorpus-schubert-franz-schwanengesang-d-957-01-liebesbotschaft", "main"): [
        ("m23 i b1.5 V65", "m23 i6 b1.5 V65"),
        ("m27 i b1.5 V65", "m27 i6 b1.5 V65"),
        ("m26 I6 b1.5", "m26 I b1.5"),
    ],
    # The left hand plays G1 and G2 under the C pedal at m15 b1.5, between A and F.
    ("openscore-liedercorpus-schubert-franz-die-schone-mullerin-d-795-01-das-wandern", "main"): [
        ("b1.5 V65[no3] b2 I", "b1.5 V43[no3] b2 I")
    ],
    # The left hand plays B2 and F#3 under B3 and F#4 at m41 b3.
    ("openscore-liedercorpus-schubert-franz-winterreise-d-911-05-der-lindenbaum", "main"): [
        ("m41 V b1.67 I b2 ii b3 V65", "m41 V b1.67 I b2 ii b3 V7")
    ],
    # The left hand plays C5 and then C-flat5 under the right hand's E-flat5 and A-flat5.
    ("openscore-liedercorpus-schubert-franz-winterreise-d-911-15-die-kraehe", "main"): [
        ("b2 I6 b2.5 IV b2.75 iv", "b2 I6 b2.5 IV6 b2.75 iv6")
    ],
    # m13: the left hand plays A1 and A2, then C2 and C3, after G1 and A-flat1 in m12. m19: C4 under E-flat4,
    # F#4 and A4.
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-5-lieder-op-10-3-abendbild", "main"): [
        ("m13 viio65/V b2 viio43/V", "m13 viio7/V b2 viio65/V"),
        ("m19 i b2 viio7", "m19 i b2 viio43"),
    ],
    # m4: the left hand descends E4, D4, C#4, B3, a step a beat. m9: F#3, E3, D#3.
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-5-lieder-op-10-2-vorwurf", "main"): [
        ("m4 i b2 viio43/VI b3 VI b4 viio43/iv", "m4 i6 b2 viio43/VI b3 VI6 b4 viio43/iv"),
        ("m9 c#: viio43 b2 i b3 V9/V", "m9 c#: viio43 b2 i6 b3 V9/V"),
    ],
    # The left hand plays F2 and F3 under C-flat4, E-flat4 and A-flat4.
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-5-lieder-op-10-4-im-herbste", "main"): [
        ("m13 i6 b3 iiø6 b4 V", "m13 i6 b3 iiø7 b4 V")
    ],
    # The left hand plays B3 under F#4 and A4; D does not sound. "m3" is copied to mm. 20, 44 and 61.
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-5-lieder-op-10-5-bergeslust", "main"): [
        ("m3 I b2 IV b2.67 ii65", "m3 I b2 IV b2.67 ii7")
    ],
    # The left hand plays E-flat2 and E-flat3 for a beat and a half under C4 and G4; "m28-35 = m2-9" carries
    # the correction to m30.
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-6-lieder-op-1-1-schwanenlied", "main"): [
        ("m4 iv b2 iiø65", "m4 iv6 b2 iiø65")
    ],
    # The left hand plays B-flat2 and B-flat3 under the tonic, then A2, G2 and F#2.
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-3-lieder-2-verlust", "main"): [
        ("m35 i b2 V64", "m35 i6 b2 V64")
    ],
    # The left hand plays D3 and E3 under G#3, B3 and E4 at m28 b3.
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-3-lieder-3-die-nonne", "main"): [
        ("m28 V7[no3] b2 Cad64 b3 V7", "m28 V7[no3] b2 Cad64 b3 V42")
    ],
    # The left hand plays C4 under the voice's A-flat4 in the upbeat.
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-6-lieder-op-9-5-der-maiabend", "main"): [
        ("m0 b3.67 Ab: I", "m0 b3.67 Ab: I6")
    ],
    # The left hand plays F3 under D4, G4 and B4.
    ("openscore-liedercorpus-reichardt-louise-zwolf-gesange-op-3-07-die-wiese", "main"): [
        ("b2.67 C: V43", "b2.67 C: V42")
    ],
    # The left hand plays C4 under E-flat4, A-flat4 and C5 at m23 b3.
    ("openscore-liedercorpus-wolf-hugo-eichendorff-lieder-20-waldmadchen", "main"): [
        ("m23 I64 b2 I b3 bII", "m23 I64 b2 I b3 bII6")
    ],
}
# The Op. 20 analyses write German sixths as "Ger7", whose figures put the raised fourth degree in the bass.
# In each label below, the lowered sixth degree is the cello's lowest note throughout and no part sounds the
# raised fourth below it, so the chord is Ger65.
GER65_CORRECTIONS = {
    ("quartets-haydn-franz-joseph-op20-no1-3", "main"): [
        ("m27 Ger7/V", "m27 Ger65/V"),
        ("m53 IV b2 I6 b3 Ger7/V", "m53 IV b2 I6 b3 Ger65/V"),
        ("m55 V b2 V6/V b3 Ger7/vi", "m55 V b2 V6/V b3 Ger65/vi"),
        ("m85 Ger7", "m85 Ger65"),
    ],
    ("quartets-haydn-franz-joseph-op20-no2-1", "main"): [
        ("m42 Ger7/i", "m42 Ger65/i"),
        ("m101 Ger7/i", "m101 Ger65/i"),
    ],
    ("quartets-haydn-franz-joseph-op20-no2-4", "main"): [("m107 Ger7", "m107 Ger65")],
    ("quartets-haydn-franz-joseph-op20-no3-1", "main"): [("m225 Ger7 b2 viio7/V", "m225 Ger65 b2 viio7/V")],
    ("quartets-haydn-franz-joseph-op20-no3-3", "main"): [("m63 Ger7", "m63 Ger65")],
    ("quartets-haydn-franz-joseph-op20-no4-1", "main"): [
        ("m39 Ger7", "m39 Ger65"),
        ("m172 Ger7", "m172 Ger65"),
    ],
    ("quartets-haydn-franz-joseph-op20-no4-2", "main"): [
        ("m11 b1.5 Ger7", "m11 b1.5 Ger65"),
        ("m16 Ger7", "m16 Ger65"),
        ("m29 VI b2 Ger7", "m29 VI b2 Ger65"),
        ("m70 Ger7", "m70 Ger65"),
        ("m83 b1.5 Ger7", "m83 b1.5 Ger65"),
        ("m88 Ger7", "m88 Ger65"),
    ],
    ("quartets-haydn-franz-joseph-op20-no4-4", "main"): [
        ("m26 b4 Ger7", "m26 b4 Ger65"),
        ("m28 V b4 Ger7", "m28 V b4 Ger65"),
        ("m29 V b4 Ger7", "m29 V b4 Ger65"),
        ("m103 b4 Ger7", "m103 b4 Ger65"),
    ],
    ("quartets-haydn-franz-joseph-op20-no5-1", "main"): [
        ("m9 Ger7", "m9 Ger65"),
        ("m11 V b3 i b4 Ger7", "m11 V b3 i b4 Ger65"),
        ("m81 f: i b3 Ger7", "m81 f: i b3 Ger65"),
        ("m149 f: Ger7", "m149 f: Ger65"),
    ],
    ("quartets-haydn-franz-joseph-op20-no5-2", "main"): [("m32 i6 b2 i b3 Ger7", "m32 i6 b2 i b3 Ger65")],
    ("quartets-haydn-franz-joseph-op20-no6-1", "main"): [("m68 Ger7", "m68 Ger65")],
    ("quartets-haydn-franz-joseph-op20-no6-2", "main"): [("m74 Ger7", "m74 Ger65")],
}
for _table in (INVERSION_CORRECTIONS, GER65_CORRECTIONS):
    for _key, _corrections in _table.items():
        KEY_CORRECTIONS.setdefault(_key, []).extend(_corrections)
ANET_SPLIT_MODULES = ["wir", "abc_dcml", "mps", "wirwtc"]
ANET_SPLITS = ["training", "validation", "test"]
# A minor triad or seventh chord on the seventh degree: "vii" without a diminished sign or an accidental.
MINOR_SEVENTH_DEGREE = re.compile(r"(?<![#b-])vii(?![o%ø+])")
EIGHTH_NOTE_METER = re.compile(r"^(Time Signature:\s*)(3/8)", re.IGNORECASE | re.MULTILINE)
ADDED_TONES = re.compile(r"\[(?:no|add)[^\]]*\]")

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data"
# Whether to apply KEY_CORRECTIONS, MEASURE_SHIFTS and EXCLUDED_SPANS.
APPLY_CORRECTIONS = True


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--jobs", type=int, default=os.cpu_count())
    parser.add_argument("--data", type=Path, default=DATA)
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--no-corrections", action="store_true")
    args = parser.parse_args()
    if args.no_corrections and args.data.resolve() == DATA.resolve():
        parser.error("--no-corrections needs --data, so that data/ keeps the corrected labels")
    use_data_directory(args.data.resolve(), not args.no_corrections)
    fetch_sources()
    fetch_dcml_sources()
    wir_pieces = discover_pieces()
    attach_anet_splits(wir_pieces)
    anet_pieces = discover_anet_pieces()
    for piece in anet_pieces:
        piece["id"] = slugify(piece["wir_path"])
    initargs = (DATA, APPLY_CORRECTIONS)
    with multiprocessing.Pool(args.jobs, initializer=use_data_directory, initargs=initargs) as pool:
        wir_results = pool.map(convert_piece, wir_pieces, chunksize=4)
        anet_results = pool.map(convert_piece, anet_pieces, chunksize=4)
    # The agreement set predates the TAVERN pieces and keeps to When in Rome's own scores.
    for piece in wir_results:
        if len(piece["analyses"]) >= 2:
            piece["sets"].append("agreement")
    manifest = [piece for piece in wir_results + anet_results if piece["analyses"]]
    attach_tune_sets(manifest)
    write_manifest(manifest, args.manifest or DATA / "manifest.json")
    print_summary(manifest)


def use_data_directory(path, apply_corrections=True):
    """Reads and writes the corpus in `path` instead of data/, in this process and in the module it uses,
    applying the corrections to the analyses or not."""
    global DATA, APPLY_CORRECTIONS
    DATA = path
    APPLY_CORRECTIONS = apply_corrections
    prepare_corpus_anet.use_data_directory(path)
    prepare_corpus_cadences.use_data_directory(path)


def fetch_sources():
    for name, (url, commit) in SOURCES.items():
        target = DATA / "sources" / name
        if target.exists():
            continue
        if commit is None:
            subprocess.run(["git", "clone", "-q", "--depth", "1", url, str(target)], check=True)
            continue
        subprocess.run(["git", "clone", "-q", "--filter=blob:none", url, str(target)], check=True)
        subprocess.run(["git", "-C", str(target), "checkout", "-q", commit], check=True)


def discover_pieces():
    corpus = DATA / "sources" / "When-in-Rome" / "Corpus"
    pieces = []
    for directory, _, files in sorted(os.walk(corpus)):
        analyses = sorted(
            f
            for f in files
            if f.startswith("analysis") and f.endswith((".txt", ".rntxt")) and f not in EXCLUDED_ANALYSES
        )
        if not analyses:
            continue
        score = find_score(Path(directory), files)
        if score is None:
            continue
        relative = Path(directory).relative_to(corpus)
        directory_in_data = Path(directory).relative_to(DATA)
        pieces.append(
            {
                "id": slugify("/".join(relative.parts)),
                "wir_path": str(relative),
                "score": str(score.relative_to(DATA)),
                "analysis_files": {analyst_name(f): str(directory_in_data / f) for f in analyses},
                "sets": [relative.parts[0].lower()],
            }
        )
    return pieces


def find_score(directory, files):
    if "score.mxl" in files:
        return directory / "score.mxl"
    if "remote.json" not in files:
        return None
    remote = json.loads((directory / "remote.json").read_text())
    url = remote.get("remote_score_mxl", "")
    if "MarkGotham/Chorale-Corpus/" in url:
        return find_chorale_score(url.split("MarkGotham/Chorale-Corpus/", 1)[1])
    if "remote_score_music21" in remote:
        import music21

        path = music21.corpus.getWork(remote["remote_score_music21"])
        return copy_into_data(Path(path), remote["remote_score_music21"])
    return None


def find_chorale_score(url_path):
    """Resolves a Chorale Corpus URL to the local clone, tolerating renamed folders."""
    relative = re.sub(r"^(refs/heads/)?main/", "", url_path)
    for candidate in (relative, relative.replace(",_", "_")):
        path = DATA / "sources" / "Chorale-Corpus" / candidate
        if path.exists():
            return path
    return None


def copy_into_data(source, name):
    target = DATA / "scores" / name
    target.parent.mkdir(parents=True, exist_ok=True)
    data = corrected_score(name, source.read_bytes())
    if not target.exists() or target.read_bytes() != data:
        target.write_bytes(data)
    return target


def slugify(text):
    ascii_text = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", ascii_text.lower()).strip("-")


def attach_anet_splits(pieces):
    """Tags pieces with the AugmentedNet split (training/validation/test) that contains them."""
    by_key = {piece_match_key(p["wir_path"]): p for p in pieces}
    for module in ANET_SPLIT_MODULES:
        duples, splits = load_anet_module(module)
        for split, ids in splits.items():
            for anet_id in ids:
                piece = by_key.get(anet_match_key(module, anet_id, duples))
                if piece is not None:
                    piece["sets"] += [f"anet-{split}", f"anet-{split}-{module}"]
                    piece["anet_id"] = anet_id


def piece_match_key(wir_path):
    """Builds a key from composer, collection and number that survives When in Rome's renames."""
    parts = Path(wir_path).parts[1:]
    return tuple(normalize_component(part) for part in parts)


def normalize_component(text):
    text = slugify(text).replace("-", "")
    return re.sub(r"(?<![0-9])0+(?=[0-9])", "", text)


def anet_match_key(module, anet_id, duples):
    if module == "abc_dcml":
        match = re.fullmatch(r"abc-op(\d+)(?:-no(\d+))?-(\d+)", anet_id)
        opus = f"op{match[1]}" + (f"no{match[2]}" if match[2] else "")
        return ("beethovenludwigvan", opus, match[3])
    if module == "mps":
        match = re.fullmatch(r"mps-k(\d+)-(\d+)", anet_id)
        return ("mozartwolfgangamadeus", f"k{match[1]}", match[2])
    analysis_path = Path(duples[anet_id][0]).parent
    corpus_parts = analysis_path.parts[analysis_path.parts.index("Corpus") + 2 :]
    return tuple(normalize_component(part) for part in corpus_parts)


def convert_piece(piece):
    analyses = {}
    cadences = {}
    for analyst, analysis_file in piece.pop("analysis_files").items():
        corrections, shifts, span = corrections_of((piece["id"], analyst))
        target = convert_analysis(piece, analyst, analysis_file, (corrections, shifts, span))
        if target is None:
            continue
        analyses[analyst] = target
        if has_labels(json.loads((DATA / target).read_text())["harmonies"]):
            cadences[analyst] = target
    piece["analyses"] = analyses
    dcml = dcml_conversion(piece)
    if dcml is not None:
        target = convert_analysis(piece, "DCML", dcml, ([], [], None))
        if target is not None:
            cadences["DCML"] = target
    if cadences:
        piece["cadences"] = cadences
    return piece


def convert_analysis(piece, analyst, analysis_file, corrections):
    """Writes one analysis as JSON, with its cadence labels and phrase endings,
    and returns its path within the data directory, or None if it cannot be read."""
    text_corrections, shifts, span = corrections
    try:
        harmonies = extract_harmonies(DATA / analysis_file, text_corrections, phrase_end_rule(piece))
    except Exception as error:  # noqa: BLE001 - malformed files are reported and skipped.
        print(f"skipping {analysis_file}: {error}")
        return None
    table = dcml_table(DATA / analysis_file)
    if table is not None:
        unplaced = attach_dcml_cadences(harmonies, table)
        if unplaced:
            print(f"{analysis_file}: {unplaced} cadences of {table.name} found no harmony")
    shift_measures(harmonies, shifts)
    exclude_span(harmonies, span)
    target = DATA / "groundtruth" / piece["id"] / f"{analyst}.json"
    write_if_changed(target, json.dumps({"source": analysis_file, "harmonies": harmonies}))
    return str(target.relative_to(DATA))


def dcml_conversion(piece):
    """Returns When in Rome's conversion of a DCML table for a BPS piece, whose benchmark analysis is another's."""
    if not any(name.endswith("-bps") for name in piece["sets"]):
        return None
    path = DATA / "sources" / "When-in-Rome" / "Corpus" / piece["wir_path"] / "analysis_DCML.txt"
    return str(path.relative_to(DATA)) if path.exists() else None


def corrections_of(key):
    """Returns the text corrections, measure shifts and excluded span of an analysis, by piece and analyst,
    or none of them when corrections are off."""
    if not APPLY_CORRECTIONS:
        return [], [], None
    return KEY_CORRECTIONS.get(key, []), MEASURE_SHIFTS.get(key, []), EXCLUDED_SPANS.get(key)


def shift_measures(harmonies, shifts):
    for first_measure, bars in shifts:
        for harmony in harmonies:
            if harmony["measure"] >= first_measure:
                harmony["measure"] += bars


def exclude_span(harmonies, span):
    if span is None:
        return
    first_measure, last_measure, reason = span
    last_measure = float("inf") if last_measure is None else last_measure
    for harmony in harmonies:
        if first_measure <= harmony["measure"] <= last_measure:
            harmony["excluded"] = reason


def write_if_changed(path, text):
    """Replaces a file in one step, or not at all when it is unchanged, so that running benchmarks are not disturbed."""
    if path.exists() and path.read_text() == text:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_name(path.name + ".tmp")
    temporary.write_text(text)
    os.replace(temporary, path)


def analyst_name(analysis_file):
    stem = Path(analysis_file).stem
    return "main" if stem == "analysis" else stem.removeprefix("analysis_")


def extract_harmonies(path, corrections=(), phrase_rule=None):
    """Reads an analysis's Roman numerals as harmony records, marking phrase endings by `phrase_rule`
    (see `phrase_end_rule`), or none when it is None."""
    import music21

    text = path.read_text(encoding="utf-8-sig")
    for old, new in corrections:
        assert text.count(old) == 1, f"{path}: expected one {old!r}"
        text = text.replace(old, new)
    try:
        score = music21.converter.parse(text, format="romantext", forceSource=True)
    except music21.romanText.translate.RomanTextTranslateException as error:
        if "too many notes" not in str(error):
            raise
        # Some files count the beats of 3/8 in eighth notes, which music21 reads only from "slow 3/8".
        slow_text = EIGHTH_NOTE_METER.sub(r"\1slow \2", text)
        score = music21.converter.parse(slow_text, format="romantext", forceSource=True)
    harmonies = []
    marked = []
    for measure in score.parts[0].getElementsByClass("Measure"):
        rns = list(measure.getElementsByClass("RomanNumeral"))
        marked += [len(harmonies) + index for index in phrase_marks(measure, rns)]
        harmonies += [harmony_record(measure, rn, underlying_chord(rn)) for rn in rns]
    if phrase_rule is not None:
        mark_phrase_ends(harmonies, marked, phrase_rule)
    return harmonies


def underlying_chord(rn):
    """Returns the chord a Roman numeral stands for, correcting two readings of music21's.

    - Suspended and added tones, such as [no3][add4], are dropped, so that the chord keeps its quality.
    - In minor, a minor triad on the seventh degree (vii, or a tonicized /vii) is built on the natural
      seventh. music21 builds it on the leading tone, which gives chords such as B# D# F## in C# minor.
    """
    from music21 import roman

    figure = natural_minor_sevenths(ADDED_TONES.sub("", rn.figure), rn.key.mode)
    if figure == rn.figure:
        return rn
    # CAUTIONARY is the convention music21 applies when it reads RomanText.
    convention = roman.Minor67Default.CAUTIONARY
    return roman.RomanNumeral(figure, rn.key, sixthMinor=convention, seventhMinor=convention)


def natural_minor_sevenths(figure, mode):
    """Marks minor triads on the seventh degree of a minor key as flat, part by part of a figure such as V/vii."""
    parts = figure.split("/")
    for index in reversed(range(len(parts))):
        if mode == "minor":
            parts[index] = MINOR_SEVENTH_DEGREE.sub("bvii", parts[index])
        mode = "minor" if re.search(r"[iv]", parts[index]) else "major"
    return "/".join(parts)


def harmony_record(measure, rn, chord):
    """Describes a Roman numeral, taking the root, bass and pitches from the chord it stands for."""
    key = rn.key
    tonicized = chord.secondaryRomanNumeralKey
    return {
        "measure": measure.number,
        "measure_suffix": measure.numberSuffix or "",
        "offset": float(rn.offset),
        "figure": rn.figure,
        "key": {"tonic": key.tonic.name, "mode": key.mode},
        "tonicized_key": {"tonic": tonicized.tonic.name, "mode": tonicized.mode} if tonicized else None,
        "root": chord.root().name,
        "bass": chord.bass().name,
        "pitches": [p.name for p in chord.pitches],
    }


def attach_tune_sets(manifest):
    """Adds the tuning sets, which hold every piece outside AugmentedNet's test split.

    - tune: all such pieces.
    - tune-<module>: the training and validation pieces of an AugmentedNet module.
    - tune-<category>: the pieces of a When in Rome category that belong to no AugmentedNet module.
    - agreement-tune: the agreement pieces outside the test split.
    """
    for piece in manifest:
        sets = piece["sets"]
        if "anet-test" in sets:
            continue
        modules = [
            name.split("-", 2)[2]
            for name in sets
            if name.startswith(tuple(f"anet-{s}-" for s in ANET_SPLITS))
        ]
        category = Path(piece["wir_path"]).parts[0].lower()
        extra = ["tune"] + [f"tune-{name}" for name in modules or [category]]
        if "agreement" in sets:
            extra.append("agreement-tune")
        sets += extra


def write_manifest(manifest, path):
    """Replaces the manifest in one step, so that readers never see a partly written file."""
    ids = [piece["id"] for piece in manifest]
    assert len(ids) == len(set(ids)), "duplicate piece ids"
    temporary = path.with_name(path.name + ".tmp")
    temporary.write_text(json.dumps(manifest, indent=1, ensure_ascii=False))
    os.replace(temporary, path)


def print_summary(manifest):
    counts = {}
    for piece in manifest:
        for name in piece["sets"]:
            counts[name] = counts.get(name, 0) + 1
    for name, count in sorted(counts.items()):
        print(f"{name:40} {count}")


if __name__ == "__main__":
    main()
