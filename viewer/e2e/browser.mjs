// Opens pages written by `harmo view` in a real browser.
// HARMO_BROWSER names the browser's executable; HARMO_BROWSER_ARGS may add arguments as a JSON list.
import { chromium } from "playwright-core";
import { pathToFileURL } from "node:url";

export async function launchBrowser() {
  const executablePath = process.env.HARMO_BROWSER;
  if (!executablePath)
    throw new Error("Set HARMO_BROWSER to the path of a Chromium or Chrome executable.");
  const args = JSON.parse(process.env.HARMO_BROWSER_ARGS ?? '["--no-sandbox"]');
  return chromium.launch({ executablePath, args, headless: true });
}

/** Opens a page file, waits until its score is drawn, and returns the page with what it logged. */
export async function openPage(browser, file, options = {}) {
  const { width = 1280, height = 800, colorScheme = "light" } = options;
  const page = await browser.newPage({ viewport: { width, height }, colorScheme });
  const problems = [];
  page.on("console", (message) => {
    if (message.type() === "error" || (message.type() === "warning" && !options.allowWarnings)) {
      problems.push(`${message.type()}: ${message.text()}`);
    }
  });
  page.on("pageerror", (error) => problems.push(`error: ${error.message}`));
  const started = Date.now();
  await page.goto(pathToFileURL(file).href);
  await page.evaluate(() => window.harmoViewer.ready);
  await page.evaluate(
    () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))),
  );
  return { page, problems, milliseconds: Date.now() - started };
}
