// The script behind `harmo explain`: reads the analysis document and the span to explain on standard input,
// and prints the teacher's explanation as the whole-piece inspector gives it. With `sources` it adds, after
// each sentence, the rules and the citations it is written from; with `code`, where in the source those
// rules are registered and the search's own decisions that shaped what is offered there.
import type { AnalysisDocument, RuleFinding } from "./analysisDocument";
import { catalogOf } from "./catalog";
import { explanation } from "./wording/explanation";
import { isSameReading } from "./wording/readingWords";
import type { Source } from "./wording/explanationTypes";

interface Decision {
  name: string;
  detail: string;
  code: string;
}

interface Request {
  document: AnalysisDocument;
  segment: number;
  reading: string | null;
  sources: boolean;
  code: boolean;
  decisions: Decision[];
}

function main(request: Request): string[] {
  const { document } = request;
  const segment = document.segments[request.segment]!;
  const offers = segment.offered.joint;
  const named = (offer: (typeof offers)[number]) =>
    [offer.reading.figure, `${offer.reading.figure} in ${offer.reading.key}`].includes(
      request.reading ?? "",
    );
  const inspected = request.reading
    ? offers.findIndex(named)
    : offers.findIndex((offer) => isSameReading(offer.reading, segment.reading));
  if (inspected < 0) return [`No offered reading here is ${request.reading ?? "the one heard"}.`];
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
  const sections = explanation(input, { document, segment, place: (time) => place(time) });
  const reading = offers[inspected]!.reading;
  const lines = [`${reading.figure} in ${reading.key}, ${place(segment.start)}`, ""];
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
    if (source.kind === "memory") return "memory.key_held";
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
