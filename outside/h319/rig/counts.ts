// Seat h319: counts over every day record: bun counts.ts
import { readdirSync, readFileSync } from "node:fs";
const dir = "/data/tsw/tmp/h319.lLnvYC/out";
const AGENT = ["tamarisk", "wolfsbane", "orlaith", "moonrake"];
const c: Record<string, number> = {};
const add = (k: string, n = 1): void => { c[k] = (c[k] ?? 0) + n; };
const seen: Record<string, Set<string>> = {};
const note = (k: string, v: string): void => { (seen[k] ??= new Set()).add(v); };
for (const f of readdirSync(dir).filter((f) => /^(pi|oc|pi18)-(ship|nosum|capoff|compoff|memoff|alloff)-[rt]\d\.json$/.test(f))) {
    const o = JSON.parse(readFileSync(`${dir}/${f}`, "utf8"));
    const build = /-t\d/.test(f) ? "tip" : "release";
    const variant = f.split("-")[1] as string;
    add(`days ${build}`);
    const reqs = ((o.steps ?? []) as any[]).flatMap((s) => ((s.modelWasSent ?? []) as any[]).map((q) => ({ ...q, session: s.session, step: s.step })));
    const later = reqs.filter((q) => ["s3", "s3b", "s2", "s4", "s5"].includes(q.session));
    add(`later-session requests ${build}`, later.length);
    add(`later-session requests with a block ${build}`, later.filter((q) => q.blockBytes > 0).length);
    add(`later-session requests whose block holds an agent-written word ${build}`, later.filter((q) => AGENT.some((w) => String(q.blockHas).includes(w))).length);
    for (const s of (o.steps ?? []) as any[]) if (/tool write [12]|correction by the tool/.test(String(s.step))) { add(`memory tool writes ${build} ${variant}`); const a = String(s.answered); add(`memory tool writes ${build} ${variant}: ${/"outcome":"applied"/.test(a) ? "applied" : /Memory is disabled/.test(a) ? "Error: Memory is disabled" : /NO SUCH TOOL/.test(a) ? "no such tool" : "other"}`); if (/"outcome":"applied"/.test(a)) note("served", /"served":"([a-z_]+)"/.exec(a)?.[1] ?? "?"); }
    for (const l of (o.toolMode ?? []) as any[]) {
        add(`tool-mode launches ${build}`);
        note("tool-mode tools", (l.tools ?? []).join(","));
        note("tool-mode listing", String(l.listing));
        for (const u of (l.unlisted ?? []) as any[]) { add(`calls of unlisted tools ${build}`); note("unlisted answer", String(u.answer)); }
        note("marked find", String(l.markedFind).replace(/call-\d+/, "call-N"));
        note("tool-mode exit", String(l.status));
    }
    for (const l of (o.gatewayLines?.lines ?? []) as any[]) { const k = String(l.what).slice(0, 40); note(`gateway ${k}`, String(l.answered).replace(/"handle":"[0-9a-f]+"/, '"handle":"H"').replace(/mem_[0-9a-f]+/g, "mem_X").replace(/"revision":\d+/g, '"revision":N').slice(0, 260)); }
    for (const l of (o.seeding ?? []) as any[]) note(`seed ${String(l.what).slice(0, 38)} (${variant})`, `${l.status}:${String(l.said).replace(/mem_[0-9a-f]+/g, "mem_X").replace(/\/data\S+/g, "PATH").slice(0, 120)}`);
    const bw = (o.store?.byWord ?? {}) as Record<string, Record<string, number>>;
    for (const w of ["hollowmere", "gatewrit", "captoffer", "toolwrit"]) add(`files under the data root that hold ${w}`, Object.keys(bw[w] ?? {}).length);
    add(`files under the data root that hold seedmark (${build})`, Object.keys(bw.seedmark ?? {}).length);
}
for (const k of Object.keys(c).sort()) console.log(`${c[k]}\t${k}`);
for (const k of Object.keys(seen).sort()) console.log(`${k}: ${[...(seen[k] as Set<string>)].map((v) => v.slice(0, 330)).join("  ||  ")}`);
