import type { KeyRival } from "../analysisDocument";

const RIVALRY_WORDS: Record<KeyRival["rivalry"], string> = {
  scope:
    "tonicization or modulation: the same chord, heard as a brief turn toward another key or as a move into it",
  common_chord: "common chord: the same chord, with a diatonic function in each key",
  same_chord: "the same chord, heard in two keys",
  different_chord: "the two keys also hear different chords here",
};

const RIVALRY_TITLES: Record<KeyRival["rivalry"], string> = {
  scope: "Tonicization or modulation",
  common_chord: "Common chord",
  same_chord: "Same chord in two keys",
  different_chord: "Two keys, two chords",
};

/** Explains in a phrase how two keys compete for a span. */
export function rivalryWords(rivalry: KeyRival["rivalry"]): string {
  return RIVALRY_WORDS[rivalry] ?? rivalry;
}

/** Names the kind of competition between two keys in a few words. */
export function rivalryTitle(rivalry: KeyRival["rivalry"]): string {
  return RIVALRY_TITLES[rivalry] ?? rivalry;
}
