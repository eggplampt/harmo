import type { HeldSegment } from "../analysisDocument";
import { el } from "../dom/element";
import { finalWords } from "../lanes/revisedHint";
import { finalCadenceOf, givenUpAfter } from "../listening/heldCadences";
import { type Listening, sliceAt } from "../listening/listening";
import { revisionOf } from "../listening/revision";
import {
  cadenceArrivalWords,
  cadenceWords,
  isSameReading,
  readingInKey,
} from "../wording/readingWords";
import type { InspectorContext } from "./inspectorContext";
import { chordLine, section } from "./parts";
import { heldRulesSection } from "./rulesSection";

const NO_RULES = "The analysis document lists no rules for this reading.";

/** Builds the inspector for a segment the listener held at a moment and the final reading does not keep. */
export function heldInspector(context: InspectorContext, moment: number, index: number): Node[] {
  const listening = context.listening;
  const held = listening?.held[moment]?.[index];
  if (!listening || !held) return [];
  const revision = revisionOf(context.document, listening, moment, held);
  const from = context.place(sliceStart(listening, revision.heldFrom));
  const until = listening.slices[revision.heldUntil + 1];
  const lasted = until
    ? `from ${from} until ${context.place({ time: until.start, measure: until.measure })}`
    : `from ${from}`;
  return [
    el("h2", "", readingInKey(held.reading)),
    el("p", "insp-place", context.place({ time: held.start, measure: "" })),
    chordLine(held.reading),
    el("p", "insp-status", `Heard at the time, revised later. The listener heard this ${lasted}.`),
    section("What replaced it", [
      el(
        "p",
        "",
        `Later music changed the hearing: the final reading here is ${finalWords(revision.replacedBy)}.`,
      ),
      offeredLink(context, held),
    ]),
    heldRules(context, listening, held),
  ].filter((node): node is HTMLElement => node !== null);
}

/** Builds the rules behind a held segment as the listener held it, where the document gives them. */
function heldRules(
  context: InspectorContext,
  listening: Listening,
  held: HeldSegment,
): HTMLElement {
  if (!held.trace) return section("Rules", [el("p", "insp-note", NO_RULES)]);
  const heardUpTo = context.place(sliceStart(listening, sliceAt(listening, held.end - 1e-9)));
  return heldRulesSection(context.catalog, held.trace, heardUpTo);
}

/** Builds a way to the reading's rules where the final reading's span at the same place offers it. */
function offeredLink(context: InspectorContext, held: HeldSegment): HTMLElement | null {
  const span = context.document.segments.findIndex((segment) => segment.start === held.start);
  const offer = context.document.segments[span]?.offered.joint.findIndex((joint) =>
    isSameReading(joint.reading, held.reading),
  );
  if (offer === undefined || offer < 0) return null;
  const button = el("button", "link", "Open it among the readings offered there, with its rules", {
    type: "button",
  });
  button.addEventListener("click", () => context.select({ kind: "reading", span, offer }));
  return el("p", "", [
    "The same reading was offered for the final reading's span that begins here. ",
    button,
  ]);
}

/** Builds the inspector for a cadence the listener held for a while and the final reading does not keep. */
export function heldCadenceInspector(context: InspectorContext, index: number): Node[] {
  const listening = context.listening;
  const cadence = context.document.cadences.held?.[index];
  if (!listening || !cadence || finalCadenceOf(context.document, cadence)) return [];
  const first = Math.min(...cadence.moments.map(([start]) => start));
  const last = givenUpAfter(cadence, listening.slices.length - 1);
  const until = last === undefined ? undefined : listening.slices[last + 1];
  const lasted = until
    ? ` until ${context.place({ time: until.start, measure: until.measure })}`
    : "";
  const heardFrom = context.place(sliceStart(listening, first));
  return [
    el("h2", "", cadenceWords(cadence)),
    el("p", "insp-place", cadenceArrivalWords(cadence.kind, context.place(cadence))),
    el(
      "p",
      "insp-status",
      `Heard as a cadence at the time, revised later. The listener heard it from ${heardFrom}${lasted}.`,
    ),
    section("What replaced it", [
      el(
        "p",
        "",
        "Later music changed the hearing of these chords: the final reading has no cadence here.",
      ),
    ]),
    section("Rules", [
      el(
        "p",
        "insp-note",
        "The analysis lists what each rule found only for the cadences of the final reading.",
      ),
    ]),
  ];
}

function sliceStart(listening: Listening, slice: number): { time: number; measure: string } {
  const found = listening.slices[slice]!;
  return { time: found.start, measure: found.measure };
}
