// Seat h391, part 6: a file named in a session that goes by one person's name, and what a session of another name
// is given. Each session's own status is read for the name it goes by.
import { expect, it } from "bun:test";
import { listed } from "./lines.ts";
import { type Call, namedRows, Rig } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });

it("walks two names", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "names", { history_summarizer: { module_model: "fixture/deterministic" } });
    const rows: Array<Record<string, unknown>> = [];
    try {
        const root = rig.project("names", { "NOTICE.txt": "a project of the walk\n", "ops/alice-review-of-bob.md": "# Notes\n\nh391nalice\n", "docs/shared.md": "# Shared\n" });
        const nameOf = (status: string) => /^Name: (.*)$/m.exec(status)?.[1] ?? "NOT SHOWN";
        const alice = await rig.open(root, { eidnara: { principal: "alice" } });
        await alice.say("alice.name", "Please read ops/alice-review-of-bob.md and keep it in mind.", [read("ops/alice-review-of-bob.md")], "Read.");
        const aliceName = nameOf(await alice.command("/eidnara-status", "notify", "## Eidnara Status"));
        await rig.settle(2_000);
        await alice.close();
        rows.push({ who: "alice", name: aliceName, did: "named and read ops/alice-review-of-bob.md", recorded: namedRows(rig.dataDir).map((row) => `${row.path} ${row.rationale}`) });
        for (const who of ["bob", "alice", ""]) {
            const session = await rig.open(root, who ? { eidnara: { principal: who } } : {});
            const turn = await session.say(`${who || "nobody"}.first`, "What should I know before I start?", [], "Nothing more.");
            const name = nameOf(await session.command("/eidnara-status", "notify", "## Eidnara Status"));
            await session.close();
            rows.push({ who: who || "a session with no name set", name, given: turn.named.map(listed), lines: turn.named });
        }
        rig.record("names.json", rows);
        for (const row of rows) console.log(JSON.stringify(row));
        expect(rows.length).toBe(4);
    } finally {
        rig.record("names.json", rows);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 600_000);
