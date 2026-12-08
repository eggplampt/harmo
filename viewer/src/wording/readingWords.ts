import type { CadenceName, Reading } from "../analysisDocument";

/** Names a reading in full: "V7/IV in G". */
export function readingInKey(reading: Reading): string {
  return `${reading.figure} in ${reading.key}`;
}

/** Names a reading beside another: the Roman numeral alone in the same key, otherwise "C: V7". */
export function readingBeside(reading: Reading, contextKey: string): string {
  return reading.key === contextKey ? reading.figure : `${reading.key}: ${reading.figure}`;
}

export function isSameReading(a: Reading, b: Reading): boolean {
  return (
    a.key === b.key && a.figure === b.figure && a.chord === b.chord && a.inversion === b.inversion
  );
}

const CADENCE_KINDS: Record<string, string> = {
  PAC: "perfect authentic cadence",
  IAC: "imperfect authentic cadence",
  HC: "half cadence",
  DC: "deceptive cadence",
};

/** Names a cadence briefly: "PAC in G". */
export function cadenceWords(cadence: CadenceName): string {
  return `${cadence.kind} in ${cadence.key}`;
}

/** Spells out a cadence's kind: "perfect authentic cadence". */
export function cadenceKindWords(kind: string): string {
  return CADENCE_KINDS[kind] ?? kind;
}

/** Writes how far a reading lies behind the closest one, as "0.3 behind" or "closest". */
export function gapWords(gap: number): string {
  return gap < 0.05 ? "closest" : `${gap.toFixed(1)} behind`;
}
