import type { AnalysisDocument, JointOffer, RuleFinding } from "../analysisDocument";
import { el } from "../dom/element";
import { explanation } from "../wording/explanation";
import type { Hindsight } from "../wording/explanationHindsight";
import { noteWords } from "../wording/explanationNotes";
import type { ExplanationSection, Sentence, Source } from "../wording/explanationTypes";
import type { InspectorContext } from "./inspectorContext";
import { NOTES_EVENT } from "../mount/noteHighlight";
import { section, signed } from "./parts";
import { ruleDetails, ruleName } from "./ruleDetails";

/**
 * Builds the teacher's explanation of the readings offered for a chord, with a mark after each sentence
 * that leads to the findings it is written from, listed one click away in the developer's view.
 * Returns nothing when the offers carry no findings.
 */
export function explanationView(
  context: InspectorContext,
  offers: JointOffer[],
  inspected: number,
  hindsight?: Omit<Hindsight, "place">,
): HTMLElement[] {
  if (inspected < 0 || !offers[inspected]?.findings) return [];
  const input = {
    offers,
    inspected,
    beatOf: (time: number) => context.beatOf?.(time),
    measureOf: (slice: number) => context.document.slices?.[slice]?.measure,
  };
  const place = (time: number, measure: string) => context.place({ time, measure });
  const sections = explanation(input, hindsight && { ...hindsight, place });
  const marks = new Map<string, number>();
  const sources: Source[][] = [];
  const markOf = (source: Source) => {
    const key = markKey(offers, source);
    if (!marks.has(key)) {
      marks.set(key, marks.size + 1);
      sources.push([]);
    }
    const mark = marks.get(key)!;
    const group = sources[mark - 1]!;
    if (!group.some((other) => JSON.stringify(other) === JSON.stringify(source)))
      group.push(source);
    return mark;
  };
  const developer = el("details", "insp-dev");
  const nodes = sections.map((item) => sectionView(item, markOf, developer));
  developer.append(
    el("summary", "", "Rules and findings behind each sentence (developer's view)"),
    el(
      "ol",
      "insp-dev-rows",
      sources.map((group, index) => sourceRow(context, offers, group, index + 1)),
    ),
  );
  return [...nodes, developer];
}

/**
 * Puts the earlier inspector sections, kept for comparison, under a fold after the explanation,
 * or shows them as before where there is no explanation.
 */
export function withEarlierSections(
  explained: HTMLElement[],
  earlier: HTMLElement[],
): HTMLElement[] {
  if (explained.length === 0) return earlier;
  const fold = el("details", "insp-earlier", [
    el("summary", "", "Earlier inspector sections, for comparison"),
    ...earlier,
  ]);
  return [...explained, fold];
}

function sectionView(
  item: ExplanationSection,
  markOf: (source: Source) => number,
  developer: HTMLDetailsElement,
): HTMLElement {
  const plain = item.sentences.filter((s) => !s.lead);
  const grouped = item.sentences.filter((s) => s.lead);
  const leads = [...new Set(grouped.map((s) => s.lead!))];
  const lists = leads.map((lead) =>
    el("ul", "insp-favours", [
      el("li", "", [
        el("i", "", lead),
        " ",
        ...grouped
          .filter((s) => s.lead === lead)
          .flatMap((s) => [...sentenceNodes(s, markOf, developer), " "]),
      ]),
    ]),
  );
  const beforeLists = plain.filter(
    (s) =>
      item.sentences.indexOf(s) < item.sentences.indexOf(grouped[0] ?? s) || grouped.length === 0,
  );
  const afterLists = plain.filter((s) => !beforeLists.includes(s));
  const paragraph = (sentences: Sentence[]) =>
    sentences.length > 0
      ? el(
          "p",
          "",
          sentences.flatMap((s) => [...sentenceNodes(s, markOf, developer), " "]),
        )
      : null;
  return section(item.title, [
    paragraph(beforeLists),
    ...lists,
    paragraph(afterLists),
    item.table ? tableView(item.table) : null,
  ]);
}

