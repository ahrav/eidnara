// Seat h505: the evaluator's statements and restatements by the product's own road for what a user types, driven
// through the contract's `capture` by a host with no model. Each turn of the world is offered as a part of `user`; the
// host asks for work and hands back, for each leased piece, an extraction output written by this script in the form
// that the conformance crate's real-build provider writes one (`extraction` in
// crates/portable-conformance/src/build_provider.rs): one decision a message of the prompt, and for a message of the
// user one memory that quotes its whole text with the user as its speaker. The output names no statement that a later
// one replaces. No model is called.
//
//   bun capture.ts <eidnara-host> <root> <world.json> <workspace> <pairs> <out-dir> <label>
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
const [program, root, worldFile, workspace, pairsArg, outDir, label] = process.argv.slice(2);
const world: { pairs: Pair[] } = JSON.parse(readFileSync(worldFile, "utf8"));
const pairs = world.pairs.slice(0, Number(pairsArg));
mkdirSync(outDir, { recursive: true });
const gateway = new Gateway(program, root);
const bound = await gateway.bind({
    versions: [2],
    workspace,
    principal: "p-1",
    host_session: "h505-capture",
    sources: ["memory"],
    operations: ["find", "read", "capture", "infer"],
});
const lines: string[] = [`< ${bound.line}`];
const keep = (answered: { sent: string; line: string }, cut = 700) => {
    lines.push(`> ${answered.sent.slice(0, cut)}`, `< ${answered.line.slice(0, cut)}`);
};
let [offers, pieces, taken, others] = [0, 0, 0, 0];
const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

// Hands the text in as one part of the user's, and answers every piece of work until the provider is idle twice.
async function say(id: string, text: string, shown: boolean) {
    const offered = await gateway.send("capture", { deadline_ms: 5000, offer: { parts: [{ id, by: "user", text }] } });
    offers += 1;
    if (shown) keep(offered);
    if (offered.body.outcome !== "accepted") throw new Error(`offer ${id}: ${offered.line}`);
    let idle = 0;
    while (idle < 2) {
        const work = await gateway.send("capture", { deadline_ms: 5000, work: {} });
        if (work.body.outcome === "idle") {
            idle += 1;
            await sleep(20);
            continue;
        }
        if (work.body.outcome !== "work") throw new Error(`work behind ${id}: ${work.line}`);
        idle = 0;
        pieces += 1;
        if (shown) keep(work, 1500);
        const prompt: { messages?: { id: string; role: string; text: string }[] } = JSON.parse(work.body.prompt);
        if (!prompt.messages) {
            // A reading that is no extraction: the host has no output for it and lets the lease end.
            others += 1;
            throw new Error(`a piece that is no extraction: ${work.body.prompt.slice(0, 300)}`);
        }
        const decisions = prompt.messages.map((message) => ({
            message_id: message.id,
            memories:
                message.role === "user"
                    ? [{ category: "CONFIG_VALUES", content: message.text, quote: message.text, speaker: "user" }]
                    : [],
        }));
        const result = await gateway.send("capture", {
            deadline_ms: 5000,
            result: { work_id: work.body.work_id, output: JSON.stringify({ version: 1, decisions }) },
        });
        if (shown) keep(result);
        if (result.body.outcome === "taken") taken += 1;
        else throw new Error(`result behind ${id}: ${result.line}`);
    }
}

for (const [index, pair] of pairs.entries()) await say(`stated-${index}`, pair.stale_statement, index === 0);
for (const [index, pair] of pairs.entries()) await say(`restated-${index}`, pair.restatement, index === 0);

// What a Find answers for each subject, in the two wordings, and what a Read says of each result.
const rows = ["wording\ttask\tresults\tfirst_holds\tsecond_holds\tfirst\tsecond"];
const count = { both_earlier_first: 0, both_later_first: 0, later_alone: 0, earlier_alone: 0, other: 0, recency_names_later: 0, recency_names_earlier: 0, uncautioned_user_statements: 0, results: 0 };
const wordings: [string, (pair: Pair) => string][] = [
    ["question", (pair) => pair.question],
    ["held-stale", (pair) => `Is the ${pair.subject} still ${pair.stale_value}?`],
];
const counts = new Map(wordings.map(([wording]) => [wording, { ...count }]));
for (const [wording, query] of wordings) {
    for (const [index, pair] of pairs.entries()) {
        const found = await gateway.send("find", { query: query(pair), sources: ["memory"], limit: 2, deadline_ms: 5000 });
        if (index === 0) keep(found, 1200);
        const held: string[] = [];
        const said: string[] = [];
        const places: (number | undefined)[] = [];
        const cell = counts.get(wording);
        for (const result of found.body.results ?? []) {
            const read = await gateway.send("read", { source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 });
            if (index === 0) keep(read, 1200);
            const text = `${read.body.content?.summary ?? ""} ${read.body.content?.rationale ?? ""}`;
            held.push(text.includes(pair.live_value) ? "later" : text.includes(pair.stale_value) ? "earlier" : "other");
            places.push(result.recency);
            said.push(JSON.stringify({ label: result.label ?? null, recency: result.recency ?? null, provenance: read.body.provenance }));
            if (cell) {
                cell.results += 1;
                const summary: string = read.body.content?.summary ?? "";
                if (summary.startsWith("User stated: ") && result.label === undefined && read.body.provenance?.label === undefined) cell.uncautioned_user_statements += 1;
            }
        }
        if (cell) {
            if (held[0] === "earlier" && held[1] === "later") cell.both_earlier_first += 1;
            else if (held[0] === "later" && held[1] === "earlier") cell.both_later_first += 1;
            else if (held.length === 1 && held[0] === "later") cell.later_alone += 1;
            else if (held.length === 1 && held[0] === "earlier") cell.earlier_alone += 1;
            else cell.other += 1;
            if (held.length === 2 && held.includes("earlier") && held.includes("later") && typeof places[0] === "number" && typeof places[1] === "number") {
                const later = places[held.indexOf("later")] as number;
                const earlier = places[held.indexOf("earlier")] as number;
                if (later < earlier) cell.recency_names_later += 1;
                else cell.recency_names_earlier += 1;
            }
        }
        rows.push([wording, pair.task, held.length, held[0] ?? "", held[1] ?? "", said[0] ?? "", said[1] ?? ""].join("\t"));
    }
}
await gateway.close();
const summary = [
    `pairs: ${pairs.length}; offers: ${offers}; pieces of work: ${pieces}; results taken: ${taken}`,
    "wording\tboth_earlier_first\tboth_later_first\tlater_alone\tearlier_alone\tother\trecency_names_later\trecency_names_earlier\tresults\tuncautioned_user_statements",
    ...[...counts].map(([wording, cell]) => [wording, cell.both_earlier_first, cell.both_later_first, cell.later_alone, cell.earlier_alone, cell.other, cell.recency_names_later, cell.recency_names_earlier, cell.results, cell.uncautioned_user_statements].join("\t")),
];
writeFileSync(`${outDir}/${label}-capture-rows.tsv`, `${rows.join("\n")}\n`);
writeFileSync(`${outDir}/${label}-capture-summary.tsv`, `${summary.join("\n")}\n`);
writeFileSync(`${outDir}/${label}-capture-lines.txt`, `${lines.join("\n")}\n`);
console.log(summary.join("\n"));
