import type { AnalysisDocument } from "../analysisDocument";
import type { Analyst, Difference } from "../expertDocument";
import { segmentAt } from "../listening/listening";
import { creditWords } from "../wording/creditWords";
import { readingInKey } from "../wording/readingWords";
import type { LaneBox } from "./lane";

/** How a difference is judged: by the measure that counts it, from the most forgiving to none. */
export type DifferenceKind = "equivalent" | "alternative" | "differs";

/**
 * Returns the judgment of a difference. Every difference is a stretch that `full` counts wrong.
 * It is "equivalent" where `full eq` counts it right, "alternative" where the expert's reading is
 * among the first-ranked reading's alternatives, and otherwise simply "differs".
 */
export function differenceKind(difference: Difference): DifferenceKind {
  if (difference.credit) return "equivalent";
  return difference.offered ? "alternative" : "differs";
}

/** Builds the mark under an expert label that the reading ranked first at the end does not match. */
export function differenceBox(
  difference: Difference,
  analyst: Analyst,
  document: AnalysisDocument,
): LaneBox {
  const kind = differenceKind(difference);
  return {
    start: difference.start,
    end: difference.end,
    label: kind === "equivalent" ? "≈" : "≠",
    longLabel: longLabel(difference, kind),
    keepsWidth: true,
    hint: `${readings(difference, analyst, document)} ${verdict(difference, kind)}`,
    uncertain: false,
    texture: "plain",
    look: kind,
  };
}

function longLabel(difference: Difference, kind: DifferenceKind): string {
  if (kind === "equivalent") return "≈ equivalent";
  const what = difference.key_differs ? "≠ key" : "≠ numeral";
  return kind === "alternative" ? `${what}, an alternative` : what;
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

/** Says why a difference counts as it does: what differs, and how the two measures of accuracy count it. */
function verdict(difference: Difference, kind: DifferenceKind): string {
  if (kind === "equivalent")
    return [
      `The two count as equivalent: ${creditWords(difference.credit ?? "")}.`,
      "The strict measure (full) counts harmo wrong here, and the measure that allows such equivalents (full eq) counts it right.",
      ...(difference.offered
        ? ["The expert's reading is also among harmo's close alternatives."]
        : []),
    ].join(" ");
  const what = difference.key_differs ? "The key differs" : "The Roman numeral differs";
  const among =
    kind === "alternative"
      ? "but the expert's reading is among harmo's close alternatives"
      : "and the expert's reading is not among harmo's close alternatives";
  return `${what}, ${among}. Both measures of accuracy (full and full eq) count harmo wrong here.`;
}
