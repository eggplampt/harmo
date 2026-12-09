import type {
  AnalysisDocument,
  Reading,
  Revision,
  RuleFinding,
  Segment,
} from "../analysisDocument";
import { capitalized, listWords } from "./grammar";
import { keyWords } from "./keyWords";
import { cadenceInKeyWords } from "./readingWords";
import { figureWords, noteWords, pitchName, readingName, shareWords } from "./explanationNotes";
import type { Question } from "./explanationQuestions";
import { hasSeventh } from "./explanationQuestions";
import {
  type ExplanationInput,
  type ExplanationSection,
  type Sentence,
  type Source,
  has,
} from "./explanationTypes";

/** What the whole-piece view adds: the document and the span of the reading ranked first at the end. */
export interface Hindsight {
  document: AnalysisDocument;
  segment: Segment;
  place(time: number, measure: string): string;
}

/**
 * Writes what later music did: why the hearing changed, from the rules that part the new hearing from the
 * old, and which questions later music settles, from the cadences that confirm a key. A question no finding
 * settles is said to stay open.
 */
export function hindsightSections(
  input: ExplanationInput,
  questions: Question[],
  hindsight: Hindsight,
): ExplanationSection[] {
  const revisions = hindsight.segment.revisions ?? [];
  const changed = revisions.flatMap((revision, index) =>
    revisionSentences(input, hindsight, revision, index),
  );
  const settled = questions.flatMap((question) => answerSentences(input, question, hindsight));
  return [
    changed.length > 0 ? { title: "Why the hearing changed", sentences: changed } : null,
    settled.length > 0 ? { title: "What later music settles", sentences: settled } : null,
  ].filter((section): section is ExplanationSection => section !== null);
}

/** Writes how one change of hearing came about: what was heard before, where it changed, and the reasons. */
function revisionSentences(
  input: ExplanationInput,
  { place }: Hindsight,
  revision: Revision,
  index: number,
): Sentence[] {
  const at = place(revision.time, revision.measure);
  const whole: Source[] = [{ kind: "revision", revision: index, rule: -1 }];
  const before: Sentence = {
    text: `Just before ${at}, the listener hears this chord as ${readingName(revision.from)}.`,
    sources: whole,
    notes: [],
  };
  const isKey = revision.about.includes("key");
  const returns =
    revision.heard_there.root === revision.to.root &&
    revision.time > (input.offers[input.inspected]?.span?.[1] ?? 0);
  const turn =
    isKey && !revision.about.includes("chord")
      ? keyWords(revision.to.key)
      : readingName(revision.to);
  const turning: Sentence = {
    text: returns
      ? `When the ${noteWords(revision.to.root ?? "")} chord comes back at ${at}, the hearing turns to ${turn}.`
      : `At ${at}, the hearing turns to ${turn}.`,
    sources: whole,
    notes: [],
  };
  const reasons = revision.rules
    .map((share, rule) => ({ share, rule }))
    .sort((a, b) => Math.abs(b.share.amount) - Math.abs(a.share.amount));
  const toward = reasons.flatMap(({ share, rule }) =>
    share.amount > 0 ? reasonSentence(input, revision, share.rule, rule, index, true) : [],
  );
  const still = reasons
    .flatMap(({ share, rule }) =>
      share.amount < 0 ? reasonSentence(input, revision, share.rule, rule, index, false) : [],
    )
    .map((item, order) => (order === 0 ? item : { ...item, text: unstill(item.text) }));
  if (toward.length === 0) return [before, turning];
  const conclusion: Sentence = {
    text: isKey
      ? `So from there the listener hears the passage in ${keyWords(revision.to.key)}.`
      : `So from there the listener hears the chord as ${readingName(revision.to)}.`,
    sources: whole,
    notes: [],
  };
  const kept: Sentence[] = revision.kept_from
    ? [
        {
          text: `The two hearings trade places again before the hearing settles at ${place(revision.kept_from.time, revision.kept_from.measure)}.`,
          sources: whole,
          notes: [],
        },
      ]
    : [];
  return [before, turning, ...toward, ...still, conclusion, ...kept];
}

