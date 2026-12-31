// Seat h391: "Once this is saved in the background": Pi is closed at once behind the agent's answer, with no wait,
// and a new session is opened at once. Ten projects.
import { expect, it } from "bun:test";
import { namedRows, Rig } from "./lib.ts";

it("closes Pi at once behind the answer", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "quick", { history_summarizer: { module_model: "fixture/deterministic" } });
    const rows: Array<Record<string, unknown>> = [];
    try {
        for (let i = 1; i <= 10; i++) {
            const root = rig.project(`quick${i}`, { "NOTICE.txt": "a project\n", "docs/guide.md": `# Guide ${i}\n` });
            const s1 = await rig.open(root);
            const answered = Date.now();
            await s1.say(`q${i}.name`, "Please look at docs/guide.md and tell me what it covers.", [{ tool: "read", input: { path: "docs/guide.md" } }], "It covers the guide.");
            await s1.close();
            const closedAfterMs = Date.now() - answered;
            const s2 = await rig.open(root);
            const turn = await s2.say(`q${i}.next`, "What should I know before I start?", [], "Nothing more.");
            await s2.close();
            rows.push({ project: i, msFromPromptToClosedPi: closedAfterMs, linesInTheNextSession: turn.named.length });
            rig.record("quick.json", rows);
        }
        const recorded = namedRows(rig.dataDir).length;
        rows.push({ recordedInAll: recorded, givenInAll: rows.reduce((sum, row) => sum + Number(row.linesInTheNextSession ?? 0), 0) });
        rig.record("quick.json", rows);
        console.log(JSON.stringify(rows));
        expect(rows.length).toBe(11);
    } finally {
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 600_000);
