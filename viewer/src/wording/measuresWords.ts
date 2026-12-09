import { listWords } from "./grammar";

/**
 * Names a set of measures as a musician would: "m. 5", "mm. 5 and 6", "mm. 5–8", "mm. 3, 5 and 7–9".
 * Each measure is named once, in order; three or more in a row are written as a range.
 */
export function measuresWords(measures: string[]): string {
  const distinct = [...new Set(measures)].sort(byNumber);
  const runs = runsOf(distinct).flatMap((run) =>
    run.length > 2 ? [`${run[0]}–${run.at(-1)}`] : run,
  );
  const several = distinct.length > 1;
  return `${several ? "mm." : "m."} ${listWords(runs)}`;
}

function byNumber(a: string, b: string): number {
  return parseFloat(a) - parseFloat(b) || a.localeCompare(b);
}

/** Splits measures in order into runs of consecutive numbers. */
function runsOf(measures: string[]): string[][] {
  const runs: string[][] = [];
  for (const measure of measures) {
    const run = runs.at(-1);
    const follows = run && /^\d+$/.test(measure) && Number(run.at(-1)) + 1 === Number(measure);
    if (follows) run.push(measure);
    else runs.push([measure]);
  }
  return runs;
}

/** Names the measures from one to another: "m. 5", "mm. 5 and 6", "mm. 5–9". */
export function measureRangeWords(first: string, last: string): string {
  const isRange = /^\d+$/.test(first) && /^\d+$/.test(last) && Number(last) > Number(first) + 1;
  return isRange ? `mm. ${first}–${last}` : measuresWords([first, last]);
}
