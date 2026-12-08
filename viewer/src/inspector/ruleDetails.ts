import type { Catalog } from "../catalog";
import { el } from "../dom/element";

/**
 * Builds a rule's entry: a line that is always visible and, folded under it,
 * the rule's summary and its citations with their full references.
 */
export function ruleDetails(
  catalog: Catalog,
  ruleId: string,
  line: (Node | string)[],
): HTMLElement {
  const rule = catalog.rule(ruleId);
  const citations = (rule?.citations ?? []).map((citation) =>
    el("li", "", [
      catalog.reference(citation.source),
      " ",
      el("span", "locator", citation.locator),
    ]),
  );
  return el("details", "rule", [
    el("summary", "", line),
    el("p", "rule-summary", rule?.summary ?? "This rule is not described in the document."),
    citations.length > 0 ? el("ul", "citations", citations) : null,
  ]);
}

/** Builds the visible name of a rule. */
export function ruleName(ruleId: string): HTMLElement {
  return el("code", "rule-id", ruleId);
}