/** Takes "Still, " off a sentence after the first that weighs against the new hearing. */
function unstill(text: string): string {
  return text.startsWith("Still, ") ? text.charAt(7).toUpperCase() + text.slice(8) : text;
}

/** The measures of some findings, once each, in order: "15 and 17". */
function measuresOf(input: ExplanationInput, findings: RuleFinding[]): string {
  const measures = [...new Set(findings.flatMap((f) => input.measureOf(f.slice ?? -1) ?? []))].sort(
    (a, b) => Number(a) - Number(b),
  );
  return listWords(measures);
}

function mWords(measures: string): string {
  return measures.includes(" and ") ? `mm. ${measures}` : `m. ${measures}`;
}

/**
 * Writes one rule's part in a change of hearing, from what it found in the new hearing and the old,
 * with the rule's principle as the reason. `favoursNew` says which way the rule's share points.
 */
function reasonSentence(
  input: ExplanationInput,
  revision: Revision,
  rule: string,
  index: number,
  at: number,
  favoursNew: boolean,
): Sentence[] {
  const share = revision.rules[index]!;
  const [winner, loser]: [Reading, Reading] = favoursNew
    ? [revision.to, revision.from]
    : [revision.from, revision.to];
  const [won, lost] = favoursNew ? [share.to, share.from] : [share.from, share.to];
  const still = favoursNew ? "" : "Still, ";
  const words = (text: string, about: string): Sentence[] => {
    const stated = input.principle?.(rule, about) ?? input.principle?.(rule, about.split(".")[0]!);
    return [
      {
        text: `${still}${still ? text.charAt(0).toLowerCase() + text.slice(1) : text}`,
        sources: [{ kind: "revision", revision: at, rule: index }],
        notes: [],
        why: stated && { ...stated, rule },
      },
    ];
  };
  if (rule === "function.diatonic_preference") {
    const borrowed = lost.filter((f) => !has(f, "diatonic"));
    if (borrowed.length === 0) return [];
    const where = measuresOf(input, borrowed);
    const roots = [...new Set(borrowed.map((f) => f.values?.chord as string | undefined))];
    const chord = roots.length === 1 && roots[0] ? `${noteWords(roots[0])} chord` : "chord";
    const text =
      borrowed.length > 1
        ? `Heard in ${loser.key}, each ${chord} is a borrowed chord, in ${mWords(where)}.`
        : `Heard in ${loser.key}, the ${chord} in ${mWords(where)} is a borrowed chord.`;
    return words(text, "category.altered");
  }
  if (rule === "key.segment_profile") {
    const outsideOf = (f: RuleFinding) => (f.values?.outside_key as string[] | undefined) ?? [];
    const alsoOutside = new Set(won.flatMap(outsideOf));
    const outside = lost.filter((f) => outsideOf(f).some((note) => !alsoOutside.has(note)));
    if (outside.length === 0) return [];
    const notes = [
      ...new Set(outside.flatMap((f) => outsideOf(f).filter((note) => !alsoOutside.has(note)))),
    ].map(noteWords);
    const verb = notes.length > 1 ? "lie" : "lies";
    return words(
      `The ${listWords(notes)} of ${mWords(measuresOf(input, outside))} ${verb} outside ${keyWords(loser.key)} but ${notes.length > 1 ? "belong" : "belongs"} to ${keyWords(winner.key)}.`,
      "measure_set",
    );
  }
  if (rule === "key.modulation") {
    const change = lost.find((f) => f.kind === "change_of_key");
    if (!change) return [];
    return words(`Hearing ${change.values?.to} means a change of key.`, "change_of_key");
  }
  if (rule === "key.signature") {
    const named = won.find((f) => has(f, "names_key"));
    if (!named) return [];
    return words(`The key signature names ${keyWords(winner.key)}.`, "signature");
  }
  if (rule === "key.unconfirmed_departure") {
    if (won.some((f) => f.kind === "area_confirmed"))
      return words(`A cadence in ${winner.key} confirms it.`, "area_confirmed");
    if (!lost.some((f) => f.kind === "unconfirmed_area")) return [];
    return words(`No cadence in ${loser.key} has confirmed it yet.`, "unconfirmed_area");
  }
  if (rule === "key.context_profile") {
    const latest = won.at(-1);
    if (latest?.values?.best_key !== winner.key) return [];
    return words(
      `The music heard so far, the latest counting most, now fits ${keyWords(winner.key)} best.`,
      "music_so_far",
    );
  }
  if (rule === "chord.seventh_evidence") {
    const seventh = lost.find((f) => f.kind === "seventh" && has(f, "short"));
    if (!seventh || hasSeventh(winner)) return [];
    const notes = seventh.found_notes ?? [];
    const pitch = noteWords(pitchName(notes[0]?.name ?? ""));
    const root = noteWords(loser.root ?? "");
    const portion = shareWords(
      Number(seventh.values?.heard ?? 0),
      Number(seventh.values?.duration ?? 1),
    );
    const struck = has(seventh, "never_struck_with_root")
      ? ` and was never struck together with the ${root}`
      : "";
    return words(
      `Once the chord has ended, its ${pitch} has sounded for ${portion} of it${struck}.`,
      "seventh.short",
    );
  }
  return [];
}

