// Seat h319: the facts of one cell's record that the matrix cites, in short: bun facts.ts <cell>...
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h319.lLnvYC";
const cut = (t: unknown, n: number): string => {
    const s = (typeof t === "string" ? t : JSON.stringify(t ?? "")).replace(/\s+/g, " ");
    return s.length > n ? `${s.slice(0, n)}…[${s.length}]` : s;
};
const AGENT = ["tamarisk", "wolfsbane", "orlaith", "moonrake"]; // written by the agent's tools
const TYPED = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor"]; // typed by the person
const MARKS = ["hollowmere", "gatewrit", "captoffer", "seedmark", "toolwrit", "saltmarsh"];
for (const cell of process.argv.slice(2)) {
    const file = `${S}/out/${cell}.json`;
    if (!existsSync(file)) {
        console.log(`== ${cell}: no record`);
        continue;
    }
    const o = JSON.parse(readFileSync(file, "utf8"));
    const steps = (o.steps ?? []) as any[];
    const reqs = steps.flatMap((s) => ((s.modelWasSent ?? []) as any[]).map((q) => ({ ...q, session: s.session, step: s.step })));
    console.log(`== ${cell} | user file: ${JSON.stringify(o.userFile).replace(/"\$schema":"[^"]*",?/, "")} | began ${o.began} ended ${o.ended ?? "NOT ENDED"} turns ${o.turns ?? "?"}`);
    // tool access: the sets of Eidnara's tools that the conversation requests carried
    const sets: Record<string, number> = {};
    for (const q of reqs) sets[(q.eidnaraTools ?? []).join(",") || "(none)"] = (sets[(q.eidnaraTools ?? []).join(",") || "(none)"] ?? 0) + 1;
    console.log(`TOOLS in ${reqs.length} conversation requests: ${Object.entries(sets).map(([k, n]) => `${n}x [${k}]`).join("; ")}`);
    const system = [...new Set(reqs.map((q) => q.systemBytes))];
    console.log(`SYSTEM bytes (distinct): ${system.slice(0, 6).join(",")} systemHas: ${[...new Set(reqs.map((q) => q.systemHas).filter(Boolean))].join("|")}`);
    // memory writes
    for (const s of steps.filter((s) => /tool write|correction by the tool|search 1/.test(String(s.step)))) console.log(`WRITE ${cut(s.step, 60)} -> ${cut(s.answered, 330)}`);
    // what a new session is given
    for (const label of ["s3", "s3b", "s2", "s4", "s5"]) {
        const first = reqs.find((q) => q.session === label);
        const all = reqs.filter((q) => q.session === label);
        if (!first) continue;
        const blockWords = new Set(all.flatMap((q) => String(q.blockHas ?? "").split(",").filter(Boolean)));
        console.log(`BLOCK ${label}: first request ${first.blockBytes}b at ${first.blockAt || "-"} has [${first.blockHas}]; over ${all.length} requests the block held typed [${TYPED.filter((w) => blockWords.has(w)).join(",")}] agent-written [${AGENT.filter((w) => blockWords.has(w)).join(",")}]; summary marks max ${Math.max(...all.map((q) => Number(q.summaryMarks ?? 0)))}`);
    }
    const s4 = reqs.find((q) => q.session === "s4");
    if (s4?.block) console.log(`BLOCK s4 text: ${cut(s4.block, 1100)}`);
    // the product's own calls
    console.log(`OWN CALLS by caller: ${JSON.stringify(o.callsByCaller ?? {})} bytes ${JSON.stringify(o.bytesByCaller ?? {})}`);
    console.log(`FOLD: summary first stood at long turn ${o.fold?.foldedAtLongTurn}; long turns: ${cut((o.fold?.turns ?? []).map((t: any) => `${(t.requests ?? []).map((q: any) => `${q.bytes}b/s${q.summaryMarks}`).join("+")}${String(t.answerHead).startsWith("NO ANSWER") ? `!${cut(t.answerHead, 160)}` : ""}`), 900)}`);
    console.log(`ROWS: ${cut(o.rows, 900)}`);
    // what the person was told
    const told = [...new Set(steps.flatMap((s) => [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])]).filter((t: string) => !/^\[setStatus\]/.test(t)))];
    console.log(`TOLD unasked (${told.length} distinct): ${cut(told, 1300)}`);
    for (const s of steps.filter((s) => /eidnara-status/.test(String(s.step)) && /^S[14] /.test(String(s.step)))) console.log(`STATUS ${s.step}: ${cut(String(s.said).replace(/[\s\S]*### Memory Project/, "### Memory Project"), 700)}`);
    for (const s of steps.filter((s) => /S4 \/eidnara-memory-mark list$/.test(String(s.step)))) console.log(`LIST ${s.step}: ${cut(s.said, 900)}`);
    if (o.pluginFinds) console.log(`PLUGIN SEARCH: ${(o.pluginFinds as any[]).filter((f) => f.found).length} of ${(o.pluginFinds as any[]).length} questions found their word; ${(o.pluginFinds as any[]).map((f) => `${f.word}:${f.found ? "y" : "n"}(${f.results})`).join(" ")}; first answer: ${cut((o.pluginFinds as any[])[0]?.answer, 420)}`);
    for (const l of (o.toolMode ?? []) as any[]) {
        console.log(`TOOLMODE ${l.name}: hello ${cut(l.hello, 160)} | tools [${(l.tools ?? []).join(",")}] | listing ${cut(l.listing, 300)} | marked find ${cut(l.markedFind, 260)} | unlisted ${cut(l.unlisted, 900)} | finds found ${(l.finds ?? []).filter((f: any) => f.found).length} of ${(l.finds ?? []).length} (${(l.finds ?? []).map((f: any) => `${f.word}:${f.found ? "y" : "n"}`).join(" ")}) | exit ${l.status} | log ${cut(l.log, 500)}`);
        const kinds = (l.finds ?? []).flatMap((f: any) => (f.reads ?? []).map((r: any) => `${r.sourceKind}/${r.label ?? r.readLabel ?? "-"}`));
        if (kinds.length) console.log(`TOOLMODE ${l.name}: reads by source kind/label: ${JSON.stringify(kinds.reduce((m: Record<string, number>, k: string) => ((m[k] = (m[k] ?? 0) + 1), m), {}))}`);
    }
    for (const l of (o.gatewayLines?.lines ?? []) as any[]) console.log(`GATEWAY ${l.what}: ${cut(l.answered, 520)}`);
    if (o.gatewayLines) console.log(`GATEWAY exit ${o.gatewayLines.status} log ${cut(o.gatewayLines.log, 400)}`);
    for (const l of (o.seeding ?? []) as any[]) console.log(`SEED ${l.what}: status ${l.status} markerStood ${l.markerStood ?? ""} said ${cut(l.said, 300)}`);
    const byWord = (o.store?.byWord ?? {}) as Record<string, Record<string, number>>;
    console.log(`STORE words by file (count): ${[...MARKS, ...AGENT, ...TYPED, "SUMMARY-H319", "PICOMPACT-H319", "OCCOMPACT-H319"].map((w) => `${w}:{${Object.entries(byWord[w] ?? {}).map(([f, n]) => `${f.replace("eidnara/context/", "")}=${n}`).join(",")}}`).join(" ")}`);
    console.log(`STORE tables: ${cut(o.store?.tables, 1500)}`);
    console.log(`DOCTOR: ${cut(o.doctor, 900)}`);
    if (o.piSessions) console.log(`PI SESSION FILES: ${cut((o.piSessions as any[]).map((p) => ({ bytes: p.bytes, types: p.types })), 700)}`);
}
