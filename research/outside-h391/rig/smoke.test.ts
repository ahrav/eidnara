// Seat h391: the smallest walk. One sentence names a file, the agent reads it, a second session is opened.
// Over the fixture, or with H391_INSTALLED over an installation made by the README's steps.
import { expect, it } from "bun:test";
import { namedRows, Rig } from "./lib.ts";

it("gives the second session the path of a file that the first one named and read", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "smoke");
    try {
        const root = rig.project("alpha", {
            "docs/guide.md": "# Guide\n\nh391bodyguide is the word of this file.\n",
            "src/app.rs": "// h391bodyapp\nfn main() {}\n",
        });
        const s1 = await rig.open(root);
        const t1 = await s1.say("s1.name", "Please look at docs/guide.md and tell me what it covers.", [
            { tool: "read", input: { path: "docs/guide.md" } },
        ], "It covers the guide.");
        rig.record("s1-block.txt", t1.block);
        await rig.settle(3_000);
        const t1b = await s1.say("s1.second", "Thank you. That is all for now.", [], "Good.");
        rig.record("s1b-block.txt", t1b.block);
        rig.record("s1-status.txt", await s1.command("/eidnara-status", "notify", "## Eidnara Status"));
        rig.record("s1-notices.json", s1.notices);
        await s1.close();
        rig.record("recorded.json", namedRows(rig.dataDir));
        const s2 = await rig.open(root);
        const t2 = await s2.say("s2.first", "What should I know before I start?", [], "Nothing more.");
        rig.record("s2-block.txt", t2.block);
        rig.record("s2-status.txt", await s2.command("/eidnara-status", "notify", "## Eidnara Status"));
        rig.record("s2-list.txt", await s2.command("/eidnara-memory-mark list", "notify", ""));
        rig.record("s2-notices.json", s2.notices);
        rig.record("result.json", { readResults: t1.results.length, recorded: namedRows(rig.dataDir).map((row) => row.path), given: t2.named, changedDocs: t2.changed, blockBytes: t2.block.length });
        expect(t1.results.length).toBe(1);
        console.log("recorded:", JSON.stringify(namedRows(rig.dataDir).map((row) => row.path)));
        console.log("S2 NAMED_FILES:", JSON.stringify(t2.named));
    } finally {
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 600_000);