const QUESTION_WORDS: Record<string, (input: ExplanationInput, question: Question) => string> = {
  chord: () => "which chord this is",
  change: () => "where the chord changes",
  bass: () => "which note is the bass",
  seventh: (input, question) => {
    const offer = question.pair.find((o) => hasSeventh(input.offers[o]!.reading));
    const note = input.offers[offer ?? 0]?.findings?.find(
      (f) => f.rule === "chord.seventh_evidence",
    )?.found_notes?.[0];
    return note
      ? `whether the ${noteWords(pitchName(note.name))} is a seventh`
      : "whether the chord has a seventh";
  },
};

/** Says whether later music settles a question, and by what: only a finding that settles it counts. */
function answerSentences(
  input: ExplanationInput,
  question: Question,
  hindsight: Hindsight,
): Sentence[] {
  const { document, segment, place } = hindsight;
  if (question.kind === "key") {
    const key = segment.reading.key;
    const changes = document.key_changes?.top ?? [];
    const index = changes.findLastIndex((change) => change.time <= segment.start + 1e-6);
    const change = changes[index];
    const sentences: Sentence[] = [];
    const keys = question.answers.map((answer) => answer.value);
    if (change?.pivot && change.to === key && keys.includes(change.from))
      sentences.push({
        text: `The change of key is then heard at ${place(change.pivot.time, change.pivot.measure)}, with the ${change.pivot.chord.replace(/M$/, "")} chord there as the pivot: ${figureWords(change.pivot.from_figure)} in ${keyWords(change.from)} and ${figureWords(change.pivot.to_figure)} in ${keyWords(change.to)}.`,
        sources: [{ kind: "keyChange", index }],
        notes: [],
      });
    const cadences = document.cadences.top;
    const confirming = cadences.findIndex(
      (cadence) =>
        cadence.key === key &&
        cadence.time > segment.start &&
        ["PAC", "IAC"].includes(cadence.kind),
    );
    const cadence = cadences[confirming];
    if (cadence)
      sentences.push({
        text: `${capitalized(cadenceInKeyWords(cadence))} at ${place(cadence.time, cadence.measure)} confirms ${keyWords(key)}, which settles the key.`,
        sources: [{ kind: "cadence", index: confirming }],
        notes: [],
      });
    else
      sentences.push({
        text: `No later cadence confirms the key, so the music leaves this question open.`,
        sources: [{ kind: "rank", offer: input.inspected }],
        notes: [],
      });
    return sentences;
  }
  const words = QUESTION_WORDS[question.kind]?.(input, question);
  if (!words) return [];
  const revised = (segment.revisions ?? []).some((r) => r.about.includes("chord"));
  return [
    {
      text: revised
        ? `Nothing later settles ${words}; the hearing that follows favours ${readingName(segment.reading)}, for the reasons above.`
        : `Nothing later in the music settles ${words}: the question stays open.`,
      sources: [{ kind: "rank", offer: input.inspected }],
      notes: [],
    },
  ];
}
