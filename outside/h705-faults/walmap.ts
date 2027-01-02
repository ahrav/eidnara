// The map of the wal family: for each read of the log inside the start, what the start and the start behind it gave.
import { readFileSync } from "node:fs";
const rows = readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l)).filter((r) => r.family === "wal");
rows.sort((a, b) => a.mode.localeCompare(b.mode) || a.nth - b.nth);
const cls = (r: any) => {
  if (r.error) return "E";
  if (!r.fired) return "-";
  const lu = /unavailable/.test(r.live?.find1 ?? "") || r.live?.bind, au = /unavailable/.test(r.after?.find1 ?? "") || r.after?.bind;
  const ok = (x: any) => x && x.n1 === 0 && x.n2 === 1;
  if (au) return "X";
  if (lu) return "r";
  return ok(r.live) && ok(r.after) ? "." : "?";
};
for (const m of ["rzero", "reio"]) {
  const rs = rows.filter((r) => r.mode === m);
  const segs: any[] = [];
  let cur: any = null;
  for (const r of rs) {
    const c = cls(r), off = /off=(\d+)/.exec(r.fired || "")?.[1], len = /(\d+) bytes/.exec(r.fired || "")?.[1];
    if (!cur || cur.c !== c) { if (cur) segs.push(cur); cur = { c, from: r.nth, to: r.nth, n: 1, o0: off, o1: off, lens: new Set([len]) }; }
    else { cur.to = r.nth; cur.n++; cur.o1 = off; cur.lens.add(len); }
  }
  if (cur) segs.push(cur);
  const tally: Record<string, number> = {};
  for (const r of rs) tally[cls(r)] = (tally[cls(r)] ?? 0) + 1;
  console.log(m, rs.length, "rows", JSON.stringify(tally));
  for (const s of segs) console.log(`  n ${s.from}..${s.to} (${s.n} rows): ${s.c}  offsets ${s.o0}..${s.o1} lengths ${[...s.lens].join(",")}`);
}
const x = rows.filter((r) => cls(r) === "X");
console.log("X rows:", x.length, "sizes:", [...new Set(x.map((r) => `${r.sizes0} -> ${r.sizes1}`))].slice(0, 4).join(" || "));
const q = rows.filter((r) => cls(r) === "?");
for (const r of q.slice(0, 5)) console.log("?", r.name, r.fired, JSON.stringify(r.live), JSON.stringify(r.after));
