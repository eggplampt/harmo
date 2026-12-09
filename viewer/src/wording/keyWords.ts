/** Spells out a key name with true sharp and flat signs: "G major" for G, "E minor" for e, "B♭ major" for Bb. */
export function keyWords(key: string): string {
  const isMinor = key[0] === key[0]?.toLowerCase();
  const accidentals = key.slice(1).replaceAll("#", "♯").replaceAll("b", "♭");
  return `${key[0]?.toUpperCase()}${accidentals} ${isMinor ? "minor" : "major"}`;
}
