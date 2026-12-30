// repro-get.ts: one memory that is live from its create to the end, one caller that corrects it over and over through
// the plugin's own tool, and callers that ask the plugin's `get` for the memory's first id meanwhile. Every `get` that
// answers the first id as missing is wrong, since no instant of the run holds a state without the memory.
//   H313_SCRATCH=<dir> bun repro-get.ts <root-name> <corrections> <getters>
// H313_PLUGIN_SRC names another copy of the plugin's source (the prototype's).
import { mkdirSync } from "node:fs";
import { Daemon, type Json, PluginCaller, SCRATCH } from "./lib";

const root = `${SCRATCH}/${process.argv[2] ?? "rg"}`;
const corrections = Number(process.argv[3] ?? "300");
const getters = Number(process.argv[4] ?? "2");
const project = `${SCRATCH}/p/get-${process.pid}`;
mkdirSync(project, { recursive: true });
const daemon = new Daemon(root);
await daemon.start();
const writer = new PluginCaller(root, daemon.connectionFile, project, "writer", "user:pi");
const askers = Array.from({ length: getters }, (_, at) => new PluginCaller(root, daemon.connectionFile, project, `asker-${at}`, "user:opencode"));
await Promise.all([writer, ...askers].map((caller) => caller.call({ kind: "warm" }, 30_000)));

const idOf = (answer: Json | null): string => /"objectId":"(mem_[0-9a-f]+)"/.exec(typeof answer?.answer === "string" ? answer.answer : "")?.[1] ?? "";
const first = idOf(await writer.call({ kind: "memory", toolCallId: "c0", action: "create", args: { action: "create", content: "the harbor opens at six", category: "PROJECT_RULES" } }));
if (first === "") throw new Error("the create gave no id");

let done = false;
let applied = 0;
const counts = { served: 0, missing: 0, other: 0 };
let sample = "";
const ask = async (caller: PluginCaller, name: number): Promise<void> => {
    for (let n = 0; !done; n += 1) {
        const answer = await caller.call({ kind: "memory", toolCallId: `g-${name}-${n}`, action: "get", args: { action: "get", objectIds: [first] } });
        const text = typeof answer?.answer === "string" ? answer.answer : JSON.stringify(answer);
        if (text.includes(`"missingObjectIds":["${first}"]`)) {
            counts.missing += 1;
            if (sample === "") sample = text;
        } else if (text.includes('"memories":[{')) counts.served += 1;
        else counts.other += 1;
    }
};
const asking = askers.map(ask);
let head = first;
for (let n = 1; n <= corrections; n += 1) {
    const answer = await writer.call({ kind: "memory", toolCallId: `r${n}`, action: "revise", args: { action: "revise", objectId: head, content: `the harbor opens at six, said the ${n}th time`, category: "PROJECT_RULES" } });
    const next = idOf(answer);
    if (next === "") throw new Error(`correction ${n} was not applied: ${JSON.stringify(answer)}`);
    head = next;
    applied += 1;
}
done = true;
await Promise.all(asking);
const last = await writer.call({ kind: "memory", toolCallId: "last", action: "get", args: { action: "get", objectIds: [first] } });
console.log(JSON.stringify({ corrections: applied, getters, gets: counts.served + counts.missing + counts.other, ...counts, first, head }));
console.log(`a get that answered the live memory as missing: ${sample === "" ? "none" : sample}`);
console.log(`the same get with every caller at rest: ${typeof last?.answer === "string" ? last.answer.slice(0, 330) : JSON.stringify(last)}`);
await Promise.all([writer, ...askers].map((caller) => caller.close()));
await daemon.kill();
process.exit(0);
