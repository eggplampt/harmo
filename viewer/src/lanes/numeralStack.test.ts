import { expect, test } from "vitest";
import type { ChordOffer, Reading } from "../analysisDocument";
import { chorale001 } from "../testing/chorale001";
import { offer, reading } from "../testing/documentBuilders";
import { beatFigures, keepsOpen } from "./numeralStack";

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
