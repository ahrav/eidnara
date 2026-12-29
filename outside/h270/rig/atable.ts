// Seat h270: the acts of a cell, one line an ask. bun atable.ts <cell>...
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h270.MAVagl";
for (const cell of process.argv.slice(2)) {
    const o = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8")) as { steps: Array<Record<string, any>> };
    console.log(`== ${cell}`);
    for (const s of o.steps) {
        if (!s.surface && !s.identity && !s.error) continue;
        const last = (s.requests ?? []).at(-1);
        const flags = s.surface === "gateway" ? `finds:${s.has}` : s.surface ? `block:${last?.blockHas ?? "?"} search:${last?.lastToolHas ?? "?"} list:${s.listHas ?? "?"}` : "";
        const proj = String(s.statusProject ?? "").replaceAll(`${S}/w/${cell}/`, "").replaceAll(`${S}/w/${cell}`, ".");
        console.log(`${s.step.replace(`${cell}-`, "").padEnd(28)} ${String(s.surface ?? "").padEnd(8)} ${flags.padEnd(36)} ${proj} ${s.identity ? String(s.identity).replaceAll(`${S}/w/${cell}/`, "").replaceAll(`${S}/w/${cell}`, ".").replace("fatal: not a git repository (or any parent up to mount point /data)", "no repository") : ""} ${s.error ? `ERROR ${String(s.error).slice(0, 200)}` : ""}`);
    }
}
