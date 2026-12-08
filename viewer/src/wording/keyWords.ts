/** Spells out a key name: "G major" for G, "E minor" for e. */
export function keyWords(key: string): string {
  const isMinor = key[0] === key[0]?.toLowerCase();
  return `${key[0]?.toUpperCase()}${key.slice(1)} ${isMinor ? "minor" : "major"}`;
}
