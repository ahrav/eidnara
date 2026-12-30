// Seat h299: one run's record as lines a person can read: bun show.ts <run> [full]
// For each epoch: the name in force, what the person was told, and for each made-up word where it stood: the stores
// (owner by scope, or its queue), the block of the first and the last request, the list, the search, the direct read.
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h299.VbNU";
const [runName, full] = process.argv.slice(2);
const o = JSON.parse(readFileSync(`${S}/${process.env.OUT ?? "out"}/${runName}.json`, "utf8")) as { title: string; epochs: Array<Record<string, any>> };
const cut = (t: unknown, n: number): string => String(t ?? "").replace(/\n/g, " | ").slice(0, n);
console.log(`# ${runName}: ${o.title}`);
for (const e of o.epochs) {
    const name = e.who !== null && e.who !== undefined ? `${JSON.stringify(e.fileName)} WHO=${e.who}` : e.fileName === "{env:EIDNARA_WHO}" ? `${JSON.stringify(e.fileName)} WHO unset` : JSON.stringify(e.fileName);
    console.log(`\n== ${e.tag} ${e.harness} name=${name}${e.hold ? " summarizer-off" : ""} session=${e.session} (${String(e.sessionId).slice(0, 14)}) root=${e.root} ${e.started}-${e.ended ?? "?"}${e.error ? ` ERROR ${cut(e.error, 500)}` : ""}`);
    if (e.daemonSaid) console.log(`   daemon: ${cut(e.daemonSaid, 160)}`);
    if ((e.told ?? []).length > 0) console.log(`   told: ${cut(JSON.stringify(e.told), full ? 3000 : 700)}`);
    if (e.statusLine) console.log(`   status line: ${e.statusLine}`);
    for (const a of e.acts ?? []) {
        if (a.act === "read") {
            const b = (x: any): string => (x ? `${x.has ? "block" : "no block"}[${x.marks.join(",")}] own[${x.ownMarks.join(",")}] outside[${x.outsideMarks.join(",")}]` : "none");
            console.log(`   read ${a.at}: Memories=${a.memories} listed=${a.listCount} waiting=${a.waiting} list[${a.list.join(",")}] search[${a.search.join(",")}] direct[${a.direct.join(",")}] first:${b(a.firstBlock)} last:${b(a.lastBlock)}`);
            const statusTail = String(a.status).split("\n").filter((l: string) => /Memor|wait|Capture|capture|principal|name|Unavailable|off/i.test(l)).join(" | ");
            console.log(`      status: ${cut(statusTail, full ? 2500 : 600)}`);
            if (full) {
                console.log(`      list: ${cut(a.listText, 1500)}`);
                console.log(`      search: ${cut(a.searchText, 900)}`);
                console.log(`      direct: ${cut(a.directText, 900)}`);
                console.log(`      block: ${cut(a.lastBlock?.text, 1200)}`);
            }
        } else if (a.act === "status") {
            const statusTail = String(a.status).split("\n").filter((l: string) => /Memor|wait|Capture|capture|principal|name|Unavailable|off|drop/i.test(l)).join(" | ");
            console.log(`   status ${a.at}: waiting=${a.waiting} ${cut(statusTail, full ? 2500 : 700)}`);
        } else if (a.act === "del") {
            console.log(`   del ${a.at} target=${a.target}: ${cut(a.answer, full ? 2500 : 500)}`);
            console.log(`      told: ${cut(JSON.stringify(a.told), 900)}`);
            console.log(`      before: ${JSON.stringify(a.before)}`);
            console.log(`      behind: ${JSON.stringify(a.behind)}`);
        } else console.log(`   ${a.act} ${a.at}: ${cut(JSON.stringify({ ...a, act: undefined, at: undefined }), full ? 2000 : 420)}`);
    }
    const held = (e.disk?.held ?? []).filter((h: any) => h.decisions.length > 0 || h.jobs.length > 0 || Object.keys(h.elsewhere).length > 0);
    for (const h of held)
        console.log(`   disk ${h.mark}: ${h.decisions.filter((d: any) => d.id.startsWith("mem_")).map((d: any) => `${d.kind} owner=${d.owner}${d.live ? "" : " (ended)"}`).join("; ") || "no memory"}${h.jobs.length ? ` | jobs: ${h.jobs.map((j: any) => `${j.queue.slice(9)}/${j.harness}:${j.state}`).join(", ")}` : ""}${Object.keys(h.elsewhere).length ? ` | also in ${Object.entries(h.elsewhere).map(([k, v]) => `${k}:${v}`).join(",")}` : ""}`);
    console.log(`   queues: ${(e.disk?.queues ?? []).map((q: any) => `${String(q.queue).slice(9)}/${q.harness}/${String(q.session).slice(0, 14)} wait=${q.waiting} done=${q.done} abandoned=${q.abandoned}${q.errors ? ` err=${q.errors}` : ""}`).join("; ")}`);
    console.log(`   export: ${JSON.stringify(e.exported)}`);
}
