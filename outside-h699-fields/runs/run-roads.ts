// run-roads.ts: the gateway's side of one project that two named people also work in with Pi (the daemon of host2.sh).
// First pass: what the gateway answers of the notes that mirel's agent wrote in Pi. Then typed sentences enter by the
// gateway's `capture`, mirel writes a note by `put`, and tovik corrects the project's note that mirel's agent wrote.
import { appendFileSync, writeFileSync } from "node:fs";
import { Gateway, sleep } from "./gw";

const OUT = "/data/tsw/tmp/h699.wuYfzp/run";
const OPS = ["find", "read", "write", "capture", "infer"];
const DIRECTORY = process.argv[2] ?? "/data/tsw/tmp/h699.wuYfzp/proj2";
const FACT = process.argv[3] ?? "";
const mapped = { workspace: "ws-roads", directory: DIRECTORY, existing_project: true };

function scripted(prompt: string): string {
    const { messages } = JSON.parse(prompt) as { messages: { id: string; role: string; text: string }[] };
    const decisions = messages.map(({ id, role, text }) => ({
        message_id: id,
        memories: [{ category: "PROJECT_RULES", content: text, quote: text, ...(role === "user" ? { speaker: "user", lifetime: "lasting" } : {}) }],
    }));
    return JSON.stringify({ version: 1, decisions });
}

async function readAll(who: Gateway, label: string): Promise<void> {
    for (let idle = 0; idle < 6; ) {
        const work = await who.capture({ work: {} }, true);
        if (work.outcome !== "work") {
            idle += 1;
            await sleep(400);
            continue;
        }
        idle = 0;
        const output = scripted(work.prompt);
        console.log(`${label} work: prompt ${work.prompt}`);
        console.log(`${label} work: scripted output ${output}`);
        appendFileSync(`${OUT}/run-roads-works.jsonl`, `${JSON.stringify({ label, prompt: JSON.parse(work.prompt), output: JSON.parse(output) })}\n`);
        await who.capture({ result: { work_id: work.work_id, output } });
    }
}

const TOKENS = ["cq01", "cq02", "cq03", "cq04", "cq05", "cq06"];
async function look(who: Gateway, label: string): Promise<Record<string, any[]>> {
    const seen: Record<string, any[]> = {};
    for (const token of TOKENS) {
        const found = await who.find(token);
        seen[token] = [];
        for (const result of found.results ?? []) seen[token].push({ find: result, read: await who.read(result.key, result.revision) });
    }
    console.log(`${label} SEEN ${JSON.stringify(seen)}`);
    return seen;
}

writeFileSync(`${OUT}/run-roads-works.jsonl`, "");
const mirel = await Gateway.bind("mirel", { versions: [1, 2], principal: "mirel", host_session: "g-m", operations: OPS, ...mapped });
const tovik = await Gateway.bind("tovik", { versions: [1, 2], principal: "tovik", host_session: "g-t", operations: OPS, ...mapped });
const old = await Gateway.bind("reader-v1", { versions: [1], principal: "reader", host_session: "g-r", operations: ["find", "read"], ...mapped });

console.log("## first pass: the notes that mirel's agent wrote in Pi, as the gateway answers them");
const first = { mirel: await look(mirel, "mirel"), tovik: await look(tovik, "tovik"), old: await look(old, "reader-v1") };

console.log("## typed sentences by `capture`, a note by `put`, and tovik's correction of the project's note");
await mirel.capture({ offer: { parts: [{ id: "p1", by: "user", text: "Show me every diff in the pager cq01." }, { id: "p2", by: "user", text: "Keep every migration reversible cq05." }] } });
await readAll(mirel, "mirel");
await tovik.capture({ offer: { parts: [{ id: "p1", by: "user", text: "Start every branch name with the prefix cq04." }] } });
await readAll(tovik, "tovik");
const put = await mirel.write({ put: { content: { category: "PROJECT_RULES", summary: "The staging bucket is emptied every Sunday cq06.", rationale: "" } } });
const fact = first.tovik.cq03[0]?.find;
const corrected = fact
    ? await tovik.write({ correct: { key: fact.key, revision: fact.revision, content: { category: "PROJECT_RULES", summary: "The nightly build writes every log below the directory cq03 and rotates it weekly.", rationale: "" } } })
    : undefined;
// tovik tries mirel's own note by the id that Pi gave it.
if (FACT) await tovik.read(FACT, 1);

console.log("## second pass");
const second = { mirel: await look(mirel, "mirel"), tovik: await look(tovik, "tovik"), old: await look(old, "reader-v1") };
writeFileSync(`${OUT}/run-roads-seen.json`, JSON.stringify({ directory: DIRECTORY, put, corrected, first, second }, null, 1));
await mirel.close();
await tovik.close();
await old.close();
