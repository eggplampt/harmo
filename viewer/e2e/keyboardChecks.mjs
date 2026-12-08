// Checks of the keyboard that run inside a page written by `harmo view`.

/** Reads where the page stands: the playhead, the selection, the focus and the switches. */
function readState(page) {
  return page.evaluate(() => {
    const analysis = JSON.parse(document.getElementById("harmo-analysis").textContent);
    const position = window.harmoViewer.stepPlayhead(0);
    const selected = document.querySelector(".lanes .box.selected");
    return {
      position,
      time: analysis.slices[position]?.start ?? null,
      readout: document.querySelector(".transport-readout")?.textContent ?? null,
      selected: selected && {
        start: Number(selected.dataset.start),
        end: Number(selected.dataset.end),
      },
      selectedHasFocus: selected !== null && selected === document.activeElement,
      focusInViewer: document.querySelector(".harmo-viewer").contains(document.activeElement),
      inspectorOpen: !document.querySelector(".inspector").hidden,
      inspectorTitle: document.querySelector(".inspector h2")?.textContent ?? null,
      final: document.querySelector(".transport-final input").checked,
      playing: document.querySelector(".transport-play").textContent === "Pause",
      helpOpen: document.querySelector(".keys-help").open,
    };
  });
}

/** Lists the times of the final reading that the keys jump to. */
function readLandmarks(page) {
  return page.evaluate(() => {
    const { segments, cadences, phrases, slices } = JSON.parse(
      document.getElementById("harmo-analysis").textContent,
    );
    const isOpen = (item) => item.status === "Interpretive";
    const openChords = segments.filter(
      (span, index) => isOpen(span) && !isOpen(segments[index - 1] ?? {}),
    );
    const openEndings = [...cadences.top, ...phrases.top].filter(isOpen);
    return {
      chords: segments.map((span) => span.start),
      cadences: cadences.top.map((cadence) => cadence.time),
      phrases: phrases.top.map((ending) => ending.time),
      open: [...openChords.map((span) => span.start), ...openEndings.map((ending) => ending.time)],
      bars: slices
        .filter((slice, index) => slice.measure !== slices[index - 1]?.measure)
        .map((slice) => slice.start),
    };
  });
}

/** Presses keys one after another and returns where the page stands afterwards. */
async function after(page, ...keys) {
  for (const key of keys) await page.keyboard.press(key);
  return readState(page);
}

const first = (times, from) => times.filter((time) => time > from).sort((a, b) => a - b)[0];

/** Moves the playhead with every key that moves it, starting with nothing focused. */
async function movePlayhead(page) {
  const marks = await readLandmarks(page);
  const start = await after(page, "Home");
  const stepped = await after(page, "ArrowRight");
  const bar = await after(page, "Home", "Shift+ArrowRight");
  const chord = await after(page, "Home", ".");
  const chordBack = await after(page, ",");
  const beat = await after(page, "Home", "b");
  const cadence = await after(page, "Home", "c");
  const phrase = await after(page, "Home", "p");
  const open = await after(page, "Home", "o");
  const end = await after(page, "End");
  const lands = (state, times) => state.time === (first(times, start.time) ?? start.time);
  return {
    keysWorkUnfocused: start.position === 0 && stepped.position === 1,
    focusMovesIntoViewer: stepped.focusInViewer,
    barStep: lands(bar, marks.bars),
    chordStep: lands(chord, marks.chords),
    chordStepBack: chordBack.position === 0,
    beatStep: beat.position > 0 && beat.position <= bar.position,
    cadenceStep: lands(cadence, marks.cadences),
    phraseStep: lands(phrase, marks.phrases),
    openStep: lands(open, marks.open),
    atEnd: end.readout === "the end",
  };
}

/** Opens the inspector with the keyboard, lets it follow the playhead, and closes it. */
async function inspect(page) {
  const opened = await after(page, "Home", "Enter");
  const followed = await after(page, ".", ".");
  const covers = ({ selected, time }) =>
    selected !== null && selected.start <= time && time < selected.end;
  const cadence = await after(page, "Home", "Enter", "c");
  const hasCadence = cadence.position > 0;
  const closed = await after(page, "Escape");
  return {
    selected: opened.selected !== null,
    focused: opened.selectedHasFocus,
    inspectorOpen: opened.inspectorOpen,
    inspectorFollows: followed.inspectorOpen && covers(followed) && followed.selectedHasFocus,
    cadenceInspected: !hasCadence || cadence.inspectorTitle !== opened.inspectorTitle,
    closedByEscape: !closed.inspectorOpen && closed.focusInViewer,
  };
}

/** Uses the switches: the final reading, playing, and the list of keys. */
async function useSwitches(page) {
  const final = await after(page, "Home", "f");
  const heard = await after(page, "f");
  const help = await after(page, "?");
  const whileHelp = await after(page, "ArrowRight");
  const helpClosed = await after(page, "Escape");
  await page.focus(".transport-play");
  const playing = await after(page, "Space");
  const paused = await after(page, "Space");
  return {
    finalToggles: final.final && !heard.final,
    helpOpens: help.helpOpen && !helpClosed.helpOpen,
    helpKeepsKeys: whileHelp.position === help.position,
    spaceOnPlayButton: playing.playing && !paused.playing,
  };
}

/**
 * Uses every key of the viewer and reports, by name, whether each did what it should.
 * It leaves the playhead at the end of the piece, where the page started.
 */
export async function useKeyboard(page) {
  const checks = {
    ...(await movePlayhead(page)),
    ...(await inspect(page)),
    ...(await useSwitches(page)),
  };
  await page.keyboard.press("End");
  return checks;
}
