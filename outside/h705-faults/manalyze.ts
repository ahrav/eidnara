// The rows of mwalk.ts: for each family, what a start under one wrong read of the memory store's log left of a rule
// that waited (msw, msi, art) or that the operator had deleted (msd).
import { readFileSync } from "node:fs";
const rows = readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
const only = process.argv[3];
rows.sort((a, b) => a.family.localeCompare(b.family) || a.mode.localeCompare(b.mode) || a.nth - b.nth);
const cls = (r: any) => {
  if (r.error) return "E harness error";
  if (r.mode !== "none" && !r.fired) return "- not reached";
  const l = r.live ?? {}, a = r.after ?? {};
  if (l.bind || a.bind) return "B no binding";
  const unl = /unavailable/.test(l.find3 ?? ""), una = /unavailable/.test(a.find3 ?? "");
  if (r.family === "msd") {
    if (l.n3 > 0 || a.n3 > 0 || l.n1 > 0 || a.n1 > 0 || /work \(/.test(l.capture ?? "") || /work \(/.test(a.capture ?? "")) return "D THE DELETED RULE IS BACK";
    if ((l.files3 ?? 0) > 0 || (a.files3 ?? 0) > 0) return "F the deleted text stands in a file";
    if (unl || una) return "u unavailable";
    return ". stays deleted";
  }
  if (una) return "U unavailable behind the restart";
  const stored = l.n3 >= 1 || a.n3 >= 1;
  if (unl && stored) return "r unavailable for that start, then stored";
  if (stored) return (l.n3 > 1 || a.n3 > 1) ? "T stored twice" : ". stored once";
  return /accepted/.test(r.again ?? "") && /find\[1\]/.test(r.again ?? "") ? "L THE WAITING RULE IS LOST (stored only once handed in again)" : "L THE WAITING RULE IS LOST";
};
for (const fam of [...new Set(rows.map((r) => r.family))]) for (const mode of ["none", "rzero", "rold", "reio"]) {
  const rs = rows.filter((r) => r.family === fam && r.mode === mode);
  if (!rs.length) continue;
  const tally: Record<string, number> = {};
  const segs: any[] = [];
  let cur: any = null;
  for (const r of rs) {
    const c = cls(r); tally[c] = (tally[c] ?? 0) + 1;
    const off = /off=(-?\d+)/.exec(r.fired ?? "")?.[1], len = /(\d+) bytes/.exec(r.fired ?? "")?.[1];
    if (!cur || cur.c !== c) { if (cur) segs.push(cur); cur = { c, from: r.nth, to: r.nth, n: 1, o0: off, o1: off, lens: new Set([len]) }; }
    else { cur.to = r.nth; cur.n++; cur.o1 = off; cur.lens.add(len); }
  }
  if (cur) segs.push(cur);
  console.log(`${fam} ${mode}: ${rs.length} rows ${JSON.stringify(tally)}`);
  for (const s of segs) console.log(`   n ${s.from}..${s.to} (${s.n}): ${s.c}; offsets ${s.o0}..${s.o1}; lengths ${[...s.lens].join(",")}`);
  if (only) for (const r of rs.filter((r) => cls(r).startsWith(only)).slice(0, 3)) console.log(`   e.g. ${r.name}: ${r.fired} | ${r.before} | start ${r.start} st ${r.statusLive} | files before ${r.files0} | live ${JSON.stringify(r.live)} | log ${JSON.stringify(r.logLive)} | restart ${r.restart} ${r.statusAfter} ${JSON.stringify(r.after)} | again ${r.again} | sizes ${r.sizes0} -> ${r.sizes1}`);
}
