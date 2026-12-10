import type { ChordOffer } from "../analysisDocument";
import { el } from "../dom/element";
import { spanOffers } from "../listening/listening";
import { BEAT_FIGURE_MEANING, beatFigureSentence } from "../wording/beatFigureWords";
import { readingInKey } from "../wording/readingWords";
import type { InspectorContext } from "./inspectorContext";
import { offeredSection } from "./offeredSection";
import { chordLine, section } from "./parts";
import { rulesSection } from "./rulesSection";

/**
 * Builds the inspector's sections for a figure heard at the beat: what it is, the reading whose harmony it
 * belongs to, the readings offered beside it, and the rules behind the reading that holds the harmony.
 */
export function beatFigureSections(
  context: InspectorContext,
  figure: ChordOffer,
  place: string,
  offered: HTMLElement,
): Node[] {
  const heard = figure.heard_as ?? figure.held_by;
  const rules = rulesSection(context.catalog, figure.trace);
  rules.querySelector("h3")!.textContent =
    `Rules behind ${readingInKey(figure.held_by)}, which holds this harmony`;
  return [
    el("h2", "", readingInKey(heard)),
    el("p", "insp-place", place),
    chordLine(heard),
    el("p", "insp-status", beatFigureSentence(figure)),
    section("What the figure heard at the beat is", [el("p", "", BEAT_FIGURE_MEANING)]),
    offered,
    rules,
  ].filter((node): node is HTMLElement => node !== null);
}

/** Builds the inspector for the figure heard at the beat among the chords offered for a span of the reading ranked first at the end. */
export function beatInspector(context: InspectorContext, span: number, index: number): Node[] {
  const segment = context.document.segments[span];
  const shown = segment && spanOffers(context.document, segment);
  const figure = shown?.offered.chords?.[index];
  if (!segment || !shown || !figure) return [];
  const offered = offeredSection({
    ...shown,
    top: segment.reading,
    topTag: "ranked first",
    selected: { beat: index },
    choose: (choice) =>
      context.select(
        "beat" in choice
          ? { kind: "beat", span, chord: choice.beat }
          : { kind: "reading", span, offer: choice.offer },
      ),
  });
  const place = context.place({ time: segment.start, measure: segment.measure });
  return beatFigureSections(context, figure, place, offered);
}
