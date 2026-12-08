import { el } from "../dom/element";

/** The controls of the playhead: play or pause, where it stands, and the switch to the final reading. */
export interface Transport {
  element: HTMLElement;
  setPlaying(playing: boolean): void;
  setReadout(text: string): void;
  setFinal(final: boolean): void;
}

export interface TransportActions {
  onPlayPause(): void;
  onFinal(final: boolean): void;
}

export function transportView(actions: TransportActions): Transport {
  const play = el("button", "transport-play", "Play", { type: "button" });
  const readout = el("span", "transport-readout", "", { "aria-live": "off" });
  const final = el("input", "", [], { type: "checkbox" });
  const finalLabel = el("label", "transport-final", [final, " Final reading"], {
    title: "Show the final reading of the whole piece, wherever the playhead stands",
  });
  play.addEventListener("click", actions.onPlayPause);
  final.addEventListener("change", () => actions.onFinal(final.checked));
  return {
    element: el("div", "transport", [
      play,
      el("span", "transport-heard", "Heard up to"),
      readout,
      finalLabel,
    ]),
    setPlaying: (playing) => (play.textContent = playing ? "Pause" : "Play"),
    setReadout: (text) => (readout.textContent = text),
    setFinal: (checked) => (final.checked = checked),
  };
}
