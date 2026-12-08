import { expect, test } from "vitest";
import { tonicization } from "../testing/documentBuilders";
import { sentenceFaults } from "../testing/sentenceFaults";
import {
  MODULATION_DIFFERENCE,
  TONICIZATION_MEANING,
  expertTurnHint,
  turnHeardSentence,
  turnHeldSentence,
  turnHint,
  turnLabel,
  turnLongLabel,
  turnMemberSentence,
  turnRevisedHint,
  turnStatusSentence,
  turnTitle,
} from "./tonicizationWords";

const applied = tonicization(["C", "G", "V"], [8, 10]);
const towardMinor = tonicization(["C", "a", "vi"], [8, 10]);
const area = tonicization(["a", "E", "V"], [8, 16], { notation: "brief_key_area" });

const SENTENCES: [string, string, string][] = [
  [
    "the hover text of a tonicization",
    turnHint(applied),
    "Tonicization of V in C major: a brief turn toward G major, within C major.",
  ],
  [
    "the hover text of a tonicization that was revised",
    turnRevisedHint(towardMinor),
    "Tonicization of vi in C major: a brief turn toward A minor, within C major. Heard so at the time, revised later.",
  ],
  [
    "the status of a tonicization written with applied chords",
    turnStatusSentence(applied),
    "This stretch turns toward G major, the key of V in C major. The reading stays in C major and writes these chords in relation to G major.",
  ],
  [
    "the status of a tonicization written as a key area",
    turnStatusSentence(area),
    "This stretch turns toward E major, the key of V in A minor. The reading writes its chords in E major, but it comes from A minor, goes straight back to A minor and does not confirm E major on the way, so the stretch lies within A minor.",
  ],
  [
    "when the listener heard applied chords",
    turnHeardSentence(applied, "m. 3, beat 1"),
    "The listener first heard this turn within C major at m. 3, beat 1.",
  ],
  [
    "when the listener heard a key area as a tonicization",
    turnHeardSentence(area, "m. 5, beat 1"),
    "The listener first heard this turn as lying within A minor at m. 5, beat 1, once the music had come back to A minor. Until then it could have been the start of a change of key to E major.",
  ],
  [
    "a tonicization whose first hearing the document does not give",
    turnHeardSentence(applied, undefined),
    "The analysis does not say when the listener first heard it so.",
  ],
  [
    "how long a revised tonicization was heard",
    turnHeldSentence("m. 3, beat 1", "m. 4, beat 2"),
    "Heard as a tonicization at the time, revised later. The listener heard it so from m. 3, beat 1 until m. 4, beat 2.",
  ],
  [
    "a tonicization heard to the end of the piece",
    turnHeldSentence("m. 3, beat 1", undefined),
    "Heard as a tonicization at the time, revised later. The listener heard it so from m. 3, beat 1.",
  ],
  [
    "the note on a chord of a tonicization",
    turnMemberSentence(towardMinor),
    "This chord belongs to a tonicization of vi in C major: a brief turn toward A minor that does not change the key.",
  ],
  [
    "the hover text of an expert's applied chords",
    expertTurnHint(applied, false, "in the expert analysis"),
    "Tonicization of V in C major, in the expert analysis: these chords are written in relation to G major.",
  ],
  [
    "the hover text of an expert's brief key area",
    expertTurnHint(area, true, "in DT's analysis"),
    "Tonicization of V in A minor: the labels are in E major here, in DT's analysis, between two stretches in A minor and with nothing that confirms E major.",
  ],
  ["what a tonicization is", TONICIZATION_MEANING, TONICIZATION_MEANING],
  ["how it differs from a modulation", MODULATION_DIFFERENCE, MODULATION_DIFFERENCE],
];

test.each(SENTENCES)("%s reads as written", (_, sentence, expected) => {
  expect(sentence).toBe(expected);
});

test.each(SENTENCES)("%s is well formed", (_, sentence) => {
  expect(sentenceFaults(sentence)).toEqual([]);
});

test("a tonicization is labelled with an arrow to the degree it turns toward", () => {
  expect(turnLabel(towardMinor)).toBe("→ vi");
});

test("the fuller label also names the key turned toward", () => {
  expect(turnLongLabel(towardMinor)).toBe("→ vi (A minor)");
});

test("a tonicization is titled by its degree in the key around it", () => {
  expect(turnTitle(area)).toBe("Tonicization of V in A minor");
});
