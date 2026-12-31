// Seat h391: a session that stays open while a listed file changes and the list's set stays as it is: does the line's
// "last changed" follow? Then one listed file is removed, which changes the set.
import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "bun:test";
import { type Call, Rig } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });
const clause = (line: string) => `${line.split(" ")[0]} ${line.slice(line.indexOf("; last changed") + 2, -1)}`;

it("holds an open session against a changed file", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "open", { history_summarizer: { module_model: "fixture/deterministic" } });
    const rows: Array<Record<string, unknown>> = [];
    try {
        rig.gitDate = "2026-11-02T09:15:00Z";
        const root = rig.project("open", { "NOTICE.txt": "a project\n", "src/a.rs": "// a, first text\n", "src/b.rs": "// b\n", "src/c.rs": "// c\n" });
        const s1 = await rig.open(root);
        for (const file of ["src/a.rs", "src/b.rs", "src/c.rs"]) await s1.say("s1", `Please read ${file} and keep it in mind.`, [read(file)], "Read.");
        await rig.settle(2_000);
        await s1.close();
        const open = await rig.open(root);
        const look = async (label: string, calls: Call[] = []) => {
            const turn = await open.say(`open.${label}`, calls.length > 0 ? "Open the first one and tell me what stands there now." : "And what stands now?", calls, "As it is.");
            rows.push({ turn: label, given: turn.named.map(clause), opened: turn.results.map((result) => result.slice(0, 40).replaceAll("\n", " | ")), blockBytes: turn.block.length });
            rig.record("open.json", rows);
            console.log(`${label}: ${JSON.stringify(turn.named.map(clause))} ${JSON.stringify(turn.results.map((result) => result.slice(0, 30)))}`);
        };
        await look("the first request of the session");
        writeFileSync(join(root, "src/a.rs"), "// a, second text\n");
        rig.gitDate = "2027-01-05T10:20:00Z";
        rig.git(root, "commit", "-q", "-m", "a.rs, second text", "--", "src/a.rs");
        for (let i = 1; i <= 3; i++) await look(`turn ${i} behind the commit of a second text of src/a.rs (2027-01-05T10:20Z)`);
        await look("the agent opens src/a.rs", [read("src/a.rs")]);
        await look("the turn behind that read");
        writeFileSync(join(root, "src/a.rs"), "// a, third text, not committed\n");
        await look("a third text of src/a.rs on disk, not committed");
        rmSync(join(root, "src/c.rs"));
        await look("src/c.rs removed");
        const fresh = await rig.open(root);
        const turn = await fresh.say("fresh.first", "What should I know before I start?", [], "Nothing more.");
        rows.push({ turn: "a new session at that moment", given: turn.named.map(clause) });
        await fresh.close();
        await open.close();
        rig.record("open.json", rows);
        expect(rows.length).toBe(9);
    } finally {
        rig.record("open.json", rows);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 600_000);
