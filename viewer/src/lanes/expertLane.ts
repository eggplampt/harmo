import type { AnalysisDocument } from "../analysisDocument";
import type { Analyst, ExpertDocument, ExpertLabel } from "../expertDocument";
import { expertCadenceBoxes } from "./expertCadenceBoxes";
import { differenceBox } from "./expertDifferenceBox";
import { keyWords } from "../wording/keyWords";
import { type Lane, type LaneBox, mergeAdjacent } from "./lane";

/**
 * Builds one lane per analyst: the expert's cadences, keys and Roman numerals, and under them
 * a mark wherever the final reading differs. The lanes are a fixed reference: they do not follow the playhead.
 */
export function expertLanes(expert: ExpertDocument, document: AnalysisDocument): Lane[] {
  return expert.analysts.map((analyst, index) => {
    const cadences = index === 0 ? expertCadenceBoxes(expert) : [];
    const source = sourceWords(analyst);
    return {
      id: "expert",
      name: "Expert",
      note: `${analystWords(analyst.name)} · ≠ where harmo's final reading differs`,
      rows: [
        ...(cadences.length > 0 ? [cadences] : []),
        mergeAdjacent(analyst.labels.map((label) => keyBand(label, source))),
        analyst.labels.map((label) => numeralBox(label, source)),
        analyst.differences.map((difference) => differenceBox(difference, analyst, document)),
      ],
    };
  });
}

/**
 * Puts the expert lanes above the Roman numerals they are compared with,
 * and names every other lane as harmo's so that the two are not mistaken for each other.
 */
export function besideExpert(lanes: Lane[], expert: Lane[]): Lane[] {
  if (expert.length === 0) return lanes;
  const named = lanes.map((lane) => ({
    ...lane,
    note: lane.note ? `harmo · ${lane.note}` : "harmo",
  }));
  const numerals = named.findIndex((lane) => lane.id === "numerals");
  return [...named.slice(0, numerals), ...expert, ...named.slice(numerals)];
}

/** Names an analyst in the lane's note. */
function analystWords(name: string): string {
  return name === "main" ? "main analysis" : `analyst ${name}`;
}

/** Names where an analyst's labels come from, to end a hover text. */
function sourceWords(analyst: Analyst): string {
  return analyst.name === "main" ? "in the expert analysis" : `in ${analyst.name}'s analysis`;
}

function keyBand(label: ExpertLabel, source: string): LaneBox {
  const words = keyWords(label.reading.key);
  return {
    start: label.start,
    end: label.end,
    label: label.reading.key,
    longLabel: words,
    hint: `${words}, ${source}`,
    uncertain: false,
    texture: "plain",
    look: "expert-key",
  };
}

function numeralBox(label: ExpertLabel, source: string): LaneBox {
  return {
    start: label.start,
    end: label.end,
    label: label.reading.figure,
    hint: `${label.reading.figure} in ${label.reading.key}, ${source}`,
    uncertain: false,
    texture: "plain",
    look: "expert-numeral",
  };
}
