// run-a.ts: one workspace, two principals (alice, bob) and a version 1 reader (carol) on the tip's gateway.
// Hand-over 1: a typed sentence is read and stored (capture: offer, work, result with this seat's scripted output).
// Hand-over 2: it is corrected by somebody else. Hand-over 4: it is found by a search (Find and Read).
import { appendFileSync, writeFileSync } from "node:fs";
import { Gateway, sleep } from "./gw";

const OUT = "/data/tsw/tmp/h699.wuYfzp/run";
const OPS = ["find", "read", "write", "capture", "infer"];
const WS = process.argv[2] ?? "ws-h699";

/** The scripted reading: each message's whole text as one memory; a user's message that passes on another's words is `other`. */
function scripted(prompt: string): string {
    const { messages, existing_memories } = JSON.parse(prompt) as {
        messages: { id: string; role: string; text: string }[];
        existing_memories: { id: string; content: string; can_replace?: boolean }[];
    };
    const decisions = messages.map(({ id, role, text }) => {
        const token = /zq\d\d/.exec(text)?.[0] ?? "none";
        const held = existing_memories.find(({ content }) => content.includes(token));
        const changes = text.startsWith("From now on") || text.startsWith("Correction:");
        const memory: Record<string, unknown> = {
            category: role === "user" ? "PROJECT_RULES" : "ARCHITECTURE",
            content: text,
            quote: text,
        };
        if (role === "user") {
            memory.speaker = text.includes("wrote in the chat") ? "other" : "user";
            memory.lifetime = "lasting";
            if (changes && held?.can_replace) memory.replaces = held.id;
            else if (held && !changes) memory.duplicate_of = held.id;
        }
        return { message_id: id, memories: [memory] };
    });
    return JSON.stringify({ version: 1, decisions });
}

let pieces = 0;
/** Asks for work until `idle`, answers each piece by the script, and keeps each prompt and output. */
async function readAll(who: Gateway, label: string): Promise<void> {
    for (let idle = 0; idle < 6; ) {
        const work = await who.capture({ work: {} }, true);
        if (work.outcome !== "work") {
            idle += 1;
            await sleep(400);
            continue;
        }
        idle = 0;
        pieces += 1;
        const output = scripted(work.prompt);
        console.log(`${label} work ${pieces}: prompt ${work.prompt}`);
        console.log(`${label} work ${pieces}: scripted output ${output}`);
        appendFileSync(`${OUT}/run-a-works.jsonl`, `${JSON.stringify({ label, prompt: JSON.parse(work.prompt), output: JSON.parse(output) })}\n`);
        await who.capture({ result: { work_id: work.work_id, output } });
    }
}

const TOKENS = ["zq01", "zq02", "zq03", "zq04", "zq05", "zq06"];
/** Each token asked as `who`: the Find's results, and a Read of each. */
async function look(who: Gateway, label: string): Promise<Record<string, any[]>> {
    const seen: Record<string, any[]> = {};
    for (const token of TOKENS) {
        const found = await who.find(token);
        seen[token] = [];
        for (const result of found.results ?? []) {
            const read = await who.read(result.key, result.revision);
            seen[token].push({ find: result, read });
        }
    }
    console.log(`${label} SEEN ${JSON.stringify(seen)}`);
    return seen;
}

writeFileSync(`${OUT}/run-a-works.jsonl`, "");
const alice = await Gateway.bind("alice", { versions: [1, 2], workspace: WS, principal: "alice", host_session: "a-1", operations: OPS });
const bob = await Gateway.bind("bob", { versions: [1, 2], workspace: WS, principal: "bob", host_session: "b-1", operations: OPS });
const carol = await Gateway.bind("carol-v1", { versions: [1], workspace: WS, principal: "carol", host_session: "c-1", operations: ["find", "read"] });

console.log("## HAND-OVER 1: read and stored");
await alice.capture({
    offer: {
        parts: [
            { id: "p1", by: "user", text: "I review pull requests only in the morning, before nine zq01." },
            { id: "p2", by: "user", text: "Bob wrote in the chat: never rebase a shared branch zq04." },
            { id: "p3", by: "assistant", text: "The CI of this project runs on every push zq05." },
            { id: "p4", by: "tool", text: "total 12 drwxr-xr-x 2 alice alice 4096 notes zq06" },
        ],
    },
});
await readAll(alice, "alice");
const put = await alice.write({ put: { content: { category: "PROJECT_RULES", summary: "Alice prefers tabs over spaces in her own files zq02.", rationale: "said to the agent in review" } } });
await bob.capture({ offer: { parts: [{ id: "p1", by: "user", text: "Deploys go out on Thursdays only zq03." }] } });
await readAll(bob, "bob");

console.log("## HAND-OVER 4, first pass: found by a search, by each reader");
const first = { alice: await look(alice, "alice"), bob: await look(bob, "bob"), carol: await look(carol, "carol-v1") };

console.log("## HAND-OVER 2: corrected by somebody else");
const s1 = first.alice.zq01[0]?.find;
// bob corrects the workspace's record that alice put.
const corrected = await bob.write({ correct: { key: put.key, revision: put.revision, content: { category: "PROJECT_RULES", summary: "Use spaces, never tabs, in every file zq02.", rationale: "" } } });
await alice.read(put.key, put.revision);
if (corrected.revision !== undefined) await alice.read(put.key, corrected.revision);
// bob tries alice's own captured record; alice tries it herself through `write`.
if (s1) {
    await bob.write({ correct: { key: s1.key, revision: s1.revision, content: { category: "PROJECT_RULES", summary: "Reviews happen at any hour zq01.", rationale: "" } } });
    await alice.write({ correct: { key: s1.key, revision: s1.revision, content: { category: "PROJECT_RULES", summary: "I review pull requests only after lunch zq01.", rationale: "" } } });
}
// A typed correction, read by the scripted model: alice changes her own sentence; bob types against the workspace's record.
await alice.capture({ offer: { parts: [{ id: "p5", by: "user", text: "From now on I review pull requests only after lunch zq01." }] } });
await readAll(alice, "alice");
await bob.capture({ offer: { parts: [{ id: "p2", by: "user", text: "Correction: nobody here uses tabs, spaces in every file zq02." }] } });
await readAll(bob, "bob");

console.log("## HAND-OVER 4, second pass: found by a search, by each reader");
const second = { alice: await look(alice, "alice"), bob: await look(bob, "bob"), carol: await look(carol, "carol-v1") };
writeFileSync(`${OUT}/run-a-seen.json`, JSON.stringify({ workspace: WS, put, corrected, first, second }, null, 1));
await alice.close();
await bob.close();
await carol.close();
