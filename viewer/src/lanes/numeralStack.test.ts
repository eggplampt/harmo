import { expect, test } from "vitest";
import type { ChordOffer, Reading } from "../analysisDocument";
import { chorale001 } from "../testing/chorale001";
import { offer, reading } from "../testing/documentBuilders";
import { beatFigures, keepsOpen, offerHint } from "./numeralStack";

/** A figure heard at the beat among the chords offered, written as the given reading. */
const beat = (heardAs: Reading): ChordOffer => ({
  chord: "D",
  inversion: 1,
  heard_at_beat: true,
  heard_as: heardAs,
  shortfall: 0,
  held_by: reading("G", "V"),
  trace: [],
});

test("a reading recalled from those offered at the time does not keep a chord open", () => {
  expect(keepsOpen(chorale001, offer("D", "I", 0, { recalled: true }))).toBe(false);
});

test("a figure heard at the beat that the Roman-numeral readings already give is not listed again", () => {
  const joint = [offer("G", "V", 0), offer("G", "V6", 0, { heard_at_beat: true })];
  expect(beatFigures({ beam_slice: 0, joint, chords: [beat(reading("G", "V6"))] })).toEqual([]);
});

test("the hover text of the other chord of the two notes sounding says so", () => {
  const other = offer("A", "ii6", 0.5, { dyad_triad: true });
  expect(offerHint(other, 0.5)).toBe(
    "ii6 in A, 0.5 behind the reading ranked first, the other chord of the key that holds the only two notes sounding over this bass",
  );
});

test("the hover text of a reading offered over the bass sounding at the moment says so", () => {
  const moment = offer("C", "V65", 0.5, { bass_at_moment: true });
  expect(offerHint(moment, 0.5)).toBe(
    "V65 in C, 0.5 behind the reading ranked first, over the bass it has reached at this moment",
  );
});
