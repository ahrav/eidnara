// Reads the rows of the read walks and prints the cells in which a start under one wrong read, or the start behind
// it, parts from what the store held.
import { readFileSync } from "node:fs";
const rows = readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
const only = process.argv[3];
rows.sort((a, b) => a.family.localeCompare(b.family) || a.mode.localeCompare(b.mode) || a.nth - b.nth);
const count: Record<string, number> = {};
const firedAt: Record<string, Record<string, number>> = {};
for (const r of rows) {
  const flags: string[] = [];
  const l = r.live ?? {}, a = r.after ?? {};
  const un = (x: any) => /unavailable/.test(x.find1 ?? "") || !!x.bind;
  if (r.error) flags.push("HARNESS-ERROR");
  if (!r.fired) flags.push("not-reached");
  const erased = r.family === "dbe";
  const wrong = (x: any) => {
    if (un(x)) return null;
    if (erased) return x.n1 > 0 || /^content/.test(x.read1 ?? "") || x.files1 > 0 ? `erased text: find ${x.n1}, read ${x.read1}, files ${x.files1}` : "";
    const bad: string[] = [];
    if (x.n1 !== 0) bad.push(`old text found ${x.n1}`);
    if (x.n2 !== 1) bad.push(`correction found ${x.n2}`);
    if (!/^changed/.test(x.read1 ?? "")) bad.push(`read of revision 1: ${x.read1}`);
    if (!/^content "the brindlemoor/.test(x.read2 ?? "")) bad.push(`read of revision 2: ${x.read2}`);
    return bad.join("; ");
  };
  if (r.fired) {
    if (un(l)) flags.push("live-refused"); else if (wrong(l)) flags.push(`LIVE-WRONG(${wrong(l)})`);
    if (un(a)) flags.push("REFUSED-BEHIND-THE-RESTART"); else if (wrong(a)) flags.push(`AFTER-WRONG(${wrong(a)})`);
    if (!/exit 0 ok=true/.test(r.start ?? "")) flags.push(`start-said(${r.start})`);
    const m = /off=(-?\d+)/.exec(r.fired); const k = `${r.family}/${r.mode}`;
    (firedAt[k] ??= {})[m ? m[1] : "?"] = ((firedAt[k] ??= {})[m ? m[1] : "?"] ?? 0) + 1;
  }
  const key = `${r.family}/${r.mode}/${flags.map((f) => f.replace(/\(.*/, "")).join("+") || "holds"}`;
  count[key] = (count[key] ?? 0) + 1;
  if (only === "all" || (only && flags.some((f) => f.includes(only)))) {
    console.log(`${r.name} :: fired ${r.fired} :: start ${r.start} :: live ${l.find1 ?? l.bind},n1=${l.n1},n2=${l.n2},r1=${l.read1},r2=${l.read2},files=${l.files1}/${l.files2},st=${r.statusLive} :: sizes ${r.sizes0} -> ${r.sizes1} :: restart ${r.restart} :: after ${a.find1 ?? a.bind},n1=${a.n1},n2=${a.n2},r1=${a.read1},r2=${a.read2},files=${a.files1}/${a.files2},st=${r.statusAfter} :: ${flags.join(" ")}${r.error ? " " + r.error.slice(0, 200) : ""}`);
    if (only !== "all") for (const x of [...(r.logLive ?? []), ...(r.logAfter ?? [])].slice(0, 4)) console.log("      log: " + x.slice(0, 420));
  }
}
console.log("\ncounts:", JSON.stringify(count, null, 1));
console.log("rows:", rows.length);
for (const k of Object.keys(firedAt)) console.log(k, "distinct offsets hit:", Object.keys(firedAt[k]).length);
