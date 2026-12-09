import type { JointOffer, Reading, RevisionRule } from "../analysisDocument";
import { capitalized, listWords } from "./grammar";
import { readingName } from "./explanationNotes";
import { type Reason, reasonClause } from "./explanationHindsight";
import type { ExplanationInput, ExplanationSection, Sentence } from "./explanationTypes";

/**
 * Why a reading is not offered at a moment: the search held it below the readings offered (`held`), held it
 * for the moment and dropped it before the readings were offered (`dropped`), or never held it (`never_held`).
 * The rules' shares are of the gap between the reading ranked first and this one, positive where a rule
 * favours the first; `to` holds what each found in the first, `from` what it found in this reading.
 */
export interface Unoffered {
  status: "held" | "dropped" | "never_held";
  /** Why a held reading is left out: it lies beyond the offer margin, the list is full, or a filter. */
  left_out_by?: "margin" | "count" | "filter";
  /** For a reading the filter leaves out, the member of its chord that has not sounded yet. */
  unheard?: "root" | "seventh";
  /** The reading as its best holder heard it when it was last held. */
  offer?: JointOffer;
  /** The reading ranked first in the same beam. */
  first?: Reading;
  /** Its place among the readings of that beam, the first being 1. */
  rank?: number;
  gap?: number;
  dropped?: { time: number; measure: string; cause: string; score_gap: number };
  rules: RevisionRule[];
}

/** What the section needs besides the explanation's input. */
export interface UnofferedContext {
  /** The reading asked about, as named on the command line or heard first at the end. */
  name: string;
  margin: number;
  count: number;
  place(time: number, measure: string): string;
  /** A rule's summary, from the catalog. */
  summary(rule: string): string | undefined;
}

/** The most reasons for the reading ranked first that the section gives in its text; the rest are folded. */
const SHOWN_REASONS = 2;

/**
 * Says why a reading is not offered, and which rules put it there, in the words the rest of the explanation
 * uses for a change of hearing.
 */
export function unofferedSection(
  input: ExplanationInput,
  unoffered: Unoffered,
  context: UnofferedContext,
): ExplanationSection {
  const sentences = [
    standingSentence(unoffered, context),
    ...reasonSentences(input, unoffered, context),
  ];
  return { title: "Why this reading is not offered", sentences };
}

/** Says where the reading stood, or where the search let it go. */
function standingSentence(unoffered: Unoffered, context: UnofferedContext): Sentence {
  const said = (text: string): Sentence => ({ text, sources: [], notes: [] });
  const { name, margin, count } = context;
  const first = unoffered.first ? readingName(unoffered.first) : "the reading ranked first";
  const standing = `${ordinal(unoffered.rank ?? 0)} among the readings held, ${gapWords(unoffered.gap ?? 0)} below ${first}`;
  if (unoffered.status === "never_held")
    return said(
      `No interpretation the listener held after this moment hears the chord as ${name}: the search never kept such a reading here.`,
    );
  if (unoffered.status === "dropped") {
    const dropped = unoffered.dropped!;
    return said(
      `The listener held ${name} for this moment until ${context.place(dropped.time, dropped.measure)}, where it fell ${gapWords(dropped.score_gap)} below the best interpretation and was dropped: ${CAUSE_WORDS[dropped.cause] ?? dropped.cause}. Just before, it stood ${standing}.`,
    );
  }
  const why =
    unoffered.left_out_by === "margin"
      ? `Only readings within ${margin} of the first are offered.`
      : unoffered.left_out_by === "count"
        ? `It lies within ${margin} of the first, but the ${count} places of the list are taken by readings ranked above it.`
        : unoffered.unheard === "root"
          ? `It lies within ${margin} of the first, but it names a seventh chord whose root has not sounded yet, and such a reading is left out.`
          : `It lies within ${margin} of the first, but it names a seventh chord whose seventh has not sounded yet, and such a reading is left out.`;
  return said(`Heard as ${name}, the chord stands ${standing}. ${why}`);
}

const CAUSE_WORDS: Record<string, string> = {
  beam_margin: "the search keeps only interpretations within reach of the best",
  beam_width: "the search keeps only so many interpretations, and enough others scored better",
  chord_hypothesis_width:
    "the search keeps only so many ways of hearing the chords, and enough others scored better",
};

/**
 * Gives the rules that put the reading below the first, strongest first, then those on its side once,
 * each as a clause in the words of a change of hearing where the rule's findings allow, else by its summary.
 */
function reasonSentences(
  input: ExplanationInput,
  unoffered: Unoffered,
  context: UnofferedContext,
): Sentence[] {
  const offer = unoffered.offer;
  if (!offer || !unoffered.first) return [];
  const contest = { rules: unoffered.rules, to: unoffered.first, from: offer.reading };
  const reasons: Reason[] = unoffered.rules.map((share, index) => {
    const source = { kind: "unoffered" as const, rule: index };
    const [found] = reasonClause(input, contest, index, source, share.amount > 0);
    const side = share.amount > 0 ? readingName(contest.to) : readingName(contest.from);
    const clause = found?.clause ?? summaryClause(share.rule, side, context);
    return { clause, rule: share.rule, about: found?.about ?? "", source, amount: share.amount };
  });
  const toward = reasons.filter((r) => r.amount > 0);
  const against = reasons.filter((r) => r.amount < 0);
  const sentence = (reason: Reason, more: boolean): Sentence => {
    const item: Sentence = {
      text: `${capitalized(reason.clause)} (by ${gapWords(Math.abs(reason.amount))}).`,
      sources: [reason.source],
      notes: [],
      ...(more ? { more } : {}),
    };
    const stated = reason.about
      ? (input.principle?.(reason.rule, reason.about) ??
        input.principle?.(reason.rule, reason.about.split(".")[0]!))
      : undefined;
    return stated ? { ...item, why: { ...stated, rule: reason.rule } } : item;
  };
  const shown = toward.slice(0, SHOWN_REASONS).map((reason) => sentence(reason, false));
  const sides = against.slice(0, SHOWN_REASONS);
  const concession: Sentence[] =
    sides.length > 0
      ? [
          {
            text: `On its side, ${listWords(sides.map((r) => `${r.clause} (by ${gapWords(-r.amount)})`))}.`,
            sources: sides.map((r) => r.source),
            notes: [],
          },
        ]
      : [];
  const further = [...toward.slice(SHOWN_REASONS), ...against.slice(SHOWN_REASONS)];
  return [...shown, ...concession, ...further.map((reason) => sentence(reason, true))];
}

/** A rule's part as a clause from its summary's first sentence, for rules whose findings are not worded. */
function summaryClause(rule: string, side: string, context: UnofferedContext): string {
  const summary = context
    .summary(rule)
    ?.split(/(?<=\.)\s/)[0]
    ?.replace(/\.$/, "");
  const what = summary ? `the rule “${summary}”` : `the rule ${rule}`;
  return `${what} favours ${side}`;
}

function gapWords(gap: number): string {
  return gap.toFixed(2);
}

function ordinal(rank: number): string {
  const words = [
    "",
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
  ];
  const teen = rank % 100 >= 11 && rank % 100 <= 13;
  const suffix = teen ? "th" : (["th", "st", "nd", "rd"][rank % 10] ?? "th");
  return words[rank] ?? `${rank}${suffix}`;
}
