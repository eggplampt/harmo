import type { AnalysisDocument } from "../analysisDocument";
import type { Analyst, ExpertDocument, ExpertLabel, ExpertTonicization } from "../expertDocument";
import { expertCadenceBoxes } from "./expertCadenceBoxes";
import { differenceBox } from "./expertDifferenceBox";
import { keyWords } from "../wording/keyWords";
import { expertTurnHint, turnLabel, turnLongLabel } from "../wording/tonicizationWords";
import { type Lane, type LaneBox, mergeAdjacent } from "./lane";

/**
 * Builds one lane per analyst: the expert's cadences, keys with the tonicizations inside them
 * and Roman numerals. The expert's labels are a fixed reference: they do not follow the playhead.
 * Beside the reading ranked first at the end, a mark under them shows wherever the reading ranked first at the end differs.
 * Beside what the listener holds at the playhead they stand alone (`compares` false),
 * since the marks would tell what the reading ranked first at the end makes of music not yet heard.
 */
export function expertLanes(
  expert: ExpertDocument,
  document: AnalysisDocument,
  compares = true,
): Lane[] {
  return expert.analysts.map((analyst, index) => {
    const cadences = index === 0 ? expertCadenceBoxes(expert, compares) : [];
    const source = sourceWords(analyst);
    const turns = analyst.tonicizations ?? [];
    const rowsAbove = cadences.length > 0 ? 1 : 0;
    return {
      id: "expert",
      name: "Expert",
      note: compares
        ? `${analystWords(analyst.name)} · marks where harmo's reading ranked first differs`
        : analystWords(analyst.name),
      rows: [
        ...(cadences.length > 0 ? [cadences] : []),
        mergeAdjacent(analyst.labels.map((label) => keyBand(label, turns, source))),
        ...(turns.length > 0 ? [turns.map((turn) => nestedBox(turn, source))] : []),
        analyst.labels.map((label) => numeralBox(label, source)),
        compares
          ? analyst.differences.map((difference) => differenceBox(difference, analyst, document))
          : [],
      ],
      nestedRow: turns.length > 0 ? rowsAbove + 1 : undefined,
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
  return name === "main" ? "main analysis" : `expert ${name}`;
}

/** Names where an analyst's labels come from, to end a hover text. */
function sourceWords(analyst: Analyst): string {
  return analyst.name === "main" ? "in the expert analysis" : `in ${analyst.name}'s analysis`;
}

/** Builds the band under a label, in the key around it where the label lies in a tonicization. */
function keyBand(label: ExpertLabel, turns: ExpertTonicization[], source: string): LaneBox {
  const around = turns.find((turn) => turn.start <= label.start && label.start < turn.end);
  const key = around?.home ?? label.reading.key;
  const words = keyWords(key);
  return {
    start: label.start,
    end: label.end,
    label: key,
    longLabel: words,
    hint: `${words}, ${source}`,
    uncertain: false,
    texture: "plain",
    look: "expert-key",
  };
}

function nestedBox(turn: ExpertTonicization, source: string): LaneBox {
  return {
    start: turn.start,
    end: turn.end,
    label: turnLabel(turn),
    longLabel: turnLongLabel(turn),
    keepsWidth: true,
    hint: expertTurnHint(turn, turn.is_key_area, source),
    uncertain: false,
    texture: "plain",
    look: "expert-nested",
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
