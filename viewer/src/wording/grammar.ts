/** Joins items as in a sentence: "A", "A and B", "A, B and C", or with "or" after a negative: "no A, B or C". */
export function listWords(items: string[], conjunction: "and" | "or" = "and"): string {
  if (items.length <= 1) return items[0] ?? "";
  return `${items.slice(0, -1).join(", ")} ${conjunction} ${items.at(-1)}`;
}

/** Writes a count with its noun in the right number: "1 quarter note", "2 quarter notes", "0.5 quarter notes". */
export function countWords(count: number, singular: string, plural = `${singular}s`): string {
  return `${count} ${count === 1 ? singular : plural}`;
}

/** Puts "a" or "an" before a noun phrase that is spelled out in words, not abbreviated. */
export function withArticle(words: string): string {
  return /^[aeiou]/i.test(words) ? `an ${words}` : `a ${words}`;
}

/** Makes the first letter a capital, to begin a sentence. */
export function capitalized(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** Ends a phrase with a full stop unless it already has one. */
export function withFullStop(text: string): string {
  return text.endsWith(".") ? text : `${text}.`;
}
