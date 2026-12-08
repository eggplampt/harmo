import { drawScore } from "../score/drawScore";
import type { ScoreFile } from "../score/engraveScore";
import { loadVerovio } from "../score/verovio";
import { measureLabelNeeds } from "../view/labelWidths";
import { redraw } from "./drawing";
import type { Viewer } from "./viewer";

/** Draws the score and moves the lanes under its notes; if that fails, the plain time axis stays. */
export async function showScore(
  viewer: Viewer,
  score: ScoreFile,
  verovioUrl: string,
): Promise<void> {
  const { piece, parts, state } = viewer;
  parts.notice.textContent = "Drawing the score…";
  parts.root.classList.add("loading");
  try {
    const toolkit = await loadVerovio(verovioUrl);
    const labelNeeds = measureLabelNeeds(parts.strip.lanesHost, piece.finalLanes);
    state.drawn = drawScore(parts.strip.scoreHost, toolkit, score, { ...piece, labelNeeds });
    state.axis = state.drawn.axis;
    parts.notice.textContent = "";
  } catch (error) {
    console.warn(error);
    parts.strip.scoreHost.replaceChildren();
    parts.notice.textContent =
      "The score could not be drawn, so the analysis is shown on a plain time axis.";
  }
  parts.root.classList.remove("loading");
  redraw(viewer);
}
