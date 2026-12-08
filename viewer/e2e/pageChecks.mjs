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
    const spans = [...document.querySelectorAll(".lane-numerals .lane-row:first-child .box")].map(
      (box, index) => {
        const left = box.getBoundingClientRect().left;
        const segment = analysis.segments[index];
        return {
          time: segment.start,
          measure: segment.measure,
          drawnMeasure: measureUnder(left),
          deviation: deviation(left, segment.start),
        };
      },
    );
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

/** Moves the playhead and then the selection with the keyboard, and reports what happened. */
export async function useKeyboard(page) {
  const readout = () =>
    page.evaluate(() => document.querySelector(".transport-readout")?.textContent ?? null);
  await page.focus(".strip");
  await page.keyboard.press("Home");
  const atStart = await readout();
  await page.keyboard.press("ArrowRight");
  const afterStep = await readout();
  await page.keyboard.press("Enter");
  const afterEnter = await page.evaluate(() => ({
    selected: document.querySelector(".lane-numerals .box.selected") !== null,
    focused: document.activeElement?.classList.contains("selected") ?? false,
    inspectorOpen: !document.querySelector(".inspector").hidden,
  }));
  await page.keyboard.press("Escape");
  const closedByEscape = await page.evaluate(() => document.querySelector(".inspector").hidden);
  await page.keyboard.press("End");
  const atEnd = (await readout()) === "the end";
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowLeft");
  const movedBetweenLabels = await page.evaluate(() => {
    const boxes = [...document.querySelectorAll(".lane-numerals .lane-row:first-child .box")];
    return boxes.length < 2 || boxes.at(-2).classList.contains("selected");
  });
  await page.keyboard.press("Escape");
  return {
    ...afterEnter,
    closedByEscape,
    playheadMoved: atStart !== afterStep,
    atEnd,
    movedBetweenLabels,
  };
}

/** Lists what the lanes show, box by box. */
export function readLanes(page) {
  return page.evaluate(() =>
    [...document.querySelectorAll(".lane .lane-row")].flatMap((row, index) =>
      row.hidden
        ? []
        : [...row.querySelectorAll(".box")]
            .map((box) =>
              [
                index,
                box.dataset.start,
                box.dataset.end,
                box.textContent,
                box.className.replace(/ ?(selected|box-flash)/g, ""),
              ].join("|"),
            )
            .sort(),
    ),
  );
}

/** Describes the boxes of the first row of the readings lane that sound within a stretch of time. */
export function readingsBetween(page, from, to) {
  return page.evaluate(
    ([start, end]) =>
      [...document.querySelectorAll(".lane-numerals .lane-row:first-child .box")]
        .filter((box) => Number(box.dataset.end) > start && Number(box.dataset.start) < end)
        .map((box) => `${box.dataset.start}-${box.dataset.end}: ${box.title}`),
    [from, to],
  );
}

/** Steps the playhead from the start of the piece and returns the time each step took, redrawing included. */
export function timeSteps(page, steps) {
  return page.evaluate((count) => {
    const viewer = window.harmoViewer;
    viewer.setPlayhead(0);
    const times = [];
    let position = 0;
    for (let step = 0; step < count; step += 1) {
      const started = performance.now();
      const next = viewer.stepPlayhead(1);
      document.querySelector(".strip").getBoundingClientRect();
      times.push(performance.now() - started);
      if (next === position) break;
      position = next;
    }
    return times;
  }, steps);
}

/**
 * Steps the playhead from the start until a label replaces an earlier hearing,
 * and reports whether that label's flash is running. Returns null when the piece has no such step.
 */
export function flashOnStep(page) {
  return page.evaluate(() => {
    const viewer = window.harmoViewer;
    viewer.setPlayhead(0);
    let position = 0;
    for (;;) {
      const next = viewer.stepPlayhead(1);
      const flashing = [...document.querySelectorAll(".box-flash")];
      if (flashing.length > 0) {
        return flashing.some(
          (box) => getComputedStyle(box).animationName !== "none" && box.getAnimations().length > 0,
        );
      }
      if (next === position) return null;
      position = next;
    }
  });
}
