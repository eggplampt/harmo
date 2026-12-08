// Takes one screenshot of a page: node e2e/shot.mjs PAGE.html OUT.png [width] [height] [light|dark]
import { launchBrowser, openPage } from "./browser.mjs";

const [, , file, out, width = "1280", height = "800", colorScheme = "light"] = process.argv;
const browser = await launchBrowser();
const { page, problems, milliseconds } = await openPage(browser, file, {
  width: +width,
  height: +height,
  colorScheme,
  allowWarnings: true,
});
await page.screenshot({ path: out });
console.log(`${milliseconds} ms`, problems);
await browser.close();
