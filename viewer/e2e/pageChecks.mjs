// Checks that run inside a page written by `harmo view`. Each returns plain data for the report.

/** The words of the engine's workings that the main view must not show. */
export const ENGINE_TERMS = /\b(beam|hypothes[ie]s|slices?|shortfall|pruned|offer(s|ed)?)\b/i;

/** Returns the engine terms found in the main view's text and hover texts. */
export function findEngineTerms(page) {
  return page.evaluate((source) => {
    const pattern = new RegExp(source, "i");
    const main = [...document.querySelectorAll(".top-bar, .strip-column")];
    const texts = main.flatMap((root) => [
      root.textContent,
      ...[...root.querySelectorAll("[title]")].map((element) => element.title),
      ...[...root.querySelectorAll("[aria-label]")].map((element) =>
        element.getAttribute("aria-label"),
      ),
    ]);
    return texts.filter((text) => pattern.test(text)).map((text) => text.slice(0, 80));
  }, ENGINE_TERMS.source);
}

/**
 * Measures how far each label starts from the notes that begin at its time.
 * The notes' times come straight from the engraver and their positions from the drawn page,
 * so this does not rely on the viewer's own mapping from time to position.
 * It also compares each span's measure number with the number of the drawn measure it lies under.
 */
export function measureAlignment(page) {
  return page.evaluate(() => {
    const drawn = window.harmoViewer.drawnScore();
    const analysis = JSON.parse(document.getElementById("harmo-analysis").textContent);
    const host = document.querySelector(".score-host");
    const noteLefts = new Map();
    for (const entry of drawn.engraved.timemap) {
      const lefts = (entry.on ?? []).map((id) => {
        const note = host.querySelector(`#${CSS.escape(id)}`);
        return (note.querySelector(".notehead") ?? note).getBoundingClientRect().left;
      });
      if (lefts.length > 0) noteLefts.set(entry.qstamp, lefts);
    }
    const measures = [...host.querySelectorAll(".measure")].map((measure) => {
      const staff = measure.querySelector(".staff").getBoundingClientRect();
      return {
        left: staff.left,
        right: staff.right,
        number: drawn.engraved.measureNumbers.get(measure.id),
      };
    });
    const deviation = (left, time) => {
      const lefts = noteLefts.get(time);
      return lefts ? Math.min(...lefts.map((noteLeft) => Math.abs(noteLeft - left))) : null;
    };
    const measureUnder = (left) =>
      measures.find((m) => m.left - 1 <= left + 4 && left + 4 < m.right)?.number;
    const spans = [...document.querySelectorAll(".lane-reading .box")].map((box, index) => {
      const left = box.getBoundingClientRect().left;
      const segment = analysis.segments[index];
      return {
        time: segment.start,
        measure: segment.measure,
        drawnMeasure: measureUnder(left),
        deviation: deviation(left, segment.start),
      };
    });
    const marks = (lane) =>
      [...document.querySelectorAll(`.lane-${lane} .box-mark`)].map((mark) => {
        const time = Number(mark.dataset.time);
        return { time, deviation: deviation(mark.getBoundingClientRect().left, time) };
      });
    return {
      spans,
      cadences: marks("cadences"),
      phrases: marks("phrases"),
      measures: measures.length,
    };
  });
}

/** Moves through the labels with the keyboard and reports what was selected. */
export async function useKeyboard(page) {
  await page.focus(".strip");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  const second = await page.evaluate(() => ({
    selected: document.querySelector(".lane-reading .box.selected")?.dataset.start,
    expected: document.querySelectorAll(".lane-reading .box")[1]?.dataset.start,
    focused: document.activeElement?.classList.contains("selected") ?? false,
    inspectorOpen: !document.querySelector(".inspector").hidden,
  }));
  await page.keyboard.press("Escape");
  const closed = await page.evaluate(() => document.querySelector(".inspector").hidden);
  return { ...second, closedByEscape: closed };
}
