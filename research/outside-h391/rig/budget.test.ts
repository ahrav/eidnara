// Seat h391: how many of eight named files a later session is given, by the block's budget, by the length of the
// paths and by the number of changed documents. The budget is written into the person's file and the daemon's.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "bun:test";
import { listed } from "./lines.ts";
import { type Call, namedRows, Rig } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });
const SHORT = Array.from({ length: 8 }, (_, i) => `src/f${i + 1}.rs`);
const LONG = Array.from({ length: 8 }, (_, i) => `services/billing-gateway/internal/reconciliation/ledger_adjustment_handler_${i + 1}_test.go`);
const BUDGETS = [4000, 500, 1000, 2000, 3000, 6000, 8000, 20000];

it("counts the lines by budget", async () => {
    const daemonFile: Record<string, unknown> = { history_summarizer: { module_model: "fixture/deterministic" } };
    const rig = await Rig.start(process.env.H391_NAME ?? "budget", daemonFile);
    const rows: Array<Record<string, unknown>> = [];
    try {
        for (const [kind, paths] of [["short", SHORT], ["long", LONG]] as const) {
            rig.gitDate = "2026-11-02T09:15:00Z";
            const root = rig.project(`budget-${kind}`, Object.fromEntries([["NOTICE.txt", "a project of the walk\n"], ["docs/one.md", "one\n"], ["docs/two.md", "two\n"], ["docs/three.md", "three\n"], ...paths.map((path, i) => [path, `// file ${i}\n`])]));
            const s1 = await rig.open(root);
            for (const path of paths) await s1.say(`${kind}.name`, `Please read ${path} and keep it in mind.`, [read(path)], "Read.");
            await rig.settle(2_000);
            await s1.close();
            const recorded = namedRows(rig.dataDir).filter((row) => paths.includes(row.path)).length;
            const count = async (budget: number, changedDocs: number) => {
                for (const key of Object.keys(daemonFile)) if (key !== "history_summarizer") delete daemonFile[key];
                const set = budget === 4000 ? {} : { memory: { enabled: true, injection_budget_tokens: budget } };
                Object.assign(daemonFile, set);
                await rig.stack.restartHost();
                await rig.settle(1_500);
                const session = await rig.open(root, { eidnara: set });
                await session.say(`${kind}.${budget}.warm`, "Good morning.", [], "Good morning.");
                const turn = await session.say(`${kind}.${budget}.first`, "What should I know before I start?", [], "Nothing more.");
                await session.close();
                const note = turn.block.match(/<NAMED_FILES note="[^"]*">/)?.[0] ?? "";
                rows.push({
                    paths: kind,
                    pathBytes: paths[0]?.length,
                    budget,
                    changedDocuments: changedDocs,
                    recorded,
                    linesGiven: turn.named.length,
                    changedDocLines: turn.changed.length,
                    blockBytes: turn.block.length,
                    noteElementBytes: note.length,
                    lineBytes: turn.named[0]?.length ?? 0,
                    first: turn.named.map(listed)[0] ?? "",
                });
                rig.record("budget.json", rows);
                console.log(JSON.stringify(rows.at(-1)));
            };
            for (const budget of BUDGETS) await count(budget, 0);
            // Three documents change behind the project's beginning.
            rig.gitDate = "2027-01-05T10:20:00Z";
            for (const doc of ["one", "two", "three"]) {
                writeFileSync(join(root, `docs/${doc}.md`), `${doc}, a second text\n`);
                rig.git(root, "commit", "-q", "-m", `${doc}.md, second text`, "--", `docs/${doc}.md`);
                await count(4000, ["one", "two", "three"].indexOf(doc) + 1);
            }
            rig.gitDate = null;
        }
        expect(rows.length).toBe(22);
    } finally {
        rig.record("budget.json", rows);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 1_800_000);
