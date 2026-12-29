// killsum.ts: one line a kill trial and stage, from report.ts
import { spawnSync } from "node:child_process";
const S = "/data/tsw/tmp/h227.VVhLF8";
const trials = process.argv.slice(2);
for (const n of trials) {
    for (const stage of ["killed", "restarted", "resent"]) {
        const out = spawnSync("bun", [`${S}/lab/report.ts`, `k${n}-${stage}`, `k${n}`], { encoding: "utf8" }).stdout;
        const lines = out.split("\n").filter((l) => l.startsWith(`k${n}\t`));
        const cell = (kind: string) => {
            const f = (lines.find((l) => l.split("\t")[1] === kind) ?? "").split("\t");
            return `${(f[4] ?? "?").replace(/ cited:\[[^\]]*\]/, (m) => (m.includes("mem_") ? " cited" : " uncited"))} ${f[6] ?? ""}`;
        };
        const store = ((lines[0] ?? "").split("\t")[5] ?? "").replace("store-rows-of-session:", "");
        const counts = out.split("\n").find((l) => l.startsWith("{")) ?? "";
        console.log(`k${n}-${stage}\tRULE ${cell("rule")}\tPLAIN ${cell("plain")}\tSTORE ${store.length > 30 ? "rows-stand" : store}\t${counts}`);
    }
}
