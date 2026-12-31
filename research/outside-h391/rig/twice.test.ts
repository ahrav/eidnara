// Seat h391: a file that two sessions used, beside files that one session used: the order of the lines and their words.
import { expect, it } from "bun:test";
import { type Call, Rig } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });

it("orders the lines by the sessions that used a file", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "twice", { history_summarizer: { module_model: "fixture/deterministic" } });
    const rows: Array<Record<string, unknown>> = [];
    try {
        const root = rig.project("twice", { "NOTICE.txt": "a project\n", "src/a.rs": "// a\n", "src/b.rs": "// b\n", "src/c.rs": "// c\n" });
        const s1 = await rig.open(root);
        await s1.say("s1.a", "Please read src/a.rs and keep it in mind.", [read("src/a.rs")], "Read.");
        await s1.say("s1.b", "Please read src/b.rs and keep it in mind.", [read("src/b.rs")], "Read.");
        await rig.settle(2_000);
        await s1.close();
        const s2 = await rig.open(root);
        const first2 = await s2.say("s2.first", "What should I know before I start?", [], "Nothing more.");
        rows.push({ session: "the second session, its first request", given: first2.named });
        await s2.say("s2.a", "Please read src/a.rs once more.", [read("src/a.rs")], "Read.");
        await s2.say("s2.c", "Please read src/c.rs and keep it in mind.", [read("src/c.rs")], "Read.");
        await rig.settle(2_000);
        const after2 = await s2.say("s2.later", "And what stands now?", [], "As before.");
        rows.push({ session: "the second session, behind its own two reads", given: after2.named });
        await s2.close();
        const s3 = await rig.open(root);
        const first3 = await s3.say("s3.first", "What should I know before I start?", [], "Nothing more.");
        rows.push({ session: "a third session, its first request", given: first3.named });
        await s3.close();
        rig.record("twice.json", rows);
        for (const row of rows) console.log(JSON.stringify(row));
        expect(rows.length).toBe(3);
    } finally {
        rig.record("twice.json", rows);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 600_000);
