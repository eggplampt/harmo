import { el } from "../dom/element";

/** The controls of the playhead: play or pause with its sound and pace, where it stands, and the switch to the reading ranked first at the end. */
export interface Transport {
  element: HTMLElement;
  setPlaying(playing: boolean): void;
  setReadout(text: string): void;
  /** Shows the tempo at the playhead, in quarter notes a minute, and whether the score gives it. */
  setTempo(quartersPerMinute: number, isGiven: boolean): void;
  setSound(on: boolean): void;
  setFinal(final: boolean): void;
}

export interface TransportActions {
  onPlayPause(): void;
  onFinal(final: boolean): void;
  onSound(on: boolean): void;
  /** Sets the pace of playing as a share of the score's tempo. */
  onSpeed(speed: number): void;
}

/** The paces offered, as shares of the score's tempo. */
const SPEEDS: [value: string, label: string][] = [
  ["0.5", "half speed"],
  ["0.75", "¾ speed"],
  ["1", "full speed"],
];

export function transportView(actions: TransportActions): Transport {
  const play = el("button", "transport-play", "Play", {
    type: "button",
    title: "Play the score from the playhead (Space)",
  });
  const readout = el("span", "transport-readout", "", { "aria-live": "off" });
  const tempo = el("span", "transport-tempo");
  const sound = el("input", "", [], { type: "checkbox", checked: "" });
  const speed = speedSelect();
  const final = el("input", "", [], { type: "checkbox" });
  const finalLabel = el("label", "transport-final", [final, " Whole piece"], {
    title: "Show the readings once the whole piece is heard, wherever the playhead stands",
  });
  const soundLabel = el("label", "transport-sound", [sound, " Sound"], {
    title: "Sound the notes while playing (m)",
  });
  play.addEventListener("click", actions.onPlayPause);
  sound.addEventListener("change", () => actions.onSound(sound.checked));
  speed.addEventListener("change", () => actions.onSpeed(Number(speed.value)));
  final.addEventListener("change", () => actions.onFinal(final.checked));
  return {
    element: el("div", "transport", [
      play,
      soundLabel,
      tempo,
      speed,
      el("span", "transport-heard", "Heard up to"),
      readout,
      finalLabel,
    ]),
    setPlaying: (playing) => (play.textContent = playing ? "Pause" : "Play"),
    setReadout: (text) => (readout.textContent = text),
    setTempo: (quartersPerMinute, isGiven) => {
      tempo.textContent = `♩ = ${Math.round(quartersPerMinute)}`;
      tempo.title = isGiven
        ? "The score's tempo here, in quarter notes a minute"
        : "The score gives no tempo, so it is played at this one, in quarter notes a minute";
    },
    setSound: (on) => (sound.checked = on),
    setFinal: (checked) => (final.checked = checked),
  };
}

function speedSelect(): HTMLSelectElement {
  const options = SPEEDS.map(([value, label]) => el("option", "", label, { value }));
  const select = el("select", "transport-speed", options, {
    title: "The pace of playing, as a share of the score's tempo",
    "aria-label": "Pace of playing",
  });
  select.value = "1";
  return select;
}
