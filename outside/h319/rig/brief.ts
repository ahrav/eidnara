// Seat h319: the facts of a cell in brief, for laying cells side by side: bun brief.ts <cell>...
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h319.lLnvYC";
const cut = (t: unknown, n: number): string => { const s = (typeof t === "string" ? t : JSON.stringify(t ?? "")).replace(/\s+/g, " "); return s.length > n ? `${s.slice(0, n)}…[${s.length}]` : s; };
const AGENT = ["tamarisk", "wolfsbane", "orlaith", "moonrake"];
const TYPED = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor"];
for (const cell of process.argv.slice(2)) {
    const file = `${S}/out/${cell}.json`;
    if (!existsSync(file)) { console.log(`== ${cell}: no record`); continue; }
    const o = JSON.parse(readFileSync(file, "utf8"));
    const steps = (o.steps ?? []) as any[];
    const reqs = steps.flatMap((s) => ((s.modelWasSent ?? []) as any[]).map((q) => ({ ...q, session: s.session, step: s.step })));
    console.log(`== ${cell} | ${JSON.stringify(o.userFile).replace(/"\$schema":"[^"]*",?/, "").replace(/"history_summarizer":\{"model":"[^"]*"/, '"history_summarizer":{"model":M')} | ended ${o.ended ? "yes" : "NO"} turns ${o.turns ?? "?"}`);
    const sets: Record<string, number> = {};
    for (const q of reqs) { const k = (q.eidnaraTools ?? []).join(",") || "(none)"; sets[k] = (sets[k] ?? 0) + 1; }
    console.log(` tools: ${Object.entries(sets).map(([k, n]) => `${n}x[${k}]`).join("; ")} | system bytes ${[...new Set(reqs.map((q) => q.systemBytes))].slice(0, 4).join(",")}`);
    for (const s of steps.filter((s) => /tool write 1|correction by the tool|search 1|tool write 3/.test(String(s.step)))) console.log(` ${cut(String(s.step).replace(/\(.*/, ""), 28)}-> ${cut(s.answered, 250)}`);
    for (const label of ["s3", "s2", "s4"]) {
        const all = reqs.filter((q) => q.session === label);
        if (!all.length) continue;
        const w = new Set(all.flatMap((q) => String(q.blockHas ?? "").split(",").filter(Boolean)));
        console.log(` block ${label}: first ${all[0].blockBytes}b; typed[${TYPED.filter((x) => w.has(x)).join(",")}] agent[${AGENT.filter((x) => w.has(x)).join(",")}]; summary max ${Math.max(...all.map((q) => Number(q.summaryMarks ?? 0)))}; tags ${[...new Set(all.flatMap((q) => String(q.tags ?? "").split(",").filter(Boolean)))].join(",")}`);
    }
    console.log(` own calls: ${JSON.stringify(o.callsByCaller ?? {})}`);
    console.log(` fold at long turn ${o.fold?.foldedAtLongTurn}: ${cut((o.fold?.turns ?? []).map((t: any) => `${(t.requests ?? []).map((q: any) => `${Math.round(q.bytes / 1024)}k/s${q.summaryMarks}`).join("+")}${String(t.answerHead).startsWith("NO ANSWER") ? `!${cut(t.answerHead, 200)}` : ""}`), 700)}`);
    console.log(` rows: ${cut(o.rows, 500)}`);
    const told = [...new Set(steps.flatMap((s) => [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])]).filter((t: string) => !/^\[setStatus\]/.test(t)))];
    console.log(` told unasked (${told.length}): ${cut(told, 900)}`);
    const st = steps.find((s) => /^S1 \/eidnara-status/.test(String(s.step)));
    if (st) console.log(` status S1: ${cut(String(st.said).replace(/[\s\S]*### Memory Project/, "").replace(/### Model calls[\s\S]*/, ""), 520)}`);
    const li = steps.find((s) => /^S4 \/eidnara-memory-mark list$/.test(String(s.step)));
    if (li) console.log(` list S4: ${cut(li.said, 330)}`);
    if (o.pluginFinds) console.log(` plugin search: ${(o.pluginFinds as any[]).filter((f) => f.found).length}/10 ${(o.pluginFinds as any[]).map((f) => `${f.word}:${f.found ? "y" : "n"}`).join(" ")} | first: ${cut((o.pluginFinds as any[])[0]?.answer, 200)}`);
    for (const l of (o.toolMode ?? []) as any[]) console.log(` toolmode [${cut(l.name, 34)}]: tools[${(l.tools ?? []).join(",")}] found ${(l.finds ?? []).filter((f: any) => f.found).length}/${(l.finds ?? []).length} exit ${l.status} hello ${cut(l.hello, 90)} unlisted ${cut((l.unlisted ?? []).map((u: any) => u.answer), 120)} log ${cut(l.log, 260)}`);
    console.log(` gateway: ${((o.gatewayLines?.lines ?? []) as any[]).map((l) => `${cut(l.what, 22)}=>${cut(l.answered, 150)}`).join(" || ")} exit ${o.gatewayLines?.status} log ${cut(o.gatewayLines?.log, 200)}`);
    console.log(` seed: ${((o.seeding ?? []) as any[]).map((l) => `${l.status}:${cut(l.said, 130)}`).join(" || ")}`);
    const byWord = (o.store?.byWord ?? {}) as Record<string, Record<string, number>>;
    const tot = (w: string): string => { const e = Object.entries(byWord[w] ?? {}); const db = e.filter(([f]) => f.endsWith("store.db")).reduce((n, [, c]) => n + c, 0); const k = e.filter(([f]) => f.includes("kernel/")).reduce((n, [, c]) => n + c, 0); const other = e.filter(([f]) => !f.endsWith("store.db") && !f.includes("kernel/")).map(([f, c]) => `${f}=${c}`).join(","); return `${w}:${db}/${k}${other ? `/${other}` : ""}`; };
    console.log(` store words (store.db/kernel[/other]): ${["hollowmere", "gatewrit", "captoffer", "seedmark", "toolwrit", "saltmarsh", ...AGENT, ...TYPED, "SUMMARY-H319", "PICOMPACT-H319", "OCCOMPACT-H319"].map(tot).join(" ")}`);
    const t = (o.store?.tables ?? {}) as Record<string, Record<string, number>>;
    const sd = t["eidnara/context/store.db"] ?? {}; const ks = t["eidnara/context/kernel/kernel.sqlite"] ?? {};
    console.log(` tables: store.db capture_jobs=${sd.memory_capture_jobs ?? 0} history_segments=${sd.history_segments ?? 0} notes=${sd.notes ?? 0} tags=${sd.tags ?? 0} user_hints=${sd.user_hints ?? 0} pass_trace=${sd.pass_trace ?? 0} | kernel commit_log=${ks.commit_log ?? 0} object_registry=${ks.object_registry ?? 0} decisions=${ks.decisions ?? 0} observations=${ks.observations ?? 0} use_outcomes=${ks.use_outcomes ?? 0} | files ${Object.keys(t).length}`);
    console.log(` doctor warn/fail: ${cut(String(o.doctor ?? "").split("\n").filter((l: string) => /WARN|FAIL|Memory switches|disabled|Summary/.test(l)).join(" ## "), 700)}`);
}
