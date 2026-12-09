import type { Analyst, Difference } from "../expertDocument";
import { segmentAt } from "../listening/listening";
import { creditWords } from "../wording/creditWords";
import { defenseWords } from "../wording/defenseWords";
import { readingInKey } from "../wording/readingWords";
import type { LaneBox } from "./lane";

/** How a difference looks, by its verdict. */
export type DifferenceLook = "rewritten" | "defensible" | "unexplained";

const LOOKS: Record<Difference["verdict"], DifferenceLook> = {
  "written differently": "rewritten",
  defensible: "defensible",
  unexplained: "unexplained",
};

const MARKS: Record<Difference["verdict"], string> = {
  "written differently": "≈",
  defensible: "~",
  unexplained: "≠",
};

const RANKS = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"];

/** Builds the mark under an expert label that none of the readings harmo offers matches. */
export function differenceBox(difference: Difference, analyst: Analyst): LaneBox {
  return {
    start: difference.start,
    end: difference.end,
    label: MARKS[difference.verdict],
    longLabel: `${MARKS[difference.verdict]} ${difference.verdict}`,
    keepsWidth: true,
    hint: `${readings(difference, analyst)} ${why(difference)}`,
    uncertain: false,
    texture: "plain",
    look: LOOKS[difference.verdict],
  };
}

/** Names the expert's reading and the best of the readings harmo offers. */
function readings(difference: Difference, analyst: Analyst): string {
  const who = analyst.name === "main" ? "The expert" : `Expert ${analyst.name}`;
  const expert = segmentAt(analyst.labels, difference.start);
  const theirs = expert ? `${who} reads ${readingInKey(expert.reading)}` : `${who} gives a label`;
  const offered = difference.offered;
  if (!offered) return `${theirs}.`;
  const rank = RANKS[offered.rank] ?? `number ${offered.rank + 1}`;
  return `${theirs}; the best of the readings harmo offers two bars on is ${readingInKey(offered.reading)}, the one it ranks ${rank}.`;
}

/** Says which verdict the best reading offered gets, and why. */
function why(difference: Difference): string {
  if (difference.verdict === "written differently")
    return `It is written differently: ${creditWords(difference.reason)}.`;
  if (difference.verdict === "defensible")
    return `It is defensible: ${defenseWords(difference.reason)}.`;
  return `It is unexplained: ${defenseWords(difference.reason)}.`;
}
