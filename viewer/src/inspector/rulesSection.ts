import type { TraceEntry } from "../analysisDocument";
import type { Catalog } from "../catalog";
import { el } from "../dom/element";
import { type RuleTotal, hasEffect, traceByRule } from "../traceByRule";
import { divergingBar, section, signed } from "./parts";
import { ruleDetails, ruleName } from "./ruleDetails";

const SHOWN_AT_FIRST = 6;

/** Builds the list of rules behind a reading, those that mattered most first. */
export function rulesSection(catalog: Catalog, trace: TraceEntry[]): HTMLElement {
  const totals = traceByRule(trace);
  const effective = totals.filter(hasEffect);
  const largest = Math.abs(effective[0]?.total ?? 1);
  const entries = effective.map((total) => ruleEntry(catalog, total, largest));
  const silent = totals.length - effective.length;
  const note =
    "Each rule's share of this reading's score: for it to the right, against it to the left. Open a rule for its source.";
  return section(
    "Rules behind this Roman-numeral reading",
    [
      ...entries.slice(0, SHOWN_AT_FIRST),
      entries.length > SHOWN_AT_FIRST ? moreRules(entries.slice(SHOWN_AT_FIRST)) : null,
      silent > 0
        ? el("p", "insp-note", `${silent} more rules were consulted and did not move the score.`)
        : null,
    ],
    note,
  );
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
  return el("details", "more", [
    el("summary", "", `${entries.length} more rules with a smaller share`),
    ...entries,
  ]);
}
