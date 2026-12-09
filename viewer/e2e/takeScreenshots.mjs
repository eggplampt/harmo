// Takes the review screenshots of pages written by `harmo view`:
//   node e2e/takeScreenshots.mjs PAGES_DIR OUT_DIR
// PAGES_DIR holds chorale.html, sonata.html and chorale-fallback.html (the last written with a
// --verovio path that does not exist), for Bach's chorale 1 and the first movement of Mozart's K. 279.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { launchBrowser, openPage } from "./browser.mjs";

const [, , pagesDir, outDir] = process.argv;
const SIZES = [
  { width: 1280, height: 800 },
  { width: 1680, height: 950 },
];
const SCHEMES = ["light", "dark"];

/** Selects the reading of the span that starts at a time, as a reader would by clicking it. */
async function selectSpanAt(page, time) {
  await page.evaluate((start) => {
    const box = document.querySelector(
      `.lane-numerals .lane-row:first-child .box[data-start="${start}"]`,
    );
    box.click();
  }, time);
  await page.waitForTimeout(100);
}

/** Puts the playhead on the slice sounding at a time. */
async function playheadAt(page, time) {
  await page.evaluate((at) => window.harmoViewer.setPlayhead(at), time);
  await page.waitForTimeout(1300);
}

/** A time after the end of any piece, which puts the playhead at the end, where the lanes show the reading ranked first at the end. */
const PAST_THE_END = 1e9;

const SHOTS = [
  { name: "chorale-heard-m15", file: "chorale.html", prepare: (page) => playheadAt(page, 40) },
  {
    name: "chorale-heard-m15-inspector",
    file: "chorale.html",
    prepare: async (page) => {
      await playheadAt(page, 40);
      await selectSpanAt(page, 39);
    },
  },
  {
    name: "chorale-m14",
    file: "chorale.html",
    prepare: async (page) => {
      await playheadAt(page, PAST_THE_END);
      await selectSpanAt(page, 39);
    },
  },
  { name: "sonata-start", file: "sonata.html", prepare: async () => {} },
  {
    name: "fallback",
    file: "chorale-fallback.html",
    prepare: async (page) => {
      await playheadAt(page, PAST_THE_END);
      await selectSpanAt(page, 39);
    },
    allowWarnings: true,
  },
];

mkdirSync(outDir, { recursive: true });
const browser = await launchBrowser();
for (const shot of SHOTS) {
  for (const size of SIZES) {
    for (const colorScheme of SCHEMES) {
      const options = { ...size, colorScheme, allowWarnings: true };
      const { page } = await openPage(browser, join(pagesDir, shot.file), options);
      await shot.prepare(page);
      const path = join(outDir, `${shot.name}-${size.width}-${colorScheme}.png`);
      await page.screenshot({ path });
      console.log(path);
      await page.close();
    }
  }
}
await browser.close();
