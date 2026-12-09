import type { AnalysisDocument } from "../analysisDocument";
import type { Analyst, Difference } from "../expertDocument";
import { segmentAt } from "../listening/listening";
import { creditWords } from "../wording/creditWords";
import { defenseWords } from "../wording/defenseWords";
import { readingInKey } from "../wording/readingWords";
import type { LaneBox } from "./lane";

/** How a difference looks: by its verdict, and for an unexplained one, by whether an acceptable reading is offered. */
export type DifferenceLook = "rewritten" | "defensible" | "unexplained" | "unexplained-offered";

/** Returns the look of a difference's mark. */
export function differenceLook(difference: Difference): DifferenceLook {
  if (difference.verdict === "written differently") return "rewritten";
  if (difference.verdict === "defensible") return "defensible";
  return difference.acceptable_offered ? "unexplained-offered" : "unexplained";
}

const MARKS: Record<Difference["verdict"], string> = {
  "written differently": "≈",
  defensible: "~",
  unexplained: "≠",
};

/** Builds the mark under an expert label that the reading ranked first at the end does not match. */
export function differenceBox(
  difference: Difference,
  analyst: Analyst,
  document: AnalysisDocument,
): LaneBox {
  return {
    start: difference.start,
    end: difference.end,
    label: MARKS[difference.verdict],
    longLabel: `${MARKS[difference.verdict]} ${difference.verdict}`,
    keepsWidth: true,
    hint: [readings(difference, analyst, document), why(difference), offered(difference)].join(" "),
    uncertain: false,
    texture: "plain",
    look: differenceLook(difference),
  };
}

/** Names the two readings that a difference lies between. */
function readings(difference: Difference, analyst: Analyst, document: AnalysisDocument): string {
  const who = analyst.name === "main" ? "The expert" : `Expert ${analyst.name}`;
  const expert = segmentAt(analyst.labels, difference.start);
  const engine = segmentAt(document.segments, difference.start);
  const theirs = expert ? `reads ${readingInKey(expert.reading)}` : "gives a label";
  const ours = engine ? `is ${readingInKey(engine.reading)}` : "gives no reading";
  return `${who} ${theirs}; harmo's reading ranked first ${ours}.`;
}

/** Says which verdict the reading ranked first at the end gets, and why. */
function why(difference: Difference): string {
  if (difference.verdict === "written differently")
    return `It is written differently: ${creditWords(difference.reason)}.`;
  if (difference.verdict === "defensible")
    return `It is defensible: ${defenseWords(difference.reason)}.`;
  return `It is unexplained: ${defenseWords(difference.reason)}.`;
}

/** Says whether a reading that is right, written differently or defensible is among those harmo offers. */
function offered(difference: Difference): string {
  return difference.acceptable_offered
    ? "Among the readings harmo offers here, one is right, written differently or defensible."
    : "None of the readings harmo offers here is right, written differently or defensible.";
}
