import type { KeyStatus, PrunedAlternative, Segment } from "../analysisDocument";
import type { Catalog } from "../catalog";
import { el } from "../dom/element";
import { detailSentence } from "../wording/detailWords";
import { droppedWords } from "../wording/droppedWords";
import { capitalized, countWords } from "../wording/grammar";
import { isSameReading, readingInKey } from "../wording/readingWords";
import { explanationView, withEarlierSections } from "./explanationView";
import { givenUpSummary } from "../wording/countSentences";
import { keyEvidenceNote, keyOpenSentences, keyOpenTitle } from "../wording/rivalryWords";
import { otherReadingSentence, readingStatusSentence } from "../wording/statusSentence";
import type { InspectorContext } from "./inspectorContext";
import { chordLine, divergingBar, section } from "./parts";
import { keyChangeSection } from "./pivotInspector";
import { rankSection } from "./rankSection";
import { ruleDetails, ruleName } from "./ruleDetails";
import { rulesSection } from "./rulesSection";
import { offeredSection } from "./offeredSection";
import { tonicizationSection } from "./tonicizationInspector";
import { readingAtTheTime } from "../lanes/numeralLane";
import { offerLagsOf, spanOffers } from "../listening/listening";

/** Builds the inspector for a Roman-numeral reading of a span: the first-ranked reading's, or another one offered for the span. */
export function numeralInspector(
  context: InspectorContext,
  span: number,
  offerIndex: number | null,
): Node[] {
  const segment = context.document.segments[span]!;
  const shown = spanOffers(context.document, segment);
  const offer = offerIndex === null ? undefined : shown.offered.joint[offerIndex];
  const reading = offer?.reading ?? segment.reading;
  const inspected =
    offerIndex ?? shown.offered.joint.findIndex((joint) => isSameReading(joint.reading, reading));
  const explained = explanationView(context, shown.offered.joint, inspected, {
    document: context.document,
    segment,
  });
  const earlier = [
    el(
      "p",
      "insp-status",
      offer ? otherReadingSentence(segment) : readingStatusSentence(context.document, segment),
    ),
    offer?.detail ? el("p", "insp-status", detailSentence(offer.detail)) : null,
    offer ? null : keyChangeSection(context, span),
    offer ? null : tonicizationSection(context, span),
    offer ? null : atTheTimeSection(context, segment),
    offeredSection({
      ...shown,
      atTheTime: segment.settled && {
        offered: segment.offered,
        lag: offerLagsOf(context.document).atTheTime,
      },
      top: segment.reading,
      topTag: "ranked first",
      selected: { offer: offerIndex },
      choose: (choice) =>
        context.select(
          "beat" in choice
            ? { kind: "beat", span, chord: choice.beat }
            : { kind: "reading", span, offer: choice.offer },
        ),
    }),
    segment.key_status?.open ? keySection(context.catalog, segment.key_status) : null,
    rulesSection(context.catalog, offer?.trace ?? segment.trace),
    rankSection(offer?.rank_history ?? segment.rank_history, segment.measure, {
      slices: context.document.slices,
    }),
    offer ? null : droppedSection(segment.pruned_alternatives),
  ].filter((node): node is HTMLElement => node !== null);
  return [
    el("h2", "", readingInKey(reading)),
    el("p", "insp-place", context.place({ time: segment.start, measure: segment.measure })),
    chordLine(reading),
    ...withEarlierSections(explained, earlier),
  ].filter((node): node is HTMLElement => node !== null);
}

/** Builds the note on a span that the listener heard otherwise at the time: what was heard then, and that later music changed it. */
function atTheTimeSection(context: InspectorContext, segment: Segment): HTMLElement | null {
  const before = readingAtTheTime(segment);
  if (!before) return null;
  const lag = countWords(context.document.offer_settings.lag, "quarter note");
  return section("Heard differently at the time", [
    el(
      "p",
      "",
      `${capitalized(lag)} after this chord began, the listener heard it as ${readingInKey(before)}. Later music changed the hearing: once the whole piece is heard, the reading ranked first is ${readingInKey(segment.reading)}.`,
    ),
  ]);
}

/** Builds the section on a key that is open between two readings, with the rules that favour each. */
export function keySection(catalog: Catalog, status: KeyStatus): HTMLElement | null {
  const rival = status.rival;
  if (!rival) return null;
  const largest = Math.max(...rival.evidence.map((item) => Math.abs(item.amount)), 1e-6);
  const rows = rival.evidence
    .filter((item) => Math.abs(item.amount) >= 0.005)
    .map((item) => {
      const key = item.amount >= 0 ? status.leading_key : rival.key;
      const value = el("span", "value", `${key} ${Math.abs(item.amount).toFixed(2)}`);
      return ruleDetails(catalog, item.rule, [
        ruleName(item.rule),
        divergingBar(item.amount / largest),
        value,
      ]);
    });
  return section(keyOpenTitle(rival.rivalry), [
    el("p", "", keyOpenSentences(status, rival)),
    el("p", "insp-note", keyEvidenceNote(status.leading_key, rival.key)),
    ...rows,
  ]);
}

function droppedSection(alternatives: PrunedAlternative[]): HTMLElement | null {
  if (alternatives.length === 0) return null;
  const items = alternatives.map((alternative) => {
    const left = alternative.rank_history.find((step) => step.left_beam)?.left_beam;
    return el("li", "", [
      el("b", "", readingInKey(alternative.reading)),
      left ? ` ${droppedWords(left)}` : "",
    ]);
  });
  const summary = el("summary", "", givenUpSummary(alternatives.length));
  return section("Other Roman-numeral readings considered", [
    el("details", "more", [summary, el("ul", "dropped", items)]),
  ]);
}
