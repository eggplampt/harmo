/** Mistakes that sentences put together from pieces tend to make, each with a pattern that finds it. */
const FAULTS: [string, RegExp][] = [
  ["starts without a capital", /^[a-z]/],
  ["does not end with a full stop", /[^.]$/],
  ["repeats a word", /\b(\w+) \1\b/i],
  ["puts an article before a determiner", /\b(a|an|the) (a|an|the|this|these|that|its)\b/i],
  ["puts 'a' before a vowel", /\ba [aeiou]/i],
  ["puts 'an' before a consonant", /\ban [b-df-hj-np-tv-z]/i],
  ["begins a sentence in lower case", /[.!?] [a-z]/],
  ["doubles its punctuation", /[,;:.] ?[,;:.(]/],
  ["has a stray space", / {2}|\s[,.;:]/],
  ["leaves a value out", /undefined|null|NaN|\[object/],
];

/** Lists the mistakes found in a piece of running text: none for a well-formed sentence or run of sentences. */
export function sentenceFaults(text: string): string[] {
  const prose = text.replace(/\bm\. (?=\d)/g, "m ");
  return FAULTS.filter(([, pattern]) => pattern.test(prose)).map(([fault]) => fault);
}
