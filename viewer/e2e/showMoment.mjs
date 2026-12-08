// Prints what the first row of the readings lane shows over a stretch of music
// when the playhead stands at a time (all in quarter notes from the start of the piece):
//   node e2e/showMoment.mjs PAGE.html PLAYHEAD FROM TO
import { launchBrowser, openPage } from "./browser.mjs";
import { readingsBetween } from "./pageChecks.mjs";

const [, , file, playhead, from, to] = process.argv;
const browser = await launchBrowser();
const { page } = await openPage(browser, file);
await page.evaluate((time) => window.harmoViewer.setPlayhead(time), Number(playhead));
const readout = await page.evaluate(() => document.querySelector(".transport-readout").textContent);
console.log(`playhead at ${readout}`);
for (const line of await readingsBetween(page, Number(from), Number(to))) console.log(line);
await browser.close();
