// killsum4.ts: one line a kill trial of the third lab and stage, from report.ts, with the search files named
import { spawnSync } from "node:child_process";
const S = "/data/tsw/tmp/h227.VVhLF8";
for (const n of process.argv.slice(2)) {
    for (const stage of ["killed", "restarted", "resent"]) {
        const out = spawnSync("bun", [`${S}/lab/report.ts`, `r5-kk${n}-${stage}`, `kk${n}`], { encoding: "utf8" }).stdout
            .replaceAll(/search-families\/[0-9a-f]*\/search\//g, "family:")
            .replaceAll(/lifecycle\/generations\/[0-9a-f]*\//g, "seed:");
        const lines = out.split("\n").filter((l) => l.startsWith(`kk${n}\t`));
        const cell = (kind: string) => {
            const f = (lines.find((l) => l.split("\t")[1] === kind) ?? "").split("\t");
            return `${(f[4] ?? "?").replace(/ cited:\[[^\]]*\]/, (m) => (m.includes("mem_") ? " cited" : " uncited"))} ${f[6] ?? ""}`;
        };
        const store = ((lines[0] ?? "").split("\t")[5] ?? "").replace("store-rows-of-session:", "");
        console.log(`kk${n}-${stage}\tRULE ${cell("rule")}\tPLAIN ${cell("plain")}\tSTORE ${store.length > 30 ? "rows-stand" : store}`);
    }
}
