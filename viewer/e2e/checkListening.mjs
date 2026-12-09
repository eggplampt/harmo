// Checks that the step-through view shows nothing that depends on music after the playhead:
//   HARMO_BROWSER=/path/to/chrome node e2e/checkListening.mjs HARMO_BINARY SCORE...
// For each score, harmo writes the page of the whole piece and pages of the piece cut off after some of its bars.
// The playhead of the whole piece and of each cut piece is moved to the same places, up to the last slice
// before the one that ends at the cut, and what the two pages show there must be the same: every label of the lanes
// with its stretch, its hover text, its look and what it selects, the marks on the map, and the inspector
// opened on the labels nearest the playhead. A difference means the view of the whole piece
// tells something that only later music decides.
// The view of the whole piece must also show no mark of the reading ranked first at the end while it steps through.
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { launchBrowser, openPage } from "./browser.mjs";
import { readListening } from "./listeningChecks.mjs";

/** The shares of the piece's bars after which it is cut. */
const CUTS = [0.25, 0.5, 0.8];

/** The fewest bars a cut piece keeps. */
const FEWEST_BARS = 4;

/** The most places of the playhead compared for one cut. */
const PLACES = 8;

/** The most differences listed for one cut. */
const LISTED = 4;

function writePage(harmo, score, out, bars) {
  const cut = bars === undefined ? [] : ["--bars", String(bars)];
  // The pages name no engraver that exists, so they show the analysis on a plain time axis.
  execFileSync(harmo, ["view", score, "--out", out, "--verovio", "no-engraver.js", ...cut]);
}

/** Opens a page whose score is not drawn, which the page says on the console. */
async function open(browser, file) {
  const { page } = await openPage(browser, file, { allowWarnings: true });
  return page;
}

function pieceOf(page) {
  return page.evaluate(() => {
    const read = (id) => JSON.parse(document.getElementById(id).textContent);
    const { slices } = read("harmo-analysis");
    return { slices, measures: read("harmo-outline").measures.map((measure) => measure.start) };
  });
}

/**
 * Returns up to `PLACES` slices that end before a time, evenly spread and with the last of them.
 * The slice that ends at the cut is left out: there the cut piece is over, and its page shows its first-ranked reading.
 */
function placesBefore(slices, time) {
  const comparable = slices
    .map((slice, index) => ({ ...slice, index }))
    .filter((slice) => slice.end < time - 1e-6);
  const step = Math.max(1, Math.floor(comparable.length / PLACES));
  const spread = comparable.filter((_, index) => index % step === step - 1);
  return [...new Set([...spread, comparable.at(-1)].filter(Boolean))];
}

/** How much of a long text is quoted around the place where two texts part. */
const QUOTED = 160;

/** Quotes a text around a place, or says that there is none. */
function quoted(text, from) {
  if (text === undefined) return "nothing";
  const start = Math.max(0, from - QUOTED / 2);
  return `${start > 0 ? "…" : ""}${text.slice(start, start + QUOTED)}`;
}

/** Lists how two readings of a page differ, by what was read, each quoted where the two part. */
function differences(whole, cut) {
  const names = [...new Set([...Object.keys(whole), ...Object.keys(cut)])];
  return names
    .filter((name) => whole[name] !== cut[name])
    .map((name) => {
      const [a, b] = [whole[name] ?? "", cut[name] ?? ""];
      const parting = [...a].findIndex((letter, index) => letter !== b[index]);
      const from = parting < 0 ? Math.min(a.length, b.length) : parting;
      return `${name}\n      whole: ${quoted(whole[name], from)}\n      cut:   ${quoted(cut[name], from)}`;
    });
}

async function checkCut(browser, { harmo, score, folder }, whole, piece, bars) {
  const file = join(folder, `cut-${bars}.html`);
  writePage(harmo, score, file, bars);
  const cut = await open(browser, file);
  const failures = [];
  const places = placesBefore(piece.slices, piece.measures[bars]);
  for (const place of places) {
    const [seenWhole, seenCut] = [
      await readListening(whole, place),
      await readListening(cut, place),
    ];
    const found = differences(seenWhole.shown, seenCut.shown);
    failures.push(
      ...found.map(
        (difference) => `cut after ${bars} bars, playhead at ${place.start}: ${difference}`,
      ),
      ...seenWhole.finalMarks.map((mark) => `playhead at ${place.start}: ${mark}`),
    );
  }
  await cut.close();
  return { places: places.length, failures };
}

async function checkScore(browser, harmo, score) {
  const folder = mkdtempSync(join(tmpdir(), "harmo-listening-"));
  const file = join(folder, "whole.html");
  writePage(harmo, score, file);
  const whole = await open(browser, file);
  const piece = await pieceOf(whole);
  const cuts = [...new Set(CUTS.map((share) => Math.floor(share * piece.measures.length)))].filter(
    (bars) => bars >= FEWEST_BARS && bars < piece.measures.length,
  );
  const failures = [];
  let places = 0;
  for (const bars of cuts) {
    const checked = await checkCut(browser, { harmo, score, folder }, whole, piece, bars);
    places += checked.places;
    failures.push(...checked.failures.slice(0, LISTED));
  }
  await whole.close();
  rmSync(folder, { recursive: true });
  console.log(
    `${basename(score)}: ${piece.measures.length} bars, cut after ${cuts.join(", ")}; ${places} places of the playhead compared`,
  );
  for (const failure of failures) console.log(`  FAILED: ${failure}`);
  return failures.length === 0;
}

const [harmo, ...scores] = process.argv.slice(2);
if (!harmo || scores.length === 0)
  throw new Error(
    "Name the harmo binary and at least one score: checkListening.mjs HARMO SCORE...",
  );
const browser = await launchBrowser();
const results = [];
for (const score of scores) results.push(await checkScore(browser, harmo, score));
await browser.close();
process.exit(results.every(Boolean) ? 0 : 1);
