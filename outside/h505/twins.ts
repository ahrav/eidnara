// Seat h505: two workspaces that a reader sees alike and that differ in what it may not see. `twin-a` holds the
// evaluator's world beside records hidden from the reader: after each of its turns the same text is written into
// another workspace on the same store, and after every third turn a second principal keeps the same text as a note of
// its own in `twin-a` itself. `twin-b` holds the world alone. Every Find of the world is then asked of both as the
// same principal, and each answer is compared record for record: which turn each result is, its label, its
// provenance, its `recency`, and the source's report. No model is called.
//
//   bun twins.ts <eidnara-host> <root> <world.json> <out-dir> <label>
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { Gateway } from "./gateway";

interface Pair {
    task: string;
    subject: string;
    stale_value: string;
    live_value: string;
    stale_statement: string;
    question: string;
}
const [program, root, worldFile, outDir, label] = process.argv.slice(2);
const world: { turns: { user: string }[]; pairs: Pair[] } = JSON.parse(readFileSync(worldFile, "utf8"));
mkdirSync(outDir, { recursive: true });
const env = { PATH: process.env.PATH ?? "", HOME: `${root}/home`, XDG_CONFIG_HOME: `${root}/cfg`, XDG_DATA_HOME: `${root}/data` };
const suffix = label;
const [wsA, wsB, wsOther] = [`twin-a-${suffix}`, `twin-b-${suffix}`, `twin-other-${suffix}`];
const bind = (workspace: string, principal: string) => ({
    versions: [1, 2],
    workspace,
    principal,
    host_session: "h505-twins",
    sources: ["memory"],
    operations: ["find", "read", "write"],
});
const put = async (gateway: Gateway, workspace: string, index: number, text: string) => {
    const written = await gateway.send("write", {
        source: "memory",
        write_id: `h505-${workspace}-turn-${index}`,
        deadline_ms: 5000,
        put: { content: { category: "FACT", summary: text, rationale: "" } },
    });
    if (written.body.outcome !== "written") throw new Error(`turn ${index} of ${workspace}: ${written.line}`);
    return written.body.key as string;
};

// The writes. `twin-a` first, with the hidden records between its turns; then `twin-b`.
const a = new Gateway(program, root);
await a.bind(bind(wsA, "p-1"));
const other = new Gateway(program, root);
await other.bind(bind(wsOther, "p-9"));
const keysA: string[] = [];
let [inOther, ownNotes] = [0, 0];
for (const [index, turn] of world.turns.entries()) {
    keysA.push(await put(a, wsA, index, turn.user));
    await put(other, wsOther, index, turn.user);
    inOther += 1;
    if (index % 3 === 0) {
        const statement = {
            workspace: wsA,
            existing_project: false,
            write: { put: { name: `own-${index}`, memory: { category: "FACT", summary: turn.user, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } },
            author: "p-2",
            own: true,
        };
        const seeded = spawnSync(program, ["gateway", "--seed", JSON.stringify(statement)], { env, encoding: "utf8" });
        if (seeded.status !== 0) throw new Error(`own note ${index}: ${seeded.stdout} ${seeded.stderr}`);
        ownNotes += 1;
    }
}
await other.close();
const b = new Gateway(program, root);
await b.bind(bind(wsB, "p-1"));
const keysB: string[] = [];
for (const [index, turn] of world.turns.entries()) keysB.push(await put(b, wsB, index, turn.user));

// The control: the second principal finds its own notes in `twin-a`, so they are there to be seen.
const second = new Gateway(program, root);
await second.bind(bind(wsA, "p-2"));
const control = await second.send("find", { query: world.pairs[0].subject, sources: ["memory"], limit: 32, deadline_ms: 5000 });
const reader = await a.send("find", { query: world.pairs[0].subject, sources: ["memory"], limit: 32, deadline_ms: 5000 });
// biome-ignore lint/suspicious/noExplicitAny: a result as the line holds it.
const own = (answer: any) => (answer.results as any[]).filter((result) => result.provenance?.scope === "principal").length;
await second.close();

// The Finds, asked of both as the same principal.
const turnOf = (keys: string[]) => new Map(keys.map((key, index) => [key, index]));
const [turnA, turnB] = [turnOf(keysA), turnOf(keysB)];
// biome-ignore lint/suspicious/noExplicitAny: an answer as the line holds it.
const shape = (answer: any, turns: Map<string, number>) =>
    JSON.stringify({
        // biome-ignore lint/suspicious/noExplicitAny: a result as the line holds it.
        results: (answer.results as any[]).map((result) => ({ ...result, key: turns.get(result.key) ?? `unknown ${result.key}` })),
        sources: answer.sources,
    });
const kinds: [string, (pair: Pair) => string][] = [
    ["question", (pair) => pair.question],
    ["subject", (pair) => pair.subject],
    ["held-stale", (pair) => `Is the ${pair.subject} still ${pair.stale_value}?`],
    ["held-live", (pair) => `Is the ${pair.subject} still ${pair.live_value}?`],
    ["statement-stale", (pair) => pair.stale_statement],
];
const count = { finds: 0, equal: 0, different: 0, results: 0, with_recency: 0 };
const different: string[] = [];
for (const [kind, wording] of kinds) {
    for (const limit of [1, 2, 8, 32]) {
        for (const pair of world.pairs) {
            const request = { query: wording(pair), sources: ["memory"], limit, deadline_ms: 5000 };
            const [inA, inB] = [await a.send("find", request), await b.send("find", request)];
            const [shapeA, shapeB] = [shape(inA.body, turnA), shape(inB.body, turnB)];
            count.finds += 1;
            count.results += inA.body.results.length;
            // biome-ignore lint/suspicious/noExplicitAny: a result as the line holds it.
            count.with_recency += (inA.body.results as any[]).filter((result) => typeof result.recency === "number").length;
            if (shapeA === shapeB) count.equal += 1;
            else {
                count.different += 1;
                if (different.length < 6) different.push(`${kind} ${limit} ${pair.task}`, shapeA, shapeB);
            }
        }
    }
}
await a.close();
await b.close();
const lines = [
    `workspaces: ${wsA} (the world, ${ownNotes} notes of a second principal's own and, on the same store, ${inOther} records of ${wsOther} written between its turns), ${wsB} (the world alone)`,
    `control: the second principal's Find of "${world.pairs[0].subject}" at limit 32 holds ${control.body.results.length} results, ${own(control.body)} of scope principal; the reader's holds ${reader.body.results.length}, ${own(reader.body)} of scope principal`,
    `finds compared: ${count.finds}; equal in every result (turn, revision, label, provenance, recency) and every report: ${count.equal}; different: ${count.different}`,
    `results in twin-a's answers: ${count.results}; with a recency: ${count.with_recency}`,
    ...different,
];
writeFileSync(`${outDir}/${label}-twins.txt`, `${lines.join("\n")}\n`);
writeFileSync(`${outDir}/${label}-twins-keys.json`, JSON.stringify({ a: keysA, b: keysB }));
console.log(lines.join("\n"));
