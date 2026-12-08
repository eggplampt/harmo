import type { TraceEntry } from "../analysisDocument";
import type { Catalog } from "../catalog";
import { el } from "../dom/element";
import { type RuleTotal, hasEffect, traceByRule } from "../traceByRule";
import { moreRulesWords, silentRulesSentence } from "../wording/countSentences";
import { heldRulesNote } from "../wording/droppedWords";
import { divergingBar, section, signed } from "./parts";
import { ruleDetails, ruleName } from "./ruleDetails";

const SHOWN_AT_FIRST = 6;
const TITLE = "Rules behind this Roman-numeral reading";

/** Builds the list of rules behind a reading, those that mattered most first. */
export function rulesSection(catalog: Catalog, trace: TraceEntry[]): HTMLElement {
  const totals = traceByRule(trace);
  const silent = totals.length - totals.filter(hasEffect).length;
  const note =
    "Each rule's share of this reading's score: for it to the right, against it to the left. Open a rule for its source.";
  const footer = silent > 0 ? el("p", "insp-note", silentRulesSentence(silent)) : null;
  return section(TITLE, [...ruleEntries(catalog, totals), footer], note);
}

/**
 * Builds the list of rules behind a reading that the listener held and later gave up,
 * as the reading stood once the listener had heard up to a place.
 * The document leaves out the rules that did not move such a reading's score, so none are counted here.
 */
export function heldRulesSection(
  catalog: Catalog,
  trace: TraceEntry[],
  heardUpTo: string,
): HTMLElement {
  return section(TITLE, ruleEntries(catalog, traceByRule(trace)), heldRulesNote(heardUpTo));
}

/** Builds the entries of the rules that moved the score, the first few shown and the rest folded away. */
function ruleEntries(catalog: Catalog, totals: RuleTotal[]): (HTMLElement | null)[] {
  const effective = totals.filter(hasEffect);
  const largest = Math.abs(effective[0]?.total ?? 1);
  const entries = effective.map((total) => ruleEntry(catalog, total, largest));
  return [
    ...entries.slice(0, SHOWN_AT_FIRST),
    entries.length > SHOWN_AT_FIRST ? moreRules(entries.slice(SHOWN_AT_FIRST)) : null,
  ];
}

function ruleEntry(catalog: Catalog, total: RuleTotal, largest: number): HTMLElement {
  const value = el("span", "value", signed(total.total));
  return ruleDetails(catalog, total.rule, [
    ruleName(total.rule),
    divergingBar(total.total / largest),
    value,
  ]);
}

function moreRules(entries: HTMLElement[]): HTMLElement {
  return el("details", "more", [el("summary", "", moreRulesWords(entries.length)), ...entries]);
}
