// Checks pages written by `harmo view` in a real browser:
//   HARMO_BROWSER=/path/to/chrome node e2e/checkPages.mjs PAGE.html...
// For each page: it loads without console errors, the main view shows no engine terms,
// the keyboard moves between labels, and every label starts at the notes that begin at its time.
import { statSync } from "node:fs";
import { basename } from "node:path";
import { launchBrowser, openPage } from "./browser.mjs";
import { findEngineTerms, measureAlignment, useKeyboard } from "./pageChecks.mjs";

/** The farthest, in pixels, that a label may start from the nearest note beginning at its time. */
const TOLERANCE = 4;

const worst = (items) => Math.max(0, ...items.map((item) => item.deviation ?? 0));
const unmatched = (items) => items.filter((item) => item.deviation === null).length;

async function checkPage(browser, file) {
  const { page, problems, milliseconds } = await openPage(browser, file);
  const failures = problems.map((problem) => `console ${problem}`);
  const terms = await findEngineTerms(page);
  if (terms.length > 0) failures.push(`engine terms in the main view: ${JSON.stringify(terms)}`);
  const keyboard = await useKeyboard(page);
  const keyboardWorks =
    keyboard.selected === keyboard.expected &&
    keyboard.focused &&
    keyboard.inspectorOpen &&
    keyboard.closedByEscape;
  if (!keyboardWorks) failures.push(`keyboard: ${JSON.stringify(keyboard)}`);
  const alignment = await measureAlignment(page);
  const groups = {
    spans: alignment.spans,
    cadences: alignment.cadences,
    phrases: alignment.phrases,
  };
  for (const [name, items] of Object.entries(groups)) {
    if (worst(items) > TOLERANCE)
      failures.push(`${name} start up to ${worst(items).toFixed(1)} px from their notes`);
    if (unmatched(items) > 0)
      failures.push(`${unmatched(items)} ${name} begin where no note begins`);
  }
  const misplaced = alignment.spans.filter((span) => span.drawnMeasure !== span.measure);
  if (misplaced.length > 0) {
    const examples = misplaced
      .slice(0, 3)
      .map((span) => `${span.time}: m${span.measure} under m${span.drawnMeasure}`);
    failures.push(`${misplaced.length} spans lie under another measure (${examples.join("; ")})`);
  }
  await page.close();
  const megabytes = (statSync(file).size / 1e6).toFixed(1);
  console.log(
    `${basename(file)}: ${megabytes} MB, interactive after ${milliseconds} ms, ` +
      `${alignment.measures} measures, ${alignment.spans.length} spans (worst ${worst(alignment.spans).toFixed(1)} px), ` +
      `${alignment.cadences.length} cadences (worst ${worst(alignment.cadences).toFixed(1)} px), ` +
      `${alignment.phrases.length} phrase endings (worst ${worst(alignment.phrases).toFixed(1)} px)`,
  );
  for (const failure of failures) console.log(`  FAILED: ${failure}`);
  return failures.length === 0;
}

const files = process.argv.slice(2);
if (files.length === 0) throw new Error("Name at least one page written by `harmo view`.");
const browser = await launchBrowser();
const results = [];
for (const file of files) results.push(await checkPage(browser, file));
await browser.close();
process.exit(results.every(Boolean) ? 0 : 1);
