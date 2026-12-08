import type { PhraseEnding } from "../analysisDocument";
import { cadenceWords } from "./readingWords";

/** Names what favours a phrase ending: its cadence, a fermata, a gap, the end of the piece, or the phrases' shape. */
export function phraseFavourWords(ending: PhraseEnding): string {
  const favours = ending.trace.flatMap((finding) =>
    favourOf(ending, finding.rule, finding.score ?? 0),
  );
  return favours.length > 0 ? favours.join(", ") : "length and parallelism";
}

function favourOf(ending: PhraseEnding, rule: string, score: number): string[] {
  if (rule === "phrase.cadence") return ending.cadence ? [cadenceWords(ending.cadence)] : [];
  if (rule === "phrase.fermata") return ["fermata"];
  if (rule === "phrase.gap") return score > 0 ? ["gap"] : [];
  if (rule === "phrase.piece_end") return ["end of piece"];
  return [];
}
