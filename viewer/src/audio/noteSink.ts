/** Something that sounds notes: the browser's audio, or a stand-in for tests. */
export interface NoteSink {
  /** Sounds a pitch, given as a MIDI note number, after a delay and for a length, both in seconds. */
  play(midi: number, delay: number, seconds: number): void;
  /** Ends every note that sounds or is still to sound. */
  silence(): void;
}

/** How loud one note is, as a share of full scale. The limiter keeps full chords from distorting. */
const NOTE_LEVEL = 0.16;
const ATTACK_SECONDS = 0.008;
const RELEASE_SECONDS = 0.07;

/** The share of its first level to which a held note fades, and how fast it does. */
const SUSTAIN_SHARE = 0.35;
const DECAY_SECONDS = 0.35;

type AudioWindow = Window & { webkitAudioContext?: typeof AudioContext };

/**
 * Builds a sink that plays notes with the browser's audio, as plain synthesized tones.
 * Returns undefined in a browser without Web Audio.
 */
export function audioSink(): NoteSink | undefined {
  const Context = window.AudioContext ?? (window as AudioWindow).webkitAudioContext;
  if (!Context) return undefined;
  let context: AudioContext | undefined;
  let bus: GainNode | undefined;
  const open = () => {
    context ??= new Context();
    if (context.state === "suspended") void context.resume();
    bus ??= newBus(context);
    return { context, bus };
  };
  return {
    play: (midi, delay, seconds) => {
      const { context, bus } = open();
      soundNote(context, bus, { midi, at: context.currentTime + delay, seconds });
    },
    silence: () => {
      if (context && bus) fadeOut(context, bus);
      bus = undefined;
    },
  };
}

/** Builds the output that the notes of one stretch of playing share, behind a limiter. */
function newBus(context: AudioContext): GainNode {
  const bus = context.createGain();
  const limiter = context.createDynamicsCompressor();
  bus.connect(limiter).connect(context.destination);
  return bus;
}

function fadeOut(context: AudioContext, bus: GainNode): void {
  bus.gain.setTargetAtTime(0, context.currentTime, 0.015);
  setTimeout(() => bus.disconnect(), 200);
}

/** Sounds one note: a soft tone that speaks at once, fades while held and stops when the note ends. */
function soundNote(
  context: AudioContext,
  output: AudioNode,
  note: { midi: number; at: number; seconds: number },
): void {
  const oscillator = context.createOscillator();
  const level = context.createGain();
  const end = note.at + Math.max(note.seconds, 0.05);
  oscillator.type = "triangle";
  oscillator.frequency.value = 440 * 2 ** ((note.midi - 69) / 12);
  level.gain.setValueAtTime(0, note.at);
  level.gain.linearRampToValueAtTime(NOTE_LEVEL, note.at + ATTACK_SECONDS);
  level.gain.setTargetAtTime(NOTE_LEVEL * SUSTAIN_SHARE, note.at + ATTACK_SECONDS, DECAY_SECONDS);
  level.gain.setTargetAtTime(0, end, RELEASE_SECONDS / 3);
  oscillator.connect(level).connect(output);
  oscillator.start(note.at);
  oscillator.stop(end + RELEASE_SECONDS * 2);
}
