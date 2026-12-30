// One shelf slowed until the Find's own deadline is met: the team shelf holds many near matches, and the deadline is set below its scan.
// usage: bun slow.ts <root> <build|keep> <rows> <tag> <deadline>...
import { ALIASES, Gateway, ORDERS, REACH, WORDS, build, record, shown, SCR } from "./shelves";
import { writeFileSync, readFileSync, existsSync } from "node:fs";

const [root, mode, rows, tag, ...deadlines] = process.argv.slice(2);
const labels = `${SCR}/out/${root}-labels.json`;
let store: { root: string; label: Map<string, string>; pairs: Map<string, any> };
if (mode === "build") {
    store = await build(root, "team", "near", Number(rows));
    writeFileSync(labels, JSON.stringify([...store.label]));
} else {
    store = { root, label: new Map(JSON.parse(readFileSync(labels, "utf8"))), pairs: new Map() };
}
const candidates = [1, 2, 3].map((n) => ({ source: "host_records", key: `host-${n}`, revision: 1, fields: [`${WORDS} host record ${n}`] }));
for (const [position, sources] of Object.entries(ORDERS)) {
    for (const withCandidates of [false, true]) {
        const bound = ["memory", ...ALIASES, "host_records"];
        const aun = await Gateway.bound(root, "proj", "aun", bound, REACH);
        const asked = withCandidates ? [...sources, "host_records"] : sources;
        // Behind a start the store may not be read yet: ask until every report is whole, and count none of it.
        for (let i = 0; i < 200; i++) {
            const warm = await aun.find(WORDS, asked, 8, 5000, withCandidates ? candidates : undefined);
            if ((warm.answer.sources ?? []).every((s: any) => s.outcome === "complete")) break;
            await Bun.sleep(50);
        }
        for (const deadline of deadlines.map(Number)) {
            const tally = new Map<string, number>();
            const ms: number[] = [];
            for (let i = 0; i < 20; i++) {
                const { answer, ms: took } = await aun.find(WORDS, asked, 8, deadline, withCandidates ? candidates : undefined);
                ms.push(took);
                const seen = shown(store, answer);
                const healthy = seen.results.filter((name: string) => !name.startsWith("team") && !name.startsWith("?")).length;
                const team = seen.results.filter((name: string) => name.startsWith("team")).length;
                const host = seen.results.filter((name: string) => name.startsWith("?")).length;
                const signature = `healthy=${healthy} team=${team} host=${host} ${JSON.stringify(seen.reports)}`;
                tally.set(signature, (tally.get(signature) ?? 0) + 1);
            }
            ms.sort((a, b) => a - b);
            const row = { tag, rows: Number(rows), position, candidates: withCandidates, deadline, outcomes: Object.fromEntries(tally), ms: [ms[10], ms[0], ms[19]].map((v) => +v.toFixed(2)) };
            record("slow.jsonl", row);
            console.log(`${tag} ${position} cand=${withCandidates} deadline=${deadline} ms=${row.ms.join("/")}`);
            for (const [signature, count] of tally) console.log(`    ${count}x ${signature}`);
        }
        await aun.close();
    }
}
