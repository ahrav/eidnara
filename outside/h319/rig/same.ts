// Seat h319: two runs of the cells laid against each other, figure by figure: bun same.ts <suffix a> <suffix b>
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h319.lLnvYC";
const [a, b] = process.argv.slice(2) as [string, string];
const AGENT = ["tamarisk", "wolfsbane", "orlaith", "moonrake"];
const strip = (t: unknown): string => JSON.stringify(t ?? "").replace(/\\+"/g, "\"").replace(/"handle":"[0-9a-f]+"/g, "\"handle\":\"H\"").replace(/"message":"[0-9a-f]{8}"/g, "\"message\":\"M\"").replace(/msg_[A-Za-z0-9]+/g, "msg_X").replace(/err_[0-9a-f]+/g, "err_X").replace(/"timestamp":\d+/g, "\"timestamp\":T").replace(/Dec 30, 2026, \d+:\d+ [AP]M/g, "DATE").replace(/mem_[0-9a-f]{32}/g, "mem_X").replace(/"handle":"[0-9a-f]+"/g, '"handle":"H"').replace(/ses_[A-Za-z0-9]+/g, "ses_X").replace(/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g, "UUID").replace(/"duration_us":\d+|"wait_us":\d+/g, "").replace(/(pi|oc)-[a-z]+-[rt]\d/g, "CELL").replace(/\/h2\//g, "/h/").replace(/\/i2\//g, "/i/").replace(/\d\d:\d\d(:\d\d)?( [AP]M)?/g, "TIME").replace(/sampled \d+ s ago/g, "sampled N s ago");
function print(o: any): Record<string, string> {
    const steps = (o.steps ?? []) as any[];
    const reqs = steps.flatMap((s) => ((s.modelWasSent ?? []) as any[]).map((q) => ({ ...q, session: s.session })));
    const f: Record<string, string> = {};
    const sets: Record<string, number> = {};
    for (const q of reqs) { const k = (q.eidnaraTools ?? []).join(",") || "(none)"; sets[k] = (sets[k] ?? 0) + 1; }
    f.tools = JSON.stringify(sets);
    f.systemBytes = [...new Set(reqs.map((q) => q.systemBytes))].join(",");
    for (const s of steps.filter((s) => /tool write|correction by the tool|search [123]|typed rule|typed correction|next morning|last session/.test(String(s.step)))) f[`answer: ${String(s.step).slice(0, 44)}`] = strip(String(s.answered).slice(0, 900));
    for (const label of ["s1", "s3", "s3b", "s2", "s4", "s5"]) {
        const all = reqs.filter((q) => q.session === label);
        f[`requests ${label}`] = String(all.length);
        f[`block ${label}`] = all.map((q) => `${q.blockBytes}[${q.blockHas}]`).join(" ");
        f[`summary ${label}`] = all.map((q) => q.summaryMarks).join(",");
        f[`tags ${label}`] = [...new Set(all.flatMap((q) => String(q.tags ?? "").split(",")))].sort().join(",");
        f[`hint ${label}`] = all.map((q) => q.hintBytes).join(",");
    }
    f.blockText = strip(String(reqs.filter((q) => q.session === "s4")[0]?.block ?? "").split("\n").sort().join("\n"));
    f.blockOrder = strip(reqs.filter((q) => q.session === "s4")[0]?.block ?? "");
    f.calls = JSON.stringify(o.callsByCaller ?? {});
    f.fold = String(o.fold?.foldedAtLongTurn);
    f.rows = strip(o.rows);
    f.told = strip([...new Set(steps.flatMap((s) => [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])]).filter((t: string) => !/^\[setStatus\]/.test(t)))]);
    for (const s of steps.filter((s) => /eidnara-status|memory-mark list/.test(String(s.step)))) f[`said: ${s.step}`] = strip(String(s.said).replace(/### Module Cache[\s\S]*?### Memory Project/, "").replace(/### Model calls[\s\S]*/, "").slice(0, 1600));
    f.pluginFinds = ((o.pluginFinds ?? []) as any[]).map((p) => `${p.word}:${p.found ? "y" : "n"}/${p.results}`).join(" ");
    for (const l of (o.toolMode ?? []) as any[]) f[`toolmode ${String(l.name).slice(0, 30)}`] = strip({ tools: l.tools, listing: l.listing, marked: l.markedFind, unlisted: l.unlisted, status: l.status, finds: (l.finds ?? []).map((x: any) => `${x.word}:${x.found ? "y" : "n"}/${x.results}/${(x.reads ?? []).map((r: any) => `${r.sourceKind}.${r.label}.${r.readLabel}`).join("+")}`) });
    f.gateway = strip(((o.gatewayLines?.lines ?? []) as any[]).map((l) => `${l.what}=>${l.answered}`));
    f.seeding = strip(((o.seeding ?? []) as any[]).map((l) => `${l.status}:${l.said}`));
    const bw = (o.store?.byWord ?? {}) as Record<string, Record<string, number>>;
    f.storeWords = Object.keys(bw).sort().map((w) => `${w}:${Object.entries(bw[w] as Record<string, number>).filter(([p]) => /store\.db$|kernel\.sqlite$/.test(p)).map(([p, n]) => `${p.split("/").pop()}=${n}`).join(",")}`).join(" ");
    f.tables = strip(o.store?.tables);
    f.doctor = strip(String(o.doctor ?? "").split("\n").filter((l: string) => /WARN|FAIL|Memory switches|Summary/.test(l)).join("|"));
    f.turns = String(o.turns);
    return f;
}
let same = 0; let differ = 0;
for (const v of ["ship", "nosum", "capoff", "compoff", "memoff", "alloff"]) for (const h of ["pi", "oc"]) {
    const fa = `${S}/out/${h}-${v}-${a}.json`; const fb = `${S}/out/${h}-${v}-${b}.json`;
    if (!existsSync(fa) || !existsSync(fb)) { console.log(`${h}-${v}: a record is missing`); continue; }
    const pa = print(JSON.parse(readFileSync(fa, "utf8"))); const pb = print(JSON.parse(readFileSync(fb, "utf8")));
    const keys = [...new Set([...Object.keys(pa), ...Object.keys(pb)])];
    const d = keys.filter((k) => pa[k] !== pb[k]);
    same += keys.length - d.length; differ += d.length;
    console.log(`${h}-${v}: ${keys.length - d.length} of ${keys.length} figures alike${d.length ? `; differ: ${d.map((k) => { const x = pa[k] ?? "(absent)"; const y = pb[k] ?? "(absent)"; let i = 0; while (i < x.length && x[i] === y[i]) i++; return `[${k}] ${a}: …${x.slice(Math.max(0, i - 40), i + 150)} | ${b}: …${y.slice(Math.max(0, i - 40), i + 150)}`; }).join(" ;; ")}` : ""}`);
}
console.log(`TOTAL ${a} against ${b}: ${same} figures alike, ${differ} differ`);
