// Seat h391: the README's two bounds of recording, "up to eight from one model request and 64 a session".
// (a) Twelve files named in one message and read by twelve calls of one answer of the model.
// (b) Seventy files named over nine messages, at most eight a message, each read by a call of its own.
import { expect, it } from "bun:test";
import { listed } from "./lines.ts";
import { type Call, namedRows, Rig } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });

it("counts what is recorded of many files", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "many", { history_summarizer: { module_model: "fixture/deterministic" } });
    const rows: Array<Record<string, unknown>> = [];
    try {
        const twelve = Array.from({ length: 12 }, (_, i) => `src/m${String(i + 1).padStart(2, "0")}.rs`);
        const a = rig.project("many-a", Object.fromEntries([["NOTICE.txt", "a project\n"], ...twelve.map((path) => [path, `// ${path}\n`])]));
        const sa = await rig.open(a);
        const turn = await sa.say("a.name", `Read ${twelve.join(", ")} and compare them.`, twelve.map(read), "Compared.", true);
        await rig.settle(3_000);
        await sa.say("a.more", "Thank you, that is enough.", [], "Good.");
        await rig.settle(2_000);
        await sa.close();
        const recordedA = namedRows(rig.dataDir).map((row) => row.path).filter((path) => twelve.includes(path));
        const la = await rig.open(a);
        const givenA = await la.say("a.later", "What should I know before I start?", [], "Nothing more.");
        await la.close();
        rows.push({ case: "twelve files, one message, twelve calls in one answer of the model", results: turn.results.length, mainRequests: turn.mainRequests, recorded: recordedA.length, recordedPaths: recordedA, notRecorded: twelve.filter((path) => !recordedA.includes(path)), givenLater: givenA.named.map(listed) });
        rig.record("many.json", rows);
        console.log(JSON.stringify(rows.at(-1)));

        const seventy = Array.from({ length: 70 }, (_, i) => `lib/s${String(i + 1).padStart(2, "0")}.rs`);
        const b = rig.project("many-b", Object.fromEntries([["NOTICE.txt", "a project\n"], ...seventy.map((path) => [path, `// ${path}\n`])]));
        const sb = await rig.open(b);
        for (let at = 0; at < seventy.length; at += 8) {
            const part = seventy.slice(at, at + 8);
            await sb.say(`b.name.${at / 8 + 1}`, `Read ${part.join(", ")} and compare them.`, part.map(read), "Compared.");
            await rig.settle(1_500);
        }
        await rig.settle(2_000);
        await sb.close();
        const recordedB = namedRows(rig.dataDir).map((row) => row.path).filter((path) => seventy.includes(path));
        const lb = await rig.open(b);
        const givenB = await lb.say("b.later", "What should I know before I start?", [], "Nothing more.");
        await lb.close();
        rows.push({ case: "seventy files over nine messages, one call each", recorded: recordedB.length, notRecorded: seventy.filter((path) => !recordedB.includes(path)), givenLater: givenB.named.map(listed) });
        rig.record("many.json", rows);
        console.log(JSON.stringify(rows.at(-1)));
        expect(rows.length).toBe(2);
    } finally {
        rig.record("many.json", rows);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 1_800_000);
