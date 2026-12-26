// compare.ts: the rows on which this client's decoding and the contract crate's differ.
// usage: bun run compare.ts <mine.tsv> <crate.tsv>
const read = async (p: string) =>
  (await Bun.file(p).text()).split("\n").slice(0, -1).map((row) => {
    const a = row.indexOf("\t");
    const b = row.indexOf("\t", a + 1);
    return [row.slice(0, a), row.slice(a + 1, b), row.slice(b + 1)] as const;
  });
const sorted = (v: unknown): unknown =>
  Array.isArray(v) ? v.map(sorted) : v && typeof v === "object" ? Object.fromEntries(Object.entries(v).sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, x]) => [k, sorted(x)])) : v;
const norm = (s: string): string => {
  const m = /^malformed Malformed \{ request_id: (None|Some\((".*")\)) \}$/.exec(s);
  if (m) return "malformed " + (m[2] ?? "null");
  const at = s.startsWith("ok ") ? 3 : 0;
  if (s[at] !== "{") return s;
  return s.slice(0, at) + JSON.stringify(sorted(JSON.parse(s.slice(at))));
};
const short = (s: string) => (s.length > 260 ? s.slice(0, 260) + ` ... (${s.length})` : s);
const [mine, crate] = [await read(process.argv[2]!), await read(process.argv[3]!)];
let differ = 0;
mine.forEach(([kind, name, got], i) => {
  const [a, b] = [norm(got), norm(crate[i]![2])];
  if (a === b) return;
  differ++;
  console.log(`${kind} ${name}\n  mine : ${short(a)}\n  crate: ${short(b)}`);
});
console.log(`${differ} of ${mine.length} rows differ`);
