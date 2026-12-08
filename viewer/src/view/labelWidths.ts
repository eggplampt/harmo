import { el } from "../dom/element";
import type { Lane, LaneBox } from "../lanes/lane";
import type { LabelNeed } from "../score/labelRoom";
import { BOX_GAP, boxClass } from "./boxView";

/** The lanes whose labels are given room to be read in full: one box per chord, so a label cannot spread. */
const ROOMY_LANES = new Set(["chords", "numerals"]);

/**
 * Measures the room that each label of the chord and Roman-numeral lanes needs to be read in full,
 * by drawing every different label once, out of sight, in the type its box will have.
 * The host must be part of the page, so that the page's styles and fonts apply.
 */
export function measureLabelNeeds(host: HTMLElement, lanes: Lane[]): LabelNeed[] {
  const roomy = lanes.filter((lane) => ROOMY_LANES.has(lane.id));
  const probes = new Map<string, HTMLElement>();
  const rows = roomy.map((lane) => {
    const row = el("div", "lane-row");
    for (const box of lane.rows.flat()) {
      const key = `${lane.id}|${probeKey(box)}`;
      if (!probes.has(key)) probes.set(key, probe(row, box));
    }
    return el("div", `lane lane-${lane.id}`, [row]);
  });
  const stage = el("div", "label-probes", rows, { "aria-hidden": "true" });
  host.append(stage);
  const widths = new Map([...probes].map(([key, element]) => [key, element.offsetWidth]));
  stage.remove();
  return roomy.flatMap((lane) =>
    lane.rows.flat().map((box) => ({
      start: box.start,
      end: box.end,
      width: (widths.get(`${lane.id}|${probeKey(box)}`) ?? 0) + BOX_GAP,
    })),
  );
}

function probeKey(box: LaneBox): string {
  return `${boxClass(box, false)}|${box.label}`;
}

function probe(row: HTMLElement, box: LaneBox): HTMLElement {
  const element = el("div", boxClass(box, false), [el("span", "box-label", box.label)]);
  row.append(element);
  return element;
}
