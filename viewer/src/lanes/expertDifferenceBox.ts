import type { AnalysisDocument } from "../analysisDocument";
import type { Analyst, Difference } from "../expertDocument";
import { segmentAt } from "../listening/listening";
import { readingInKey } from "../wording/readingWords";
import type { LaneBox } from "./lane";

/** How a difference is judged: by the measure that counts it, from the most forgiving to none. */
export type DifferenceKind = "equivalent" | "alternative" | "differs";

/**
 * Returns the judgment of a difference. Every difference is a stretch that `full` counts wrong.
 * It is "equivalent" where `full eq` counts it right, "alternative" where the expert's reading is
 * among the final reading's alternatives, and otherwise simply "differs".
 */
export function differenceKind(difference: Difference): DifferenceKind {
  if (difference.credit) return "equivalent";
  return difference.offered ? "alternative" : "differs";
}

/** Builds the mark under an expert label that the final reading does not match. */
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
  const who = analyst.name === "main" ? "The expert" : analyst.name;
  const expert = segmentAt(analyst.labels, difference.start);
  const engine = segmentAt(document.segments, difference.start);
  const theirs = expert ? readingInKey(expert.reading) : "a label";
  const ours = engine ? readingInKey(engine.reading) : "no reading";
  return `${who}: ${theirs}. harmo's final reading: ${ours}.`;
}

/** Says how the measures count a difference. */
function verdict(difference: Difference, kind: DifferenceKind): string {
  const among = "the expert reading is among harmo's alternatives";
  if (kind === "equivalent")
    return (
      `The two are equivalent (${difference.credit}): the full measure counts harmo wrong, full eq counts it right.` +
      (difference.offered ? ` Besides, ${among}.` : "")
    );
  const what = difference.key_differs ? "The key differs" : "The Roman numeral differs";
  const counted = "The full and full eq measures count harmo wrong.";
  return kind === "alternative"
    ? `${what}, but ${among}. ${counted}`
    : `${what}, and the expert reading is not among harmo's alternatives. ${counted}`;
}
