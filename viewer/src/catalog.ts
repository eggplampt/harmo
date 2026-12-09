import type { AnalysisDocument, Rule, Source } from "./analysisDocument";

/** A rule's principle in a teacher's words, with a short reference to the page that states it. */
export interface StatedPrinciple {
  text: string;
  /** Such as "Kostka, Payne and Almén, p. 247". */
  reference: string;
}

/** Looks up rules and the full references of their sources by id. */
export interface Catalog {
  rule(id: string): Rule | undefined;
  reference(sourceId: string): string;
  /** The principle a rule states for a kind of finding, as "seventh.short", or for the kind alone. */
  principle(ruleId: string, about: string): StatedPrinciple | undefined;
}

/**
 * What to ask a rule's principle about to have its summary in place of a principle when it states none,
 * as a rule on trial may not yet.
 */
export const SUMMARY_IF_NO_PRINCIPLE = "summary_if_no_principle";

/** Finds the principle a rule states for a finding's kind and condition, or for its kind alone. */
export function principleOf(
  rule: Rule | undefined,
  sources: Source[],
  about: string,
): StatedPrinciple | undefined {
  if (about === SUMMARY_IF_NO_PRINCIPLE) return summaryOf(rule, sources);
  const found = rule?.principles?.find((p) => p.about === about);
  const citation = found && rule?.citations[found.citation];
  if (!found || !citation) return undefined;
  const short = sources.find((source) => source.id === citation.source)?.short ?? citation.source;
  return { text: found.text, reference: `${short}, ${found.pages}` };
}

/** Gives a rule's summary as its principle when it states no principles, with its first source if it has one. */
function summaryOf(rule: Rule | undefined, sources: Source[]): StatedPrinciple | undefined {
  if (!rule || (rule.principles?.length ?? 0) > 0) return undefined;
  const citation = rule.citations[0];
  const short =
    citation && (sources.find((s) => s.id === citation.source)?.short ?? citation.source);
  return { text: rule.summary, reference: short ?? `summary of ${rule.id}` };
}

export function catalogOf(document: AnalysisDocument): Catalog {
  const rules = new Map(document.rules.map((rule) => [rule.id, rule]));
  const references = new Map(document.sources.map((source) => [source.id, source.reference]));
  return {
    rule: (id) => rules.get(id),
    reference: (sourceId) => references.get(sourceId) ?? sourceId,
    principle: (ruleId, about) => principleOf(rules.get(ruleId), document.sources, about),
  };
}
