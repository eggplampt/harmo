import type {
  AnalysisDocument,
  HeldSegment,
  KeyChangeReading,
  TonicizationReading,
} from "../analysisDocument";
import { finalTonicizationOf, tonicizationsHeldAt } from "../listening/heldTonicizations";
import { segmentAt } from "../listening/listening";
import type { Selection } from "../selection";
import { turnHint, turnLabel, turnLongLabel, turnRevisedHint } from "../wording/tonicizationWords";
import type { Heard } from "./heard";
import type { LaneBox } from "./lane";

/** A tonicization as the Key lane shows it: a stretch nested in the band of the key around it. */
export interface NestedKey {
  turn: TonicizationReading;
  end: number;
  selection: Selection;
  /** True for one that the listener held at the time and the final reading does not keep. */
  revised: boolean;
}

/**
 * Returns the tonicizations to show: those of the final reading,
 * or for the listener at a moment those of the reading held then,
 * so that a turn toward another key is nested from the moment the listener hears it so.
 */
export function nestedKeysAt(document: AnalysisDocument, heard: Heard): NestedKey[] {
  if (!heard) return finalNestedKeys(document);
  const segments = heard.listening.held[heard.slice] ?? [];
  return tonicizationsHeldAt(document, heard.slice).map(({ tonicization, index }) => {
    const final = finalTonicizationOf(document, tonicization);
    return {
      turn: tonicization,
      end: segmentAt(segments, tonicization.last)?.end ?? tonicization.last,
      selection: final
        ? { kind: "tonicization", tonicization: final.index }
        : { kind: "heldTonicization", tonicization: index },
      revised: !final,
    };
  });
}

function finalNestedKeys(document: AnalysisDocument): NestedKey[] {
  return (document.tonicizations?.top ?? []).map((tonicization, index) => ({
    turn: tonicization,
    end: tonicization.end,
    selection: { kind: "tonicization", tonicization: index },
    revised: false,
  }));
}

/** Builds the box of each tonicization, labelled with the degree it turns toward. */
export function nestedKeyBoxes(nested: NestedKey[]): LaneBox[] {
  return nested.map(({ turn, end, selection, revised }) => ({
    start: turn.start,
    end,
    label: turnLabel(turn),
    longLabel: turnLongLabel(turn),
    keepsWidth: true,
    hint: revised ? turnRevisedHint(turn) : turnHint(turn),
    uncertain: false,
    texture: "plain",
    look: "nested",
    revised: revised || undefined,
    selection,
  }));
}

/**
 * Returns the key that the Key lane's band shows under a segment: the key around a tonicization
 * for a segment that the reading writes in the tonicized key, and otherwise the segment's own key.
 */
export function homeKeyOf(segment: HeldSegment, nested: NestedKey[]): string {
  const around = nested.find(({ turn, end }) => turn.start <= segment.start && segment.start < end);
  return around ? around.turn.home : segment.reading.key;
}

/**
 * Reports whether a key change is the way into or out of a tonicization that the reading writes
 * as a key area. Such a change is not shown as one, since the key around the area stays.
 */
export function isWithinNestedKey(change: KeyChangeReading, nested: NestedKey[]): boolean {
  return nested.some(({ turn, end }) => {
    if (turn.notation !== "brief_key_area") return false;
    const isBetween =
      (change.from === turn.home && change.to === turn.key) ||
      (change.from === turn.key && change.to === turn.home);
    return isBetween && turn.start <= change.time && change.time <= end;
  });
}
