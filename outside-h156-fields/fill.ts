// Fills one project's memory through the capture interface the plugins use:
// memory.capture (the typed lines of a session) -> memory.capture.next (the daemon's extraction work)
// -> memory.capture.submit (the answer a summarizer model would give, scripted here).
// Usage: bun fill.ts <from-index> <to-index> <log.jsonl>
import { appendFileSync } from "node:fs";
import { firstPass, now, open } from "./lib";

const from = Number(process.argv[2]);
const to = Number(process.argv[3]);
const log = process.argv[4];
const PER_SESSION = 32;
const NOUNS = ["ledger", "parser", "router", "cache", "index", "queue", "codec", "loader", "mapper", "planner",
    "sensor", "bridge", "packer", "tracer", "filter", "binder", "walker", "merger", "sorter", "linker"];
const RULES = [
    (n: string, w: string) => `In the ${n} module always name scratch files with the prefix ${w}.`,
    (n: string, w: string) => `The ${n} service keeps its retry limit in the setting ${w}.`,
    (n: string, w: string) => `Never merge a change to the ${n} package before the check ${w} has passed.`,
    (n: string, w: string) => `We decided that the ${n} component writes its reports to the bucket ${w}.`,
    (n: string, w: string) => `The owner of the ${n} pipeline is the team ${w}.`,
];
const CATEGORIES = ["PROJECT_RULES", "CONFIG_VALUES", "CONSTRAINTS", "ARCHITECTURE", "NAMING"];

/** Statement number `i`: made-up words that can be counted, `zq` and seven digits. */
export function statement(i: number): string {
    const word = `zq${String(i).padStart(7, "0")}`;
    return RULES[i % RULES.length](`${NOUNS[i % NOUNS.length]}${Math.floor(i / NOUNS.length)}`, word);
}

function answer(prompt: string, first: number): string {
    const sources = JSON.parse(prompt).messages as { id: string; role: string; text: string }[];
    return JSON.stringify({
        version: 1,
        decisions: sources.map((m) => {
            const i = Number(/zq(\d{7})/.exec(m.text)?.[1] ?? first);
            return {
                message_id: m.id,
                memories: [{
                    category: CATEGORIES[i % CATEGORIES.length],
                    content: m.text,
                    quote: m.text,
                    lifetime: "lasting",
                    // One statement in eight is passed on from another source: kept for search alone.
                    speaker: i % 8 === 7 ? "other" : "user",
                }],
            };
        }),
    });
}

for (let start = from; start < to; start += PER_SESSION) {
    const end = Math.min(to, start + PER_SESSION);
    const sessionNo = Math.floor(start / PER_SESSION);
    const harness = sessionNo % 2 === 0 ? "pi" : "opencode";
    const s = await open(harness, `h156-fill-${String(sessionNo).padStart(6, "0")}`);
    const t0 = now();
    await s.call(firstPass(s, statement(start), "a"));
    const t1 = now();
    const messages = [];
    for (let i = start; i < end; i++) messages.push({ id: `fill-${i}`, role: "user", text: statement(i) });
    const accepted = await s.call({ method: "memory.capture", messages });
    const t2 = now();
    if (accepted.state !== "accepted") throw new Error(`capture at ${start}: ${JSON.stringify(accepted).slice(0, 300)}`);
    let nextMs = 0;
    let submitMs = 0;
    let promptBytes = 0;
    let existing = 0;
    let rounds = 0;
    for (;;) {
        const a = now();
        const next = await s.call({ method: "memory.capture.next" });
        const b = now();
        nextMs += b - a;
        if (next.state === "ready") break;
        // A daemon that has just started answers `pending` while its kernel store opens.
        if (next.state === "pending" && now() - t2 < 180_000) {
            await new Promise((resolve) => setTimeout(resolve, 500));
            continue;
        }
        if (next.state !== "work") throw new Error(`next at ${start}: ${JSON.stringify(next).slice(0, 300)}`);
        rounds++;
        promptBytes += next.prompt.length;
        existing += (JSON.parse(next.prompt).existing_memories ?? []).length;
        const submitted = await s.call({
            method: "memory.capture.submit",
            lease: next.lease,
            model: next.model,
            output: answer(next.prompt, start),
        });
        submitMs += now() - b;
        if (submitted.state !== "processed") throw new Error(`submit at ${start}: ${JSON.stringify(submitted).slice(0, 300)}`);
    }
    const t3 = now();
    await s.close();
    appendFileSync(log, `${JSON.stringify({
        start, end, harness, at: new Date().toISOString(),
        pass_ms: +(t1 - t0).toFixed(2), capture_ms: +(t2 - t1).toFixed(2),
        next_ms: +nextMs.toFixed(2), submit_ms: +submitMs.toFixed(2), total_ms: +(t3 - t0).toFixed(2),
        rounds, prompt_bytes: promptBytes, existing,
    })}\n`);
}
process.exit(0);
