// Takes a screenshot of each place of a cadence survey, with the reading ranked first at the end and the expert's lanes:
//   node e2e/cadenceShots.mjs PLACES.json PAGES_DIR OUT_DIR [NAME...]
// PLACES.json lists {name, piece, time}, as tools/inspection/cadence_sample.py writes them; the time is
// in quarter notes from the start of the piece. PAGES_DIR holds PIECE.html, written by
// `harmo view --expert`. Each picture has the playhead at the place, in the middle of the view, and the
// inspector open on harmo's cadence or phrase ending there, if it has one. Naming places takes only those.
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { launchBrowser, openPage } from "./browser.mjs";

const [, , placesFile, pagesDir, outDir, ...names] = process.argv;
const WINDOW = { width: 1800, height: 1000 };

/** Clicks harmo's cadence box that arrives at a time, or else the phrase that ends there. */
function inspectArrivalAt(page, time) {
  return page.evaluate((at) => {
    const arrivesAt = (box) => Math.abs(Number(box.dataset.end) - at) < 0.26;
    const marksAt = (box) =>
      Math.abs(Number(box.querySelector(".box-mark")?.dataset.time) - at) < 0.26;
    for (const lane of [".lane-cadences", ".lane-phrases"]) {
      const boxes = [...document.querySelectorAll(`${lane}:not(.lane-expert) .box`)];
      const box = boxes.find(marksAt) ?? boxes.find(arrivesAt);
      if (box) return box.click();
    }
  }, time);
}

/** Makes the window tall enough to show every lane under the score. */
async function showAllLanes(page) {
  const hidden = await page.evaluate(() => {
    const strip = document.querySelector(".strip");
    return strip.scrollHeight - strip.clientHeight;
  });
  if (hidden > 0) await page.setViewportSize({ ...WINDOW, height: WINDOW.height + hidden + 60 });
  await page.waitForTimeout(300);
}

async function takeShot(browser, place) {
  const file = join(pagesDir, `${place.piece}.html`);
  const { page } = await openPage(browser, file, { ...WINDOW, allowWarnings: true });
  await page.evaluate((time) => window.harmoViewer.setPlayhead(time), place.time);
  await page.keyboard.press("l");
  await page.evaluate(() => window.harmoViewer.showFinalReading(true));
  await page.waitForTimeout(1400);
  await showAllLanes(page);
  await inspectArrivalAt(page, place.time);
  await page.waitForTimeout(300);
  const path = join(outDir, `${place.name}.png`);
  await page.screenshot({ path });
  console.log(path);
  await page.close();
}

mkdirSync(outDir, { recursive: true });
const browser = await launchBrowser();
const places = JSON.parse(readFileSync(placesFile, "utf8"));
for (const place of places.filter((p) => names.length === 0 || names.includes(p.name))) {
  await takeShot(browser, place);
}
await browser.close();
