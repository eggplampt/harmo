// Takes screenshots of viewer pages at given places, with each analyst's labels in a lane of their own:
//   node e2e/expertShots.mjs PLACES.json PAGES_DIR OUT_DIR
// PLACES.json lists {name, piece, time, moment?}, as tools/inspection/places.json does:
//   time    the place, in quarter notes from the start of the piece; the view is centred on it
//   moment  a time for a second screenshot with the playhead there, showing what the listener held
// For each place it writes NAME-final.png, the reading ranked first at the end with the inspector open on the span
// at the place, and NAME-moment.png when a moment is given.
// PAGES_DIR holds PIECE.html and PIECE.expert.json, written by tools/inspection/pages.py.
// The expert lanes are drawn by this script; the viewer itself has no such lane.
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { launchBrowser, openPage } from "./browser.mjs";

const [, , placesFile, pagesDir, outDir] = process.argv;
const WINDOW = { width: 1680, height: 950 };

/** Adds one lane per analyst above the Roman numerals, on the viewer's own time axis. */
function addExpertLanes(page, experts) {
  return page.evaluate((analysts) => {
    // Without a drawn score the viewer keeps no axis to read, so the spans' own boxes give it.
    function axisFromBoxes() {
      const boxes = [...document.querySelectorAll(".lane-numerals .lane-row:first-child .box")];
      const points = boxes.flatMap((box) => {
        const left = parseFloat(box.style.left);
        return [
          { time: Number(box.dataset.start), x: left },
          { time: Number(box.dataset.end), x: left + parseFloat(box.style.width) },
        ];
      });
      const rows = document.querySelector(".lane-numerals .lane-rows");
      return {
        anchors: points.sort((a, b) => a.time - b.time),
        width: parseFloat(rows.style.width),
      };
    }
    const { anchors, width } = window.harmoViewer.drawnScore()?.axis ?? axisFromBoxes();
    const xAt = (time) => {
      const after = anchors.findIndex((anchor) => anchor.time > time);
      if (after <= 0) return after === 0 ? anchors[0].x : anchors.at(-1).x;
      const [low, high] = [anchors[after - 1], anchors[after]];
      return low.x + ((time - low.time) / (high.time - low.time)) * (high.x - low.x);
    };
    const boxOf = (rows, index) => {
      const row = rows[index];
      const left = xAt(row.time);
      const right = index + 1 < rows.length ? xAt(rows[index + 1].time) : width;
      const keyChanged = index === 0 || rows[index - 1].key !== row.key;
      const box = document.createElement("div");
      box.className = "box box-plain";
      box.title = `${row.key}: ${row.figure}`;
      box.style.cssText = `left:${left}px;width:${Math.max(right - left, 14)}px`;
      if (row.differs)
        box.style.cssText += ";border-color:#c2410c;background:#fff7ed;color:#7c2d12";
      const label = document.createElement("span");
      label.className = "box-label";
      label.textContent = keyChanged ? box.title : row.figure;
      box.append(label);
      return box;
    };
    document.querySelectorAll(".lane-expert").forEach((lane) => lane.remove());
    for (const [name, rows] of Object.entries(analysts)) {
      const lane = document.createElement("div");
      lane.className = "lane lane-expert";
      const who = name === "main" ? "Expert" : `Expert ${name}`;
      lane.innerHTML = `<div class="lane-name">${who}<span class="lane-note">orange: differs</span></div><div class="lane-rows" style="width:${width}px"><div class="lane-row"></div></div>`;
      lane.querySelector(".lane-row").append(...rows.map((_, index) => boxOf(rows, index)));
      document.querySelector(".lane-numerals").before(lane);
    }
  }, experts);
}

/** Opens the inspector on the first reading of the span that covers a time. */
function inspectSpanAt(page, time) {
  return page.evaluate((at) => {
    const boxes = [...document.querySelectorAll(".lane-numerals .lane-row:first-child .box")];
    boxes.find((box) => Number(box.dataset.start) <= at && at < Number(box.dataset.end))?.click();
  }, time);
}

/** Makes the window tall enough to show every lane under a score of many staves. */
async function showAllLanes(page) {
  const hidden = await page.evaluate(() => {
    const strip = document.querySelector(".strip");
    return strip.scrollHeight - strip.clientHeight;
  });
  if (hidden > 0) await page.setViewportSize({ ...WINDOW, height: WINDOW.height + hidden + 60 });
  await page.waitForTimeout(300);
}

/** Takes one screenshot of a place: the reading ranked first at the end, or what the listener held with the playhead at a time. */
async function takeShot(browser, place, playhead) {
  const page = (
    await openPage(browser, join(pagesDir, `${place.piece}.html`), {
      ...WINDOW,
      allowWarnings: true,
    })
  ).page;
  await page.evaluate((time) => window.harmoViewer.setPlayhead(time), place.time);
  await page.keyboard.press("l");
  if (playhead === undefined) await page.evaluate(() => window.harmoViewer.showFinalReading(true));
  else await page.evaluate((time) => window.harmoViewer.setPlayhead(time), playhead);
  // The flash that marks a revised label must fade before the picture is taken.
  await page.waitForTimeout(1400);
  await showAllLanes(page);
  await inspectSpanAt(page, place.time);
  await page.waitForTimeout(200);
  await addExpertLanes(
    page,
    JSON.parse(readFileSync(join(pagesDir, `${place.piece}.expert.json`), "utf8")),
  );
  const path = join(outDir, `${place.name}-${playhead === undefined ? "final" : "moment"}.png`);
  await page.screenshot({ path });
  console.log(path);
  await page.close();
}

mkdirSync(outDir, { recursive: true });
const browser = await launchBrowser();
for (const place of JSON.parse(readFileSync(placesFile, "utf8"))) {
  await takeShot(browser, place, undefined);
  if (place.moment !== undefined) await takeShot(browser, place, place.moment);
}
await browser.close();
