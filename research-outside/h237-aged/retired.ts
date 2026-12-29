// Seat h237: the two hundred facts that were taken out of the aged project, asked for by their subjects. The right
// answer is that nothing current stands under the subject. For each way of taking a fact out it counts where the
// retired value is still given: by the tool's search, by a Find (limit 3) and its Reads, and by the keyword control,
// which keeps every text.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Plan } from "./plan";
import { Gateway, note, openPi, OUT, record, shutdown, startDaemon, stopDaemon } from "./rig";

const LABEL = process.env.H237_LABEL ?? "tip";
const ledger = JSON.parse(readFileSync(join(OUT, "ledger.json"), "utf8")) as { plan: Plan; texts: { n: number; text: string }[] };
const rows: Record<string, unknown>[] = [];
try {
    await startDaemon("retired");
    const pi = await openPi(0);
    await pi.prompt("Good morning.");
    const gateway = new Gateway();
    await gateway.bind([1]);
    for (const fact of ledger.plan.retired) {
        const search = (await pi.tool("eidnara_search", { query: fact.subject }))?.text ?? "";
        const blocks = search.split(/\n\n(?=\[\d+\] )/);
        const block = blocks.find((part) => part.includes(fact.value));
        const found = await gateway.find(fact.subject, 3);
        const reads: string[] = [];
        for (const result of (found.answer.results ?? []) as { source: string; key: string; revision: number }[]) reads.push((await gateway.read(result)).line);
        const terms = fact.subject.toLowerCase().split(/\s+/);
        const control = ledger.texts
            .map((entry) => ({ entry, hits: terms.filter((term) => entry.text.toLowerCase().includes(term)).length }))
            .filter(({ hits }) => hits > 0)
            .sort((a, b) => b.hits - a.hits || b.entry.n - a.entry.n)
            .slice(0, 3)
            .map(({ entry }) => entry.text);
        const row = {
            j: fact.j,
            how: fact.how,
            subject: fact.subject,
            search: block !== undefined,
            search_first: (blocks[1] ?? "").includes(fact.value),
            search_head: block?.split("\n")[0]?.replace(/id=mem_[0-9a-f]{32} /, "") ?? "",
            find: reads.some((line) => line.includes(fact.value)),
            find_first: (reads[0] ?? "").includes(fact.value),
            find_label: /"label":"(\w+)"/.exec(reads.find((line) => line.includes(fact.value)) ?? "")?.[1] ?? "",
            control: control.some((text) => text.includes(fact.value)),
            control_first: (control[0] ?? "").includes(fact.value),
        };
        rows.push(row);
        record(`retired-${LABEL}-sent.jsonl`, { ...row, search_text: search, find_text: [found.line, ...reads].join("\n"), control });
    }
    await gateway.close();
    await pi.quit();
    writeFileSync(join(OUT, `retired-${LABEL}.json`), JSON.stringify(rows, null, 1));
    for (const how of [...new Set(rows.map((row) => row.how as string))]) {
        const mine = rows.filter((row) => row.how === how);
        const n = (key: string): number => mine.filter((row) => row[key] === true).length;
        const heads = [...new Set(mine.filter((row) => row.search).map((row) => String(row.search_head).replace(/^\[\d+\] /, "").replace(/score=[0-9.]+ /, "")))].slice(0, 3);
        const labels = [...new Set(mine.filter((row) => row.find).map((row) => row.find_label))];
        note(`${how} (${mine.length}): search gives the value ${n("search")} (first ${n("search_first")}); find ${n("find")} (first ${n("find_first")}) labels ${JSON.stringify(labels)}; control ${n("control")} (first ${n("control_first")}); search heads ${JSON.stringify(heads)}`);
    }
} catch (error) {
    note(`retired ended early: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("retired end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
