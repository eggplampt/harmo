import type { AnalysisDocument, Rule } from "./analysisDocument";

/** Looks up rules and the full references of their sources by id. */
export interface Catalog {
  rule(id: string): Rule | undefined;
  reference(sourceId: string): string;
}

export function catalogOf(document: AnalysisDocument): Catalog {
  const rules = new Map(document.rules.map((rule) => [rule.id, rule]));
  const references = new Map(document.sources.map((source) => [source.id, source.reference]));
  return {
    rule: (id) => rules.get(id),
    reference: (sourceId) => references.get(sourceId) ?? sourceId,
  };
}
