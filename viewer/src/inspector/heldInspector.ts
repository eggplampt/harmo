import type { HeldSegment, Reading } from "../analysisDocument";
import { el } from "../dom/element";
import type { Heard } from "../lanes/heard";
import { keepsOpen, offersBeside } from "../lanes/numeralStack";
import {
  type Listening,
  type OfferedPlace,
  offeredBy,
  segmentAt,
  sliceAt,
} from "../listening/listening";
import { detailSentence } from "../wording/detailWords";
import { listWords } from "../wording/grammar";
import { isSameReading, readingInKey } from "../wording/readingWords";
import { beatFigureSections } from "./beatFigureInspector";
import type { InspectorContext } from "./inspectorContext";
import { keySection } from "./numeralInspector";
import { type OfferedChoice, offeredSection } from "./offeredSection";
import { chordLine, section } from "./parts";
import { rankSection } from "./rankSection";
import { heldRulesSection, rulesSection } from "./rulesSection";
import { explanationView, withEarlierSections } from "./explanationView";

/** A chord of the reading that the listener holds at the playhead, with what was offered for it by then. */
interface HeldChord {
  heard: NonNullable<Heard>;
  segment: HeldSegment;
  place?: OfferedPlace;
}

/** Finds the chord that the reading held at the playhead begins at a time. */
function heldChordAt(context: InspectorContext, start: number): HeldChord | undefined {
  const heard = context.heard();
  const segment = heard && segmentAt(heard.listening.held[heard.slice] ?? [], start);
  if (!heard || !segment || segment.start !== start) return undefined;
  return { heard, segment, place: offeredBy(heard.listening, heard.slice, start) };
}

/**
 * Builds the inspector for a chord as the listener holds it at the playhead, or for another reading
 * offered for it by then. Everything shown is as it stood when the listener had heard up to the playhead.
 */
export function heldInspector(
  context: InspectorContext,
  start: number,
  offerIndex: number | null,
): Node[] {
  const chord = heldChordAt(context, start);
  const offer = offerIndex === null ? undefined : chord?.place?.offered.joint[offerIndex];
  if (!chord || (offerIndex !== null && !offer)) return [];
  const { heard, segment, place } = chord;
  const reading = offer?.reading ?? segment.reading;
  const history = place?.offered.joint.find((joint) => isSameReading(joint.reading, reading));
  const offers = place?.offered.joint ?? [];
  const inspected =
    offerIndex ?? offers.findIndex((joint) => isSameReading(joint.reading, reading));
  const explained = explanationView(context, offers, inspected);
  const earlier = [
    el("p", "insp-status", offer ? otherSentence(segment.reading) : statusSentence(context, chord)),
    offer?.detail ? el("p", "insp-status", detailSentence(offer.detail)) : null,
    offeredList(context, chord, { offer: offerIndex }),
    !offer && place?.keyStatus?.open ? keySection(context.catalog, place.keyStatus) : null,
    offer
      ? rulesSection(context.catalog, offer.trace)
      : heldRules(context, heard.listening, segment),
    rankSection(history?.rank_history ?? [], place?.measure ?? "", {
      slices: heard.listening.slices,
      until: heard.slice,
    }),
  ].filter((node): node is HTMLElement => node !== null);
  return [
    el("h2", "", readingInKey(reading)),
    el("p", "insp-place", context.place({ time: start, measure: "" })),
    chordLine(reading),
    ...withEarlierSections(explained, earlier),
  ].filter((node): node is HTMLElement => node !== null);
}

/** Builds the inspector for the figure heard at the beat among the chords offered for a held chord. */
export function heldBeatInspector(context: InspectorContext, start: number, index: number): Node[] {
  const chord = heldChordAt(context, start);
  const figure = chord?.place?.offered.chords?.[index];
  if (!chord || !figure) return [];
  const place = context.place({ time: start, measure: "" });
  return beatFigureSections(context, figure, place, offeredList(context, chord, { beat: index }));
}

/** Says how the reading held stands among the readings offered for its chord so far. */
function statusSentence(context: InspectorContext, { segment, place }: HeldChord): string {
  const held = "This is how the listener hears the chord at this point.";
  if (!place) return held;
  const close = offersBeside(place.offered, segment.reading).filter(({ offer }) =>
    keepsOpen(context.document, offer),
  );
  if (close.length === 0) return `${held} No other Roman-numeral reading comes close.`;
  const names = [segment.reading, ...close.map(({ offer }) => offer.reading)].map(readingInKey);
  return `${held} Open to interpretation: the Roman-numeral readings ${listWords(names)} are close.`;
}

function otherSentence(held: Reading): string {
  return `This is one of the other Roman-numeral readings offered here; the listener hears ${readingInKey(held)} at this point.`;
}

/** Lists the readings offered for a held chord, or says that the listener has not heard enough for them yet. */
function offeredList(
  context: InspectorContext,
  { segment, place }: HeldChord,
  selected: OfferedChoice,
): HTMLElement {
  const { lag } = context.document.offer_settings;
  if (!place)
    return section("Roman-numeral readings offered here", [
      el(
        "p",
        "insp-note",
        "The other readings of this chord are listed once the listener has heard a little more of it.",
      ),
    ]);
  const { start } = segment;
  return offeredSection({
    offered: place.offered,
    top: segment.reading,
    topTag: "heard now",
    selected,
    lag,
    choose: (choice) =>
      context.select(
        "beat" in choice
          ? { kind: "heldBeat", start, chord: choice.beat }
          : { kind: "held", start, offer: choice.offer },
      ),
  });
}

/** Builds the rules behind a held segment as the listener held it, where the document gives them. */
function heldRules(
  context: InspectorContext,
  listening: Listening,
  held: HeldSegment,
): HTMLElement {
  const note = "The analysis document lists no rules for this reading.";
  if (!held.trace) return section("Rules", [el("p", "insp-note", note)]);
  const slice = listening.slices[sliceAt(listening, held.end - 1e-9)]!;
  const heardUpTo = context.place({ time: slice.start, measure: slice.measure });
  return heldRulesSection(context.catalog, held.trace, heardUpTo);
}
