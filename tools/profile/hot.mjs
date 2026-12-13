// Prints the functions of a samply profile's busiest thread by self and by inclusive share of samples.
// System libraries are named through the profile's .syms.json sidecar (samply --unstable-presymbolicate), and
// harmo's own functions through the map the linker writes (-C link-arg=/MAP:FILE), since samply does not read
// the PDB of a Rust build on Windows. See docs/design/listener-search-speed.md.
// Usage: node tools/profile/hot.mjs PROFILE.json.gz [TOP] [FILTER] [MAP]
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const [path, topArg, filter, mapPath] = process.argv.slice(2);

/** Demangles a Rust legacy symbol (_ZN...E) into its path, without the hash. */
function demangle(symbol) {
  const match = symbol.match(/^_?_ZN(.*)E$/);
  if (!match) return symbol;
  const parts = [];
  let rest = match[1];
  while (rest.length > 0) {
    const length = rest.match(/^(\d+)/);
    if (!length) break;
    const size = Number(length[1]);
    parts.push(rest.slice(length[1].length, length[1].length + size));
    rest = rest.slice(length[1].length + size);
  }
  if (/^h[0-9a-f]{16}$/.test(parts.at(-1) ?? '')) parts.pop();
  const decode = (s) =>
    s.replace(/\$LT\$/g, '<').replace(/\$GT\$/g, '>').replace(/\$RF\$/g, '&').replace(/\$u20\$/g, ' ')
      .replace(/\$u7b\$/g, '{').replace(/\$u7d\$/g, '}').replace(/\$C\$/g, ',').replace(/\.\./g, '::');
  return parts.map(decode).join('::');
}

/** Reads the public symbols of a linker map, sorted by address relative to the image base. */
function readMap(file) {
  const publics = [];
  for (const line of readFileSync(file, 'latin1').split('\n')) {
    const found = line.match(/^\s*[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{16})\s/i);
    if (found) publics.push({ rva: Number(BigInt('0x' + found[2]) - 0x140000000n), name: found[1] });
  }
  return publics.sort((a, b) => a.rva - b.rva);
}
const publics = mapPath ? readMap(mapPath) : [];
function fromMap(rva) {
  let low = 0;
  let high = publics.length - 1;
  while (low < high) {
    const mid = (low + high + 1) >> 1;
    if (publics[mid].rva <= rva) low = mid;
    else high = mid - 1;
  }
  return publics[low] && publics[low].rva <= rva ? demangle(publics[low].name) : null;
}
const top = Number(topArg ?? 30);
const profile = JSON.parse(gunzipSync(readFileSync(path)).toString());
const sidecar = JSON.parse(readFileSync(path.replace(/\.gz$/, '').replace(/\.json$/, '.json.syms.json')));
const byDebugName = new Map(sidecar.data.map((lib) => [lib.debug_name.toLowerCase(), lib]));

const thread = [...profile.threads].sort((a, b) => b.samples.length - a.samples.length)[0];
const { frameTable, funcTable, resourceTable, samples, stackTable } = thread;

function nameOf(frame) {
  const resource = funcTable.resource[frameTable.func[frame]];
  const lib = resource >= 0 ? profile.libs[resourceTable.lib[resource]] : null;
  const table = lib && byDebugName.get(lib.debugName.toLowerCase());
  const rva = frameTable.address[frame];
  if (lib && /harmo/i.test(lib.name) && publics.length > 0) return fromMap(rva) ?? `harmo!0x${rva.toString(16)}`;
  if (!table) return `${lib ? lib.name : '?'}!0x${rva.toString(16)}`;
  const symbols = table.symbol_table;
  let low = 0;
  let high = symbols.length - 1;
  while (low < high) {
    const mid = (low + high + 1) >> 1;
    if (symbols[mid].rva <= rva) low = mid;
    else high = mid - 1;
  }
  const found = symbols[low];
  return found && found.rva <= rva ? sidecar.string_table[found.symbol] : `${lib.name}!0x${rva.toString(16)}`;
}

const names = new Map();
const frameName = (frame) => {
  if (!names.has(frame)) names.set(frame, nameOf(frame).replace(/::h[0-9a-f]{16}$/, ''));
  return names.get(frame);
};

const self = new Map();
const inclusive = new Map();
let total = 0;
for (let i = 0; i < samples.length; i++) {
  let stack = samples.stack[i];
  if (stack === null || stack === undefined) continue;
  total++;
  const seen = new Set();
  let leaf = true;
  while (stack !== null && stack !== undefined) {
    const name = frameName(stackTable.frame[stack]);
    if (leaf) self.set(name, (self.get(name) ?? 0) + 1);
    leaf = false;
    if (!seen.has(name)) {
      seen.add(name);
      inclusive.set(name, (inclusive.get(name) ?? 0) + 1);
    }
    stack = stackTable.prefix[stack];
  }
}

const show = (title, counts) => {
  console.log(`\n${title} (of ${total} samples)`);
  const rows = [...counts].filter(([name]) => !filter || name.includes(filter)).sort((a, b) => b[1] - a[1]);
  for (const [name, count] of rows.slice(0, top)) {
    console.log(`${((100 * count) / total).toFixed(1).padStart(5)}%  ${name.slice(0, 150)}`);
  }
};
show('self', self);
show('inclusive', inclusive);
