// run-c.ts: what one person's typed sentence does to a record of the whole workspace that another person's `put` wrote.
// bob repeats the words of alice's workspace note (the scripted reading names it under `duplicate_of`, as the work's
// system text asks), and bob types a change of a second note (the scripted reading names it under `replaces`, though the
// work shows `can_replace: false`: a model that errs).
import { appendFileSync, writeFileSync } from "node:fs";
import { Gateway, sleep } from "./gw";

const OUT = "/data/tsw/tmp/h699.wuYfzp/run";
const OPS = ["find", "read", "write", "capture", "infer"];
const WS = process.argv[2] ?? "ws-h699-c";

function scripted(prompt: string): string {
    const { messages, existing_memories } = JSON.parse(prompt) as {
        messages: { id: string; role: string; text: string }[];
        existing_memories: { id: string; content: string; can_replace?: boolean }[];
    };
    const decisions = messages.map(({ id, role, text }) => {
        const token = /zr\d\d/.exec(text)?.[0] ?? "none";
        const held = existing_memories.find(({ content }) => content.includes(token));
        const memory: Record<string, unknown> = { category: "PROJECT_RULES", content: text, quote: text };
        if (role === "user") {
            memory.speaker = "user";
            memory.lifetime = "lasting";
            if (held && text.startsWith("From now on")) memory.replaces = held.id;
            else if (held) memory.duplicate_of = held.id;
        }
        return { message_id: id, memories: [memory] };
    });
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
        appendFileSync(`${OUT}/run-c-works.jsonl`, `${JSON.stringify({ label, prompt: JSON.parse(work.prompt), output: JSON.parse(output) })}\n`);
        await who.capture({ result: { work_id: work.work_id, output } });
    }
}

const TOKENS = ["zr02", "zr03"];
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

writeFileSync(`${OUT}/run-c-works.jsonl`, "");
const alice = await Gateway.bind("alice", { versions: [1, 2], workspace: WS, principal: "alice", host_session: "a-1", operations: OPS });
const bob = await Gateway.bind("bob", { versions: [1, 2], workspace: WS, principal: "bob", host_session: "b-1", operations: OPS });
const carol = await Gateway.bind("carol-v1", { versions: [1], workspace: WS, principal: "carol", host_session: "c-1", operations: ["find", "read"] });

const n1 = await alice.write({ put: { content: { category: "PROJECT_RULES", summary: "Use spaces, never tabs, in every file zr02.", rationale: "" } } });
const n2 = await alice.write({ put: { content: { category: "PROJECT_RULES", summary: "Deploys go out on Thursdays only zr03.", rationale: "" } } });
console.log("## before bob types");
const before = { alice: await look(alice, "alice"), bob: await look(bob, "bob"), carol: await look(carol, "carol-v1") };

console.log("## bob repeats the words of the first note, and types a change of the second");
await bob.capture({ offer: { parts: [{ id: "p1", by: "user", text: "Use spaces, never tabs, in every file zr02." }] } });
await readAll(bob, "bob");
await bob.capture({ offer: { parts: [{ id: "p2", by: "user", text: "From now on deploys go out on Fridays only zr03." }] } });
await readAll(bob, "bob");

console.log("## after bob typed");
const after = { alice: await look(alice, "alice"), bob: await look(bob, "bob"), carol: await look(carol, "carol-v1") };
for (const who of [alice, bob, carol]) {
    await who.read(n1.key, n1.revision);
    await who.read(n2.key, n2.revision);
}
writeFileSync(`${OUT}/run-c-seen.json`, JSON.stringify({ workspace: WS, n1, n2, before, after }, null, 1));
await alice.close();
await bob.close();
await carol.close();
