// Takes the screenshots of placeShots.mjs for a judge who must not see how the measures count a place:
//   node e2e/blindShots.mjs PLACES.json PAGES_DIR OUT_DIR [NAME...]
// PLACES.json lists {name, piece, time}; time is in quarter notes from the start of the piece.
// The marks under the experts' labels (≈ and ≠), which say whether full eq credits a difference
// and whether the expert's reading is offered, are hidden, and so is the legend that explains them.
// NAME-final.png shows the reading ranked first at the end with the inspector on the span at the place;
// NAME-moment.png shows what the listener held with the playhead at the place.
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { launchBrowser, openPage } from "./browser.mjs";

const [, , placesFile, pagesDir, outDir, ...only] = process.argv;
const WINDOW = { width: 1680, height: 950 };
const HIDDEN_MARKS =
  ".look-equivalent, .look-alternative, .look-differs, .legend { visibility: hidden !important; }";

function inspectSpanAt(page, time) {
  return page.evaluate((at) => {
    const boxes = [...document.querySelectorAll(".lane-numerals .lane-row:first-child .box")];
    boxes.find((box) => Number(box.dataset.start) <= at && at < Number(box.dataset.end))?.click();
  }, time);
}

async function showAllLanes(page) {
  const hidden = await page.evaluate(() => {
    const strip = document.querySelector(".strip");
    return strip.scrollHeight - strip.clientHeight;
  });
  if (hidden > 0) await page.setViewportSize({ ...WINDOW, height: WINDOW.height + hidden + 60 });
  await page.waitForTimeout(300);
}

async function takeShots(browser, place) {
  const { page } = await openPage(browser, join(pagesDir, `${place.piece}.html`), {
    ...WINDOW,
    allowWarnings: true,
  });
  await page.addStyleTag({ content: HIDDEN_MARKS });
  await page.evaluate((time) => window.harmoViewer.setPlayhead(time), place.time);
  await page.keyboard.press("l");
  await page.evaluate(() => window.harmoViewer.showFinalReading(true));
  await page.waitForTimeout(1400);
  await showAllLanes(page);
  await inspectSpanAt(page, place.time);
  await page.waitForTimeout(300);
  await page.screenshot({ path: join(outDir, `${place.name}-final.png`) });
  await page.keyboard.press("Escape");
  await page.evaluate(() => window.harmoViewer.showFinalReading(false));
  await page.evaluate((time) => window.harmoViewer.setPlayhead(time), place.time);
  await page.waitForTimeout(1400);
  await page.keyboard.press("Enter");
  await page.waitForTimeout(300);
  await page.screenshot({ path: join(outDir, `${place.name}-moment.png`) });
  console.log(place.name);
  await page.close();
}

mkdirSync(outDir, { recursive: true });
const browser = await launchBrowser();
for (const place of JSON.parse(readFileSync(placesFile, "utf8"))) {
  if (only.length && !only.includes(place.name)) continue;
  try {
    await takeShots(browser, place);
  } catch (error) {
    console.log(place.name, "FAILED", error.message);
  }
}
await browser.close();
