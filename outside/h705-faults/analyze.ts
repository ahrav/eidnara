// Reads the rows of the walks and prints one line for each, with the cells in which the told word and the store part.
import { readFileSync } from "node:fs";
const rows = readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
const only = process.argv[3];
const order = ["put", "correct", "capture", "erase", "start"];
rows.sort((a, b) => order.indexOf(a.op) - order.indexOf(b.op) || a.mode.localeCompare(b.mode) || a.nth - b.nth);
const count: Record<string, number> = {};
for (const r of rows) {
  const flags: string[] = [];
  const a = r.after ?? {}, g = r.again ?? {};
  const unavailableAfter = /unavailable/.test(a.find1 ?? "") || /unavailable|refused/.test(a.bind ?? "") || /unavailable/.test(a.read1 ?? "");
  if (r.error) flags.push("HARNESS-ERROR");
  if (!r.fired && r.mode !== "none") flags.push("not-reached");
  if (unavailableAfter) flags.push("STORE-UNAVAILABLE-AFTER-START");
  if (r.op === "put") {
    if (r.success && !unavailableAfter && a.n1 === 0) flags.push("TOLD-WRITTEN-AND-MISSING");
    if (!r.success && a.n1 >= 1) flags.push("untold-stands");
    if ((g.n1 ?? 0) > 1 || (a.n1 ?? 0) > 1) flags.push("TWICE");
  }
  if (r.op === "correct") {
    if (r.success && !unavailableAfter && !/^content/.test(a.read2 ?? "")) flags.push("TOLD-WRITTEN-AND-MISSING");
    if (r.success && !unavailableAfter && (a.n1 ?? 0) > 0) flags.push("OLD-TEXT-FOUND");
    if ((g.n2 ?? 0) > 1 || (a.n2 ?? 0) > 1) flags.push("TWICE");
  }
  if (r.op === "capture") {
    if (r.success && !unavailableAfter && a.n1 === 0 && (g.n1 ?? 0) === 0) flags.push("TAKEN-AND-MISSING");
    if (r.success && !unavailableAfter && a.n1 === 0 && (g.n1 ?? 0) >= 1) flags.push("taken-missing-until-offered-again");
    if ((g.n1 ?? 0) > 1 || (a.n1 ?? 0) > 1) flags.push("TWICE");
  }
  if (r.op === "erase") {
    const stands = (a.n1 ?? 0) > 0 || /^content/.test(a.read1 ?? "") || (a.files1 ?? []).length > 0;
    if (r.success && stands) flags.push(`DONE-AND-THE-WORDS-STAND(find ${a.n1}, read ${a.read1}, files ${(a.files1 ?? []).join(",")})`);
    if (!r.success && !unavailableAfter && /^content/.test(a.read1 ?? "")) flags.push("not-done-text-readable");
    if ((g.files1 ?? []).length > 0) flags.push(`WORDS-IN-FILES-BEHIND-SECOND-DONE(${g.files1.join(",")})`);
    if (g.erase && !/exit 0/.test(g.erase)) flags.push("NO-DONE-BEHIND-START");
  }
  if (r.op === "start") {
    if (!unavailableAfter && a.n1 !== 1) flags.push(`RULE-COUNT-${a.n1}`);
    if (!r.success) flags.push("start-said-no");
  }
  for (const f of flags) { const k = `${r.op}/${r.mode}/${f.replace(/\(.*/, "")}`; count[k] = (count[k] ?? 0) + 1; }
  if (only && !flags.some((f) => f.includes(only)) && only !== "all") continue;
  const told = (r.told ?? []).map((t: string) => t.replace(/\/data\/tsw\/tmp\/[^ ]*/g, "<root>")).join(" | ").slice(0, only ? 700 : 230);
  console.log(`${r.name} :: fired ${r.fired ?? "-"} :: told ${told} :: live ${r.live ? `${r.live.find1 ?? r.live.bind},r1=${r.live.read1 ?? "-"}${r.live.read2 ? ",r2=" + r.live.read2 : ""},st=${r.statusLive}` : "-"} :: ${r.putBack ? "put back " + r.putBack + " :: " : ""}restart ${r.restart} :: after ${a.find1 ?? a.bind},n1=${a.n1},n2=${a.n2},r1=${a.read1 ?? "-"}${a.read2 ? ",r2=" + a.read2 : ""},files1=${(a.files1 ?? []).length},st=${r.statusAfter} :: again ${JSON.stringify(g).slice(0, 260)} :: ${flags.join(" ") || "holds"}`);
}
console.log("\ncounts:", JSON.stringify(count, null, 1));
console.log("rows:", rows.length);
