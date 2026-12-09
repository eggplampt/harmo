// The script behind `harmo explain`: reads the analysis document, the moment to explain with the readings
// offered there, and, for a reading not offered, why not, on standard input, and prints the teacher's
// explanation as the whole-piece inspector gives it. With `sources` it adds, after
// each sentence, the rules and the citations it is written from; with `code`, where in the source those
// rules are registered and the search's own decisions that shaped what is offered there.
import type { AnalysisDocument, JointOffer, Revision, RuleFinding } from "./analysisDocument";
import { catalogOf } from "./catalog";
import { explanation } from "./wording/explanation";
import { isSameReading } from "./wording/readingWords";
import type { ExplanationSection, Source } from "./wording/explanationTypes";
import { type Unoffered, unofferedSection } from "./wording/explanationUnoffered";

interface Decision {
  name: string;
  detail: string;
  code: string;
}

/** The moment explained: the slice that holds it, the readings offered for it and how its hearing changed later. */
interface Moment {
  slice: number;
  time: number;
  offered: { joint: JointOffer[] };
  revisions: Revision[];
}

interface Request {
  document: AnalysisDocument;
  /** The span ranked first at the end that holds the moment. */
  segment: number;
  moment: Moment;
  reading: string | null;
  /** Why the reading asked about is not offered at the moment, when it is not. */
  unoffered: Unoffered | null;
  sources: boolean;
  code: boolean;
  decisions: Decision[];
}

function main(request: Request): string[] {
  const { document, moment, unoffered } = request;
  const segment = { ...document.segments[request.segment]!, revisions: moment.revisions };
  const offered = moment.offered.joint;
  const offers = unoffered?.offer ? [...offered, unoffered.offer] : offered;
  const named = (offer: (typeof offers)[number]) =>
    [offer.reading.figure, `${offer.reading.figure} in ${offer.reading.key}`].includes(
      request.reading ?? "",
    );
  const inspected = unoffered
    ? offers.length - (unoffered.offer ? 1 : 0)
    : request.reading
      ? offers.findIndex(named)
      : offers.findIndex((offer) => isSameReading(offer.reading, segment.reading));
  const starts = (document.slices ?? []).map((slice) => slice);
  const measures = new Map<string, number>();
  for (const slice of starts)
    if (!measures.has(slice.measure)) measures.set(slice.measure, slice.start);
  const ordered = [...measures.entries()].sort((a, b) => a[1] - b[1]);
  const beatOf = (time: number) => {
    const found = ordered.findLast(([, start]) => start <= time + 1e-6);
    return found && { measure: found[0], beat: 1 + time - found[1] };
  };
  const place = (time: number) => {
    const at = beatOf(time);
    return at ? `m. ${at.measure}, beat ${Math.round(at.beat * 100) / 100}` : String(time);
  };
  const catalog = catalogOf(document);
  const input = {
    offers,
    inspected,
    beatOf,
    measureOf: (slice: number) => document.slices?.[slice]?.measure,
    timeOf: (slice: number) => document.slices?.[slice]?.start,
    principle: (rule: string, about: string) => catalog.principle(rule, about),
  };
  const name = request.reading ?? `${segment.reading.figure} in ${segment.reading.key}`;
  const why =
    unoffered &&
    unofferedSection(input, unoffered, {
      name,
      margin: document.offer_settings.margin,
      count: document.offer_settings.count,
      place: (time) => place(time),
      summary: (rule) => catalog.rule(rule)?.summary,
    });
  const explained = offers[inspected]
    ? explanation(input, { document, segment, place: (time) => place(time) })
    : [offeredSection(offered)];
  const sections: ExplanationSection[] = why ? [why, ...explained] : explained;
  const heading = unoffered
    ? `${name} (not offered here)`
    : `${offers[inspected]!.reading.figure} in ${offers[inspected]!.reading.key}`;
  const lines = [`${heading}, ${place(moment.time)}`, ""];
  const stated = new Set<string>();
  const ruleOf = (source: Source): string | undefined => {
    if (source.kind === "finding") {
      const offer = offers[source.offer]!;
      const findings: RuleFinding[] =
        source.following === undefined
          ? offer.findings!
          : offer.following![source.following]!.findings;
      return findings[source.finding]?.rule;
    }
    if (source.kind === "revision")
      return segment.revisions?.[source.revision]?.rules[source.rule]?.rule;
    if (source.kind === "unoffered") return unoffered?.rules[source.rule]?.rule;
    if (source.kind === "memory") return source.memory;
    return undefined;
  };
  for (const section of sections) {
    lines.push(section.title.toUpperCase());
    const main = section.sentences.filter((sentence) => !sentence.more);
    const more = section.sentences.filter((sentence) => sentence.more);
    for (const sentence of [...main, ...more]) {
      if (sentence === more[0]) lines.push("More reasons:");
      const why =
        sentence.why && !stated.has(sentence.why.text)
          ? ` ${sentence.why.text.replace(/\.$/, "")} (${sentence.why.reference}).`
          : "";
      if (sentence.why) stated.add(sentence.why.text);
      lines.push(`${sentence.more ? "  - " : ""}${sentence.text}${why}`);
      if (!request.sources && !request.code) continue;
      const rules = [...new Set(sentence.sources.flatMap((source) => ruleOf(source) ?? []))];
      const records = [...new Set(sentence.sources.filter((s) => !ruleOf(s)).map((s) => s.kind))];
      for (const id of rules) {
        const rule = document.rules.find((r) => r.id === id);
        const cited = request.sources
          ? ` · ${(rule?.citations ?? []).map((c) => `${c.source} ${c.locator}`).join("; ")}`
          : "";
        const code = request.code && rule?.location ? ` · ${rule.location}` : "";
        lines.push(`    ${id}${cited}${code}`);
      }
      for (const kind of records) lines.push(`    (${kind} record of the document)`);
    }
    if (section.table) {
      lines.push(`  | ${section.table.columns.join(" | ")}`);
      for (const row of section.table.rows)
        lines.push(`  ${row.answer} | ${row.cells.join(" | ")}`);
    }
    lines.push("");
  }
  if (request.code) {
    lines.push("SEARCH DECISIONS");
    for (const decision of request.decisions)
      lines.push(`${decision.name}: ${decision.detail} · ${decision.code}`);
  }
  return lines;
}

/** Lists the readings offered, for a moment whose asked-for reading the search never held. */
function offeredSection(offered: JointOffer[]): ExplanationSection {
  const names = offered.map((offer) => `${offer.reading.figure} in ${offer.reading.key}`);
  const text =
    names.length > 0
      ? `The readings offered here are ${names.join(", ")}.`
      : "No reading is offered here.";
  return { title: "The readings offered", sentences: [{ text, sources: [], notes: [] }] };
}

/** The parts of Node's standard input that the script reads. */
interface Stdin {
  setEncoding(encoding: string): void;
  on(event: "data", listener: (chunk: string) => void): void;
  on(event: "end", listener: () => void): void;
}
const stdin = (globalThis as unknown as { process: { stdin: Stdin } }).process.stdin;
let input = "";
stdin.setEncoding("utf8");
stdin.on("data", (chunk) => (input += chunk));
stdin.on("end", () => {
  console.log(main(JSON.parse(input) as Request).join("\n"));
});