function sentenceNodes(
  item: Sentence,
  markOf: (source: Source) => number,
  developer: HTMLDetailsElement,
): (Node | string)[] {
  const numbers = [...new Set(item.sources.map(markOf))];
  const links = numbers.map((n, i) => {
    const link = el("a", "insp-mark", String(n), { href: `#insp-dev-${n}` });
    link.addEventListener("click", (event) => {
      event.preventDefault();
      developer.open = true;
      const row = developer.querySelector(`[data-mark="${n}"]`);
      row?.scrollIntoView({ block: "nearest" });
      row?.classList.add("insp-dev-flash");
      setTimeout(() => row?.classList.remove("insp-dev-flash"), 1200);
    });
    return i === 0 ? link : el("span", "", [",", link]);
  });
  const text = el(
    "span",
    item.notes.length > 0 ? "insp-sentence has-notes" : "insp-sentence",
    item.text,
  );
  if (item.notes.length > 0) {
    const ask = (notes: Sentence["notes"]) =>
      text.dispatchEvent(new CustomEvent(NOTES_EVENT, { bubbles: true, detail: notes }));
    text.addEventListener("mouseenter", () => ask(item.notes));
    text.addEventListener("mouseleave", () => ask([]));
  }
  return [text, el("sup", "", links)];
}

function tableView(table: NonNullable<ExplanationSection["table"]>): HTMLElement {
  return el("table", "insp-readings", [
    el("tr", "", [el("th", "", ""), ...table.columns.map((c) => el("th", "", c))]),
    ...table.rows.map((row) =>
      el("tr", "", [el("th", "", row.answer), ...row.cells.map((cell) => el("td", "", cell))]),
    ),
  ]);
}

/** Groups the findings of one rule in one reading under one mark. */
function markKey(offers: JointOffer[], source: Source): string {
  if (source.kind !== "finding") return JSON.stringify(source);
  return `${source.offer} ${offers[source.offer]!.findings![source.finding]!.rule}`;
}

/** Describes what a mark leads to: a rule's findings in one reading, a key change, a cadence or a rank history. */
function sourceRow(
  context: InspectorContext,
  offers: JointOffer[],
  group: Source[],
  mark: number,
): HTMLElement {
  const document: AnalysisDocument = context.document;
  const row = (children: (Node | string | null)[]) =>
    el("li", "insp-dev-row", children, { "data-mark": String(mark), id: `insp-dev-${mark}` });
  const source = group[0]!;
  if (source.kind === "finding") {
    const offer = offers[source.offer]!;
    const findings = group.flatMap((s) =>
      s.kind === "finding" ? [offer.findings![s.finding]!] : [],
    );
    const rule = findings[0]!.rule;
    const reading = `${offer.reading.figure} in ${offer.reading.key}`;
    const total = findings.reduce((sum, finding) => sum + finding.weighted, 0);
    return row([
      ruleDetails(context.catalog, rule, [ruleName(rule), ` in ${reading}: ${signed(total)}`]),
      ...findings.map((finding) =>
        el("p", "insp-note", `${finding.kind} · ${findingWords(context, finding)}`),
      ),
    ]);
  }
  if (source.kind === "keyChange") {
    const change = document.key_changes?.top[source.index];
    return row([
      el("b", "", `key change ${change?.from} to ${change?.to}`),
      ...(change?.trace ?? []).map((f) => el("p", "insp-note", `${f.rule}: ${f.found}`)),
    ]);
  }
  if (source.kind === "cadence") {
    const cadence = document.cadences.top[source.index];
    return row([
      el("b", "", `cadence ${cadence?.kind} in ${cadence?.key} at ${cadence?.time}`),
      ...(cadence?.trace ?? []).map((f) => el("p", "insp-note", `${f.rule}: ${f.found}`)),
    ]);
  }
  const offer = offers[source.offer]!;
  const steps = offer.rank_history;
  const left = steps.find((step) => step.left_beam)?.left_beam;
  const last = steps.at(-1);
  return row([
    el("b", "", `rank history of ${offer.reading.figure} in ${offer.reading.key}`),
    el(
      "p",
      "insp-note",
      left
        ? `left the beam at m. ${left.measure} (${left.cause}, last rank ${left.last_rank})`
        : `last rank ${last?.rank ?? "none"}; still kept at the end`,
    ),
  ]);
}

/** Writes a finding's notes, conditions and values compactly. */
function findingWords(context: InspectorContext, finding: RuleFinding): string {
  const notes = (finding.found_notes ?? []).map(
    (note) =>
      `${noteWords(note.name)} ${note.role} (${context.place({ time: note.onset, measure: "" })})`,
  );
  const parts = [
    finding.slice === undefined ? "" : `slice ${finding.slice}`,
    notes.length > 0 ? `notes: ${notes.join("; ")}` : "",
    finding.conditions?.length ? `conditions: ${finding.conditions.join(", ")}` : "",
    finding.values ? `values: ${JSON.stringify(finding.values)}` : "",
    `raw ${finding.raw.toFixed(3)}, weighted ${finding.weighted.toFixed(3)}`,
  ];
  return parts.filter(Boolean).join(" · ");
}
