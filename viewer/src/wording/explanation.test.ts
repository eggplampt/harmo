import { expect, test } from "vitest";
import type { JointOffer } from "../analysisDocument";
import moments from "../testing/explanationMoments.json";
import { sentenceFaults } from "../testing/sentenceFaults";
import { explanation } from "./explanation";
import type { ExplanationInput, Sentence } from "./explanationTypes";

/** The readings offered at three moments, as `harmo analyze --json` wrote them: K. 545/i, m. 15, beat 2,
 * Bach's chorale 3 at m. 3, beat 2, and chorale 7 at m. 37, beat 1. */
interface Moment {
  offers: JointOffer[];
  measureStarts: Record<string, number>;
  sliceMeasures: Record<string, string>;
}
const MOMENTS = moments as unknown as Record<string, Moment>;

function inputFor(moment: Moment, offers = moment.offers, inspected = 0): ExplanationInput {
  const starts = Object.entries(moment.measureStarts).sort((a, b) => a[1] - b[1]);
  return {
    offers,
    inspected,
    beatOf: (time) => {
      const [measure, start] = starts.findLast(([, start]) => start <= time + 1e-6) ?? ["0", 0];
      return { measure, beat: 1 + time - start };
    },
    measureOf: (slice) => moment.sliceMeasures[String(slice)],
  };
}

/**
 * Puts a numbered word for each note name, which the checks for articles and repeated words would otherwise
 * read as a word: "an A major triad". The word begins with a vowel where the letter's name does: A, E and F.
 */
function withNotesMasked(text: string): string {
  let count = 0;
  return text.replace(/\b[A-G][♯♭]?\d?(?=[\s,.;:)/–]|$)/g, (name) => {
    count += 1;
    return `${"AEF".includes(name.charAt(0)) ? "Ex" : "Zed"}${count}`;
  });
}

function sentencesOf(input: ExplanationInput): Sentence[] {
  return explanation(input).flatMap((section) => section.sentences);
}

/** Returns each offer without the findings of one rule. */
function withoutRule(offers: JointOffer[], rule: string): JointOffer[] {
  return offers.map((offer) => ({
    ...offer,
    findings: (offer.findings ?? []).filter((finding) => finding.rule !== rule),
  }));
}

/** Names the rule a sentence's source cites, or the kind of record it cites. */
function citedRule(input: ExplanationInput, sentence: Sentence): string[] {
  return sentence.sources.map((source) =>
    source.kind === "finding"
      ? input.offers[source.offer]!.findings![source.finding]!.rule
      : source.kind,
  );
}

for (const [name, moment] of Object.entries(MOMENTS)) {
  const input = inputFor(moment);

  test(`every sentence about ${name} cites at least one finding`, () => {
    expect(sentencesOf(input).filter((sentence) => sentence.sources.length === 0)).toEqual([]);
  });

  test(`every finding a sentence about ${name} cites is in the document`, () => {
    const cited = sentencesOf(input).flatMap((sentence) => sentence.sources);
    const missing = cited.filter(
      (source) =>
        source.kind === "finding" && !input.offers[source.offer]?.findings?.[source.finding],
    );
    expect(missing).toEqual([]);
  });

  test(`every note a sentence about ${name} names is one a finding names`, () => {
    const found = new Set(
      input.offers.flatMap((offer) =>
        (offer.findings ?? []).flatMap((finding) =>
          (finding.found_notes ?? []).map((note) => `${note.name} ${note.onset}`),
        ),
      ),
    );
    const named = sentencesOf(input).flatMap((sentence) => sentence.notes);
    expect(named.filter((note) => !found.has(`${note.name} ${note.onset}`))).toEqual([]);
  });

  test(`every rule's sentences about ${name} go when its findings are taken away`, () => {
    const rules = new Set(
      input.offers.flatMap((offer) => (offer.findings ?? []).map((f) => f.rule)),
    );
    const kept = [...rules].flatMap((rule) => {
      const only = sentencesOf(input).filter((sentence) =>
        citedRule(input, sentence).every((cited) => cited === rule),
      );
      const after = new Set(
        sentencesOf(inputFor(moment, withoutRule(moment.offers, rule))).map((s) => s.text),
      );
      return only.filter((sentence) => after.has(sentence.text)).map((s) => `${rule}: ${s.text}`);
    });
    expect(kept).toEqual([]);
  });

  test(`the sentences about ${name} are well formed`, () => {
    const faulty = sentencesOf(input).flatMap((sentence) =>
      sentenceFaults(withNotesMasked(sentence.text)).map((fault) => `${fault}: ${sentence.text}`),
    );
    expect(faulty).toEqual([]);
  });
}

test("the explanation of K. 545/i, m. 15 asks whether the C is a seventh and which key the chord is in", () => {
  const titles = explanation(inputFor(MOMENTS.k545!)).map((section) => section.title);
  expect(titles).toEqual([
    "The chord",
    "Is the C a seventh?",
    "C major or G major?",
    "The readings",
  ]);
});

test("the readings of K. 545/i, m. 15 are laid out as the answers to two questions", () => {
  const table = explanation(inputFor(MOMENTS.k545!)).find((section) => section.table)?.table;
  expect(table?.rows.map((row) => row.cells)).toEqual([
    ["V43/V", "V64/V"],
    ["V43", "V64"],
  ]);
});

test("without hindsight an explanation says nothing of how later music answers", () => {
  const titles = explanation(inputFor(MOMENTS.k545!)).map((section) => section.title);
  expect(titles).not.toContain("How the music answers");
});
