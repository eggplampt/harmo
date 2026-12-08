import type { Segment, Tonicization, TonicizationReading } from "../analysisDocument";
import { el } from "../dom/element";
import { finalWords } from "../lanes/revisedHint";
import { keyChangeHeldBetween } from "../listening/heldKeyChanges";
import { readingInKey } from "../wording/readingWords";
import {
  MODULATION_DIFFERENCE,
  TONICIZATION_MEANING,
  turnHeardSentence,
  turnHeldSentence,
  turnMemberSentence,
  turnStatusSentence,
  turnTitle,
} from "../wording/tonicizationWords";
import { findingEntry } from "./cadenceInspector";
import type { InspectorContext } from "./inspectorContext";
import { section } from "./parts";

const FINDINGS_NOTE = "Open a rule for what it says and its sources.";

/**
 * Builds the inspector for a tonicization: what one is, how it differs from a modulation,
 * its chords, and which rule found it here.
 */
export function tonicizationInspector(context: InspectorContext, index: number): Node[] {
  const turn = context.document.tonicizations?.top[index];
  if (!turn) return [];
  const heard = turn.heard ? context.place(turn.heard) : undefined;
  const findings = turn.trace.map((finding) => findingEntry(context, finding));
  return [
    el("h2", "", turnTitle(turn)),
    el("p", "insp-place", `From ${startOf(context, turn)} to ${endOf(context, turn)}`),
    el("p", "insp-status", turnStatusSentence(turn)),
    meaningSection(),
    section("Chords", [el("table", "chords", chordRows(context, turn))]),
    section("Why this is a tonicization here", findings, FINDINGS_NOTE),
    section("When the listener heard it", [el("p", "", turnHeardSentence(turn, heard))]),
  ];
}

function startOf(context: InspectorContext, turn: TonicizationReading): string {
  return context.place({ time: turn.start, measure: turn.measure });
}

function endOf(context: InspectorContext, turn: Tonicization): string {
  return context.place({ time: turn.end, measure: "" });
}

function meaningSection(): HTMLElement {
  return section("What a tonicization is", [
    el("p", "", TONICIZATION_MEANING),
    el("p", "", MODULATION_DIFFERENCE),
  ]);
}

/** Builds a row per chord of the stretch: its Roman numeral as the reading writes it, and its place. */
function chordRows(context: InspectorContext, turn: Tonicization): HTMLElement[] {
  const [first, last] = turn.spans;
  return context.document.segments.slice(first, last + 1).map((span, offset) => {
    const open = el("button", "link", readingInKey(span.reading), { type: "button" });
    open.addEventListener("click", () =>
      context.select({ kind: "reading", span: first + offset, offer: null }),
    );
    return el("tr", "", [el("td", "figure", [open]), el("td", "place", placeOf(context, span))]);
  });
}

function placeOf(context: InspectorContext, span: Segment): string {
  return context.place({ time: span.start, measure: span.measure });
}

/** Builds the inspector for a tonicization the listener heard for a while and the final reading does not keep. */
export function heldTonicizationInspector(context: InspectorContext, index: number): Node[] {
  const { listening } = context;
  const turn = context.document.tonicizations?.held[index];
  if (!listening || !turn) return [];
  const [first, last] = keyChangeHeldBetween(turn);
  const placeAfter = (slice: number) => {
    const found = listening.slices[slice]!;
    return context.place({ time: found.start, measure: found.measure });
  };
  const until = listening.slices[last + 1] ? placeAfter(last + 1) : undefined;
  const final = context.document.segments.filter(
    (span) => span.start <= turn.last && span.end > turn.start,
  );
  return [
    el("h2", "", turnTitle(turn)),
    el("p", "insp-place", `From ${startOf(context, turn)}`),
    el("p", "insp-status", turnHeldSentence(placeAfter(first), until)),
    section("What replaced it", [
      el(
        "p",
        "",
        `Later music changed the hearing of the keys here. The final reading has ${finalWords(final)}.`,
      ),
    ]),
    meaningSection(),
  ];
}

/** Builds the note on a span of the final reading that belongs to a tonicization. */
export function tonicizationSection(context: InspectorContext, span: number): HTMLElement | null {
  const turns = context.document.tonicizations?.top ?? [];
  const index = turns.findIndex(({ spans }) => spans[0] <= span && span <= spans[1]);
  const turn = turns[index];
  if (!turn) return null;
  const open = el("button", "link", "Open the tonicization", { type: "button" });
  open.addEventListener("click", () =>
    context.select({ kind: "tonicization", tonicization: index }),
  );
  return section("Tonicization", [el("p", "", [turnMemberSentence(turn), " ", open])]);
}
