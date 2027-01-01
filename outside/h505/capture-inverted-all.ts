// Seat h505: the case that decision D81 records, for every subject of the evaluator's world. One host session hands
// in each first statement and asks for no work; a second host session of the same workspace and principal hands in
// each restatement and has it stored; then the first session asks for its work, so every earlier saying is the later
// write. Each subject is then asked at a limit of 2 in two wordings and every result is read. No model is called: the
// extraction outputs are the script's, in the conformance crate's form, and link no statement to another.
//
//   bun capture-inverted-all.ts <eidnara-host> <root> <world.json> <workspace> <pairs> <out-dir> <label> [ask-only]
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { Gateway } from "./gateway";

interface Pair {
    task: string;
    subject: string;
    stale_value: string;
    live_value: string;
    stale_statement: string;
    restatement: string;
    question: string;
}
const [program, root, worldFile, workspace, pairsArg, outDir, label, mode] = process.argv.slice(2);
const world: { pairs: Pair[] } = JSON.parse(readFileSync(worldFile, "utf8"));
const pairs = world.pairs.slice(0, Number(pairsArg));
mkdirSync(outDir, { recursive: true });
const bound = async (host_session: string) => {
    const gateway = new Gateway(program, root);
    await gateway.bind({ versions: [2], workspace, principal: "p-1", host_session, sources: ["memory"], operations: ["find", "read", "capture", "infer"] });
    return gateway;
};
let [offers, pieces, taken] = [0, 0, 0];
const offer = async (gateway: Gateway, id: string, text: string) => {
    const offered = await gateway.send("capture", { deadline_ms: 5000, offer: { parts: [{ id, by: "user", text }] } });
    if (offered.body.outcome !== "accepted") throw new Error(`offer ${id}: ${offered.line}`);
    offers += 1;
};
const worked = async (gateway: Gateway) => {
    for (let idle = 0; idle < 3; ) {
        const work = await gateway.send("capture", { deadline_ms: 5000, work: {} });
        if (work.body.outcome !== "work") {
            idle += 1;
            await new Promise((resolve) => setTimeout(resolve, 30));
            continue;
        }
        idle = 0;
        pieces += 1;
        const prompt: { messages: { id: string; role: string; text: string }[] } = JSON.parse(work.body.prompt);
        const decisions = prompt.messages.map((message) => ({
            message_id: message.id,
            memories: [{ category: "CONFIG_VALUES", content: message.text, quote: message.text, speaker: "user" }],
        }));
        const result = await gateway.send("capture", { deadline_ms: 5000, result: { work_id: work.body.work_id, output: JSON.stringify({ version: 1, decisions }) } });
        if (result.body.outcome !== "taken") throw new Error(`result: ${result.line}`);
        taken += 1;
    }
};
const first = await bound("session-1");
const second = await bound("session-2");
// With `ask-only` as the eighth argument nothing is handed in: the workspace is asked as it stands (an imported copy).
if (mode !== "ask-only") {
    for (const [index, pair] of pairs.entries()) await offer(first, `stated-${index}`, pair.stale_statement);
    for (const [index, pair] of pairs.entries()) await offer(second, `restated-${index}`, pair.restatement);
    await worked(second);
    await worked(first);
}

const rows = ["wording\ttask\tresults\tfirst_holds\tsecond_holds\tfirst_recency\tsecond_recency"];
const wordings: [string, (pair: Pair) => string][] = [
    ["question", (pair) => pair.question],
    ["held-stale", (pair) => `Is the ${pair.subject} still ${pair.stale_value}?`],
];
const summary = [`pairs: ${pairs.length}; offers: ${offers}; pieces of work: ${pieces}; results taken: ${taken}`, "wording\tboth\tearlier_saying_first\tlater_saying_first\tother\trecency_names_the_later_saying\trecency_names_the_earlier_saying"];
for (const [wording, query] of wordings) {
    const count = { both: 0, earlier_first: 0, later_first: 0, other: 0, names_later: 0, names_earlier: 0 };
    for (const pair of pairs) {
        const found = await second.send("find", { query: query(pair), sources: ["memory"], limit: 2, deadline_ms: 5000 });
        const held: string[] = [];
        const places: (number | undefined)[] = [];
        for (const result of found.body.results ?? []) {
            const read = await second.send("read", { source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 });
            const text: string = read.body.content?.summary ?? "";
            held.push(text.includes(pair.live_value) ? "later" : text.includes(pair.stale_value) ? "earlier" : "other");
            places.push(result.recency);
        }
        if (held.length === 2 && held.includes("earlier") && held.includes("later")) {
            count.both += 1;
            if (held[0] === "earlier") count.earlier_first += 1;
            else count.later_first += 1;
            const [later, earlier] = [places[held.indexOf("later")], places[held.indexOf("earlier")]];
            if (typeof later === "number" && typeof earlier === "number") {
                if (later < earlier) count.names_later += 1;
                else count.names_earlier += 1;
            }
        } else count.other += 1;
        rows.push([wording, pair.task, held.length, held[0] ?? "", held[1] ?? "", places[0] ?? "", places[1] ?? ""].join("\t"));
    }
    summary.push([wording, count.both, count.earlier_first, count.later_first, count.other, count.names_later, count.names_earlier].join("\t"));
}
await first.close();
await second.close();
writeFileSync(`${outDir}/${label}-rows.tsv`, `${rows.join("\n")}\n`);
writeFileSync(`${outDir}/${label}-summary.tsv`, `${summary.join("\n")}\n`);
console.log(summary.join("\n"));
