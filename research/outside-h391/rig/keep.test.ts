// Seat h391: one named file, read once, and the directories kept for a look at the stores (H391_KEEP=1).
import { expect, it } from "bun:test";
import { Rig } from "./lib.ts";

it("keeps the stores of one named file", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "keep", { history_summarizer: { module_model: "fixture/deterministic" }, ...(process.env.H391_CAPTURE === "1" ? { source_capture: { enabled: true } } : {}) });
    try {
        const root = rig.project("keep", { "docs/guide.md": `# Guide\n\nh391bodykeep is the word of this file.\n${"filler line of the file\n".repeat(30)}` });
        const s1 = await rig.open(root);
        await s1.say("s1.name", "Please look at docs/guide.md and tell me what it covers.", [{ tool: "read", input: { path: "docs/guide.md" } }], "It covers the guide.");
        await rig.settle(2_000);
        await s1.say("s1.more", "Thank you, that is enough.", [], "Good.");
        await rig.settle(2_000);
        await s1.close();
        const s2 = await rig.open(root);
        const t2 = await s2.say("s2.first", "What should I know before I start?", [], "Nothing more.");
        await s2.close();
        await rig.settle(1_000);
        await rig.stack.terminateHost();
        console.log(`KEPT host root ${rig.hostRoot}\nKEPT pi home ${rig.env.baseDir}\nlines ${JSON.stringify(t2.named)}`);
        expect(t2.named.length).toBe(1);
    } finally {
        if (process.env.H391_KEEP === "1") {
            rig.record("turns.json", rig.turns.map(({ block: _block, ...rest }) => rest));
        } else await rig.stop();
    }
}, 600_000);
