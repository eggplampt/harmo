import type { TraceEntry } from "./analysisDocument";

/** The sum of one rule's contributions to a reading. */
export interface RuleTotal {
  rule: string;
  /** Positive where the rule counted for the reading, negative where it counted against it. */
  total: number;
}

/** Sums a trace by rule and sorts the rules by how much each mattered, largest first. */
export function traceByRule(trace: TraceEntry[]): RuleTotal[] {
  const totals = new Map<string, number>();
  for (const entry of trace) {
    totals.set(entry.rule, (totals.get(entry.rule) ?? 0) + entry.weighted);
  }
  return [...totals]
    .map(([rule, total]) => ({ rule, total }))
    .sort((a, b) => Math.abs(b.total) - Math.abs(a.total));
}

const NEGLIGIBLE = 0.005;

/** Reports whether a rule's total is large enough to show. */
export function hasEffect(total: RuleTotal): boolean {
  return Math.abs(total.total) >= NEGLIGIBLE;
}
