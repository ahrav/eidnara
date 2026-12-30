// Seat h342: two dumps of dump.ts laid side by side: bun cmp.ts <before.jsonl> <after.jsonl> [<detail-out>]
// Each row is labelled by whose names it holds: A (the workspace that is acted on), B (the neighbour), AB, or none.
// A name is the project's id, its path, a session id that the store roots at that path, a mark of the walk (zq1.. for A,
// zq2.. for B), and each mem_/dec_/stm_/anchor/src id that stands in a row with the project's scope id.
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
const [beforeFile, afterFile, detail] = process.argv.slice(2) as [string, string, string | undefined];
const S = "/data/tsw/tmp/h342.zRFFH2";
const P = {
    A: { id: process.env.H342_A_ID ?? "3f97a57599a61b19d2c0a6e84c9ee0803e057cf52727259b94a9d1303693ae6b", path: process.env.H342_A_PATH ?? `${S}/w/alpha`, mark: /zq1[a-z]\d+/ },
    B: { id: process.env.H342_B_ID ?? "46e2c391176e1f3f7578127eada15be048932f373e5a02ea1207027caefee416", path: process.env.H342_B_PATH ?? `${S}/w/beta`, mark: /zq2[a-z]\d+/ },
};
const read = (f: string): string[] => readFileSync(f, "utf8").split("\n").filter(Boolean);
const before = read(beforeFile);
const after = read(afterFile);
const all = [...new Set([...before, ...after])];
const ID = /\b(?:mem|dec|stm|anchor|anchorobj)_[0-9a-f]{32}\b|\bsrc(?:occ|desc|ev|ev-object):[0-9a-f]{64}(?::\d+)?/g;
function names(p: { id: string; path: string }): Set<string> {
    const out = new Set<string>([p.id, `${p.path}"`, `${p.path}/`, p.id.slice(0, 16)]);
    for (const line of all) {
        if (line.includes(`"project_root":"${p.path}"`)) {
            const s = /"session_id":"([^"]+)"/.exec(line)?.[1];
            if (s) out.add(s);
        }
        if (line.includes(p.id)) {
            for (const m of line.matchAll(ID)) out.add(m[0]);
            const s = /"session_id":"([^"]+)"/.exec(line)?.[1];
            if (s) out.add(s);
        }
    }
    return out;
}
const nA = names(P.A);
const nB = names(P.B);
const shared = [...nA].filter((n) => nB.has(n));
for (const n of shared) {
    nA.delete(n);
    nB.delete(n);
}
const holds = (line: string, set: Set<string>, mark: RegExp): boolean => mark.test(line) || [...set].some((n) => line.includes(n));
const label = (line: string): string => {
    const a = holds(line, nA, P.A.mark);
    const b = holds(line, nB, P.B.mark);
    return a && b ? "AB" : a ? "A" : b ? "B" : "none";
};
const sha = (lines: string[]): string => createHash("sha256").update(lines.join("\n")).digest("hex").slice(0, 16);
const view = (lines: string[], who: string): string[] => lines.filter((l) => label(l) === who);
const bs = new Set(before);
const as = new Set(after);
const gone = before.filter((l) => !as.has(l));
const came = after.filter((l) => !bs.has(l));
const tally = (lines: string[]): string => {
    const t: Record<string, number> = {};
    for (const l of lines) {
        const k = `${label(l)}:${(JSON.parse(l) as { t: string }).t}`;
        t[k] = (t[k] ?? 0) + 1;
    }
    return Object.entries(t).sort().map(([k, n]) => `${k}=${n}`).join(" ") || "-";
};
const out = {
    rows: `${before.length} -> ${after.length}`,
    B_rows: `${view(before, "B").length} sha ${sha(view(before, "B"))} -> ${view(after, "B").length} sha ${sha(view(after, "B"))}`,
    B_equal: sha(view(before, "B")) === sha(view(after, "B")),
    A_rows: `${view(before, "A").length} -> ${view(after, "A").length}`,
    AB_rows: `${view(before, "AB").length} -> ${view(after, "AB").length}`,
    shared_names: shared.length,
    gone: tally(gone),
    came: tally(came),
};
console.log(JSON.stringify(out, null, 1));
if (detail) writeFileSync(detail, [...gone.map((l) => `- [${label(l)}] ${l}`), ...came.map((l) => `+ [${label(l)}] ${l}`)].join("\n") + "\n");
