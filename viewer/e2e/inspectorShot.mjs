// Prints the inspector's text for the reading of a span and screenshots the inspector panel:
//   node e2e/inspectorShot.mjs PAGE.html PLAYHEAD SPAN_START OUT.png [open]
// PLAYHEAD is a time in quarter notes, or "end" for the end of the piece; with "open",
// the developer's view and the earlier sections are unfolded before the screenshot; with "more", only the
// folded further reasons of the explanation.
import { launchBrowser, openPage } from "./browser.mjs";

const [, , file, playhead, start, out, open] = process.argv;
const browser = await launchBrowser();
const { page } = await openPage(browser, file, { width: 1400, height: 1000, allowWarnings: true });
await page.evaluate(
  (time) => window.harmoViewer.setPlayhead(time),
  playhead === "end" ? 1e9 : Number(playhead),
);
await page.waitForTimeout(1300);
await page.evaluate((at) => {
  const box = document.querySelector(
    `.lane-numerals .lane-row:first-child .box[data-start="${at}"]`,
  );
  box.click();
}, Number(start));
await page.waitForTimeout(300);
const panel = page.locator(".inspector");
if (open)
  await page.evaluate(
    (selector) => document.querySelectorAll(selector).forEach((d) => (d.open = true)),
    open === "more" ? ".inspector details.insp-more" : ".inspector details",
  );
await page.evaluate(() => {
  const inspector = document.querySelector(".inspector");
  inspector.style.maxHeight = "none";
  inspector.style.height = "auto";
  inspector.style.overflow = "visible";
});
console.log(await panel.innerText());
await panel.screenshot({ path: out });
await browser.close();
