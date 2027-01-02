// The table of the sync walks: one line for each operation and fault, from the rows of walk.ts.
//   bun summary.ts <rows of the eio cases> <rows of the lie cases and of `first`> [<rows of `stop`>]
import { readFileSync } from "node:fs";
const load = (p: string) => readFileSync(p, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
const eio = load(process.argv[2]).filter((r) => r.mode === "eio");
const rest = load(process.argv[3]);
const stop = process.argv[4] ? load(process.argv[4]) : [];
const rows = [...eio, ...rest.filter((r) => r.mode === "lie" || r.op === "first"), ...stop];
const ops = ["put", "correct", "capture", "erase", "start", "first", "stop"];
const un = (x: any) => !x || /unavailable/.test(x.find1 ?? "") || !!x.bind;
console.log("| operation | fault | cases | reached | told a success | told no success first | behind the start: as told | behind the start: store refused | told success and not true | an effect twice |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
const files: Record<string, number> = {};
for (const op of ops) for (const mode of ["eio", "lie"]) {
  const rs = rows.filter((r) => r.op === op && r.mode === mode);
  if (!rs.length) continue;
  const reached = rs.filter((r) => r.fired);
  let success = 0, noFirst = 0, asTold = 0, refused = 0, untrue = 0, twice = 0;
  const untrueNames: string[] = [];
  for (const r of reached) {
    const f = /^\w+ (\S+)/.exec(r.fired)?.[1] ?? "?";
    const cls = f.replace(/^eidnara\/context\//, "").replace(/\.inspect-[^/]+/, ".inspect-N");
    files[`${cls}`] = (files[`${cls}`] ?? 0) + 1;
    const a = r.after ?? {}, g = r.again ?? {};
    const firstTold = (r.told ?? [])[0] ?? "";
    const firstOk = /-> (written|taken|exit 0)/.test(firstTold);
    if (r.success) success++;
    if (!firstOk) noFirst++;
    if (un(a)) { refused++; continue; }
    let ok = true;
    if (op === "put") { if (r.success && a.n1 !== 1) ok = false; if ((g.n1 ?? 0) > 1) twice++; }
    if (op === "first") { if (!/^written/.test(g.sent ?? "") || g.n1 !== 1) ok = false; }
    if (op === "correct") { if (r.success && !/^content/.test(a.read2 ?? "")) ok = false; if ((g.n2 ?? 0) > 1) twice++; }
    if (op === "capture") { if ((g.n1 ?? 0) > 1 || (a.n1 ?? 0) > 1) twice++; if (r.success && a.n1 === 0 && (g.n1 ?? 0) === 0) ok = false; }
    if (op === "erase") { if (r.success && (a.n1 > 0 || /^content/.test(a.read1 ?? "") || (a.files1 ?? []).length > 0)) ok = false; }
    if (op === "start") { if (a.n1 !== 1 || !/^content/.test(a.read1 ?? "")) ok = false; }
    if (op === "stop") { if (a.n1 !== 1 || !/^content/.test(a.read1 ?? "") || !/given out/.test(a.waiting ?? "")) ok = false; }
    if (ok) asTold++; else { untrue++; untrueNames.push(r.name); }
  }
  console.log(`| ${op} | ${mode} | ${rs.length} | ${reached.length} | ${success} | ${noFirst} | ${asTold} | ${refused} | ${untrue}${untrueNames.length ? " (" + untrueNames.join(", ") + ")" : ""} | ${twice} |`);
}
console.log("\nthe files whose sync was faulted, by name (cases):");
for (const [k, v] of Object.entries(files).sort((a, b) => b[1] - a[1])) console.log(`  ${v}  ${k}`);
