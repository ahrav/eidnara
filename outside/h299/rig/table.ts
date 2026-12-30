// Seat h299: one line a made-up word for every run of a round: bun table.ts [out dir name]
// <word> [kind, the epoch it was typed in and the name the harness ran under] owner on disk at the story's end |
// for each epoch with a read: the readers that held it (B block, L list, S search, D direct read by id, H the request's
// history outside the block). Then the queues that still hold waiting rows at the end, and the notices.
import { readdirSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h299.VbNU";
const dir = `${S}/${process.argv[2] ?? "out"}`;
const KIND: Record<string, string> = { c: "statement", w: "waiting", n: "note", say: "history", q: "last-typed" };
for (const file of readdirSync(dir).filter((f) => /^s\d+[a-z]?-.*\.json$/.test(f)).sort()) {
    const o = JSON.parse(readFileSync(`${dir}/${file}`, "utf8")) as { run: string; title: string; epochs: Array<Record<string, any>> };
    console.log(`\n# ${o.run}: ${o.title}`);
    // The name each epoch's harness ran under: the file's name when its process started.
    let running: string | null = null;
    const ran: Record<string, string> = {};
    for (const e of o.epochs) {
        const fileName = e.fileName === "{env:EIDNARA_WHO}" ? (e.who ?? "(no value)") : e.fileName;
        if (e.session !== "same") running = fileName;
        ran[e.tag] = `${running ?? "-"}${e.session === "same" && fileName !== running ? ` (file: ${fileName ?? "-"})` : ""}${e.hold ? " +off" : ""}${e.root && e.root !== "main" ? ` @${e.root}` : ""}`;
    }
    const marks = new Map<string, { kind: string; typed: string }>();
    for (const e of o.epochs) for (const a of e.acts ?? []) {
        const m = /^(c|w|n|say|q):(.+)$/.exec(a.act) ?? (/^d:/.test(a.act) ? (["", "c", a.act.split(":")[2]] as unknown as RegExpExecArray) : null);
        if (m && !marks.has(m[2] as string)) marks.set(m[2] as string, { kind: KIND[m[1] as string] as string, typed: `${e.tag} under ${ran[e.tag]}${e.harness ? ` in ${e.harness}` : ""}` });
    }
    for (const [mark, info] of marks) {
        const last = o.epochs.at(-1)?.disk?.held?.find((h: any) => h.mark === mark);
        const owners = (last?.decisions ?? []).filter((d: any) => d.id.startsWith("mem_")).map((d: any) => `${d.owner}${d.live ? "" : "(ended)"}`);
        const jobs = (last?.jobs ?? []).filter((j: any) => j.textHolds).map((j: any) => `waits in queue of ${j.queue.slice(9)}`);
        const cells: string[] = [];
        for (const e of o.epochs) {
            const reads = (e.acts ?? []).filter((a: any) => a.act === "read");
            if (reads.length === 0) continue;
            const r = reads.at(-1);
            const f = reads[0];
            const letters = `${f.firstBlock?.marks?.includes(mark) || r.lastBlock?.marks?.includes(mark) ? "B" : ""}${f.firstBlock?.ownMarks?.includes(mark) || r.lastBlock?.ownMarks?.includes(mark) ? "*" : ""}${r.list.includes(mark) ? "L" : ""}${r.search.includes(mark) ? "S" : ""}${r.direct.includes(mark) ? "D" : ""}${r.lastBlock?.outsideMarks?.includes(mark) && !r.search.includes(mark) && !r.list.includes(mark) ? "H" : ""}`;
            cells.push(`${e.tag}(${ran[e.tag]}):${letters || "-"}`);
        }
        console.log(`${mark} [${info.kind}, typed ${info.typed}] owner: ${[...owners, ...jobs].join("; ") || "no row"} | ${cells.join(" ")}`);
    }
    const end = o.epochs.at(-1);
    const waiting = (end?.disk?.queues ?? []).filter((q: any) => Number(q.waiting) > 0).map((q: any) => `${String(q.queue).slice(9)}/${q.harness}:${q.waiting}`);
    console.log(`  waiting at the end (final name ${ran[end?.tag]}): ${waiting.join(", ") || "none"}`);
    for (const e of o.epochs) {
        const told = (e.told ?? []).filter((t: string) => !/was answered, but its text could not be shown|^\[input|^\[select|This request went out without the project's memory|To have the summarizer back/.test(t));
        const counts = (e.acts ?? []).filter((a: any) => a.act === "read" || a.act === "status").map((a: any) => `${a.act === "read" ? `listed=${a.listCount} ` : ""}waiting=${a.waiting}${a.memories != null ? ` Memories=${a.memories}` : ""}`);
        console.log(`  ${e.tag}(${ran[e.tag]}) ${e.session}: ${counts.join(" | ")}${told.length ? ` TOLD ${JSON.stringify(told).slice(0, 330)}` : ""}${e.statusLine && /refused|unconfirmed/.test(e.statusLine) ? ` LINE ${e.statusLine}` : ""}${e.error ? ` ERROR ${String(e.error).slice(0, 200)}` : ""}`);
        for (const a of e.acts ?? []) {
            if (/^(c|q):/.test(a.act) && a.extractorAsked === false) console.log(`     ${a.act}: not offered to the extractor; on disk: ${a.onDisk}`);
            if (a.act?.startsWith("mark:") || a.act === "drop") console.log(`     ${a.act}: ${String(a.answer).replace(/\n/g, " ").slice(0, 150)}`);
            if (a.act === "del") console.log(`     del: before ${JSON.stringify(a.before?.queue)} rows ${Object.keys(a.before?.rowsThatNameIt ?? {}).length} tables; behind ${JSON.stringify(a.behind?.queue)} rows ${Object.keys(a.behind?.rowsThatNameIt ?? {}).length} tables`);
        }
    }
}
