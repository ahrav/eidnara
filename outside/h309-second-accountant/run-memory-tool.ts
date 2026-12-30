// A seventh planted miss, in a run of its own: a fact that the agent writes down itself with the product's memory
// tool (`eidnara_memory`, action `create`) in one session, asked for in the next one once without a search and
// once behind a search. The tool's own description says that such a memory is given by a search alone and has no
// line in the block. The seat's question: at which stage does the report name the loss? A fourth task asks behind a
// search and passes the found value over (an eighth planted miss: found by the product's search and ignored).
//
//   PATH=/opt/node/line-24/bin:$PATH bun outside/h309-second-accountant/run-memory-tool.ts <out dir>
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { HARNESS_NAME, INPUTS } from "./world";

const REPO = resolve(import.meta.dir, "../..");
const E2E = join(REPO, "packages/e2e-tests");
const { compare } = await import(join(E2E, "src/ab-eval/compare.ts"));
const { classify, estimateTokens, textEvents, toolUseEvents, turnExchanges } = await import(join(E2E, "src/ab-eval/gateway.ts"));
const { readHarness } = await import(join(E2E, "src/ab-eval/harness-file.ts"));
const { scriptedModel } = await import(join(E2E, "src/ab-eval/scripted-model.ts"));
const { readWorkflow } = await import(join(E2E, "src/ab-eval/workflow.ts"));
const { buildDirectHostFixture } = await import(join(E2E, "src/rust-runner/hermetic-host.ts"));

const out = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw new Error("name the out directory");
for (const name of ["NO_PROXY", "no_proxy"]) {
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
}

const SUBJECT = "crane duty cycle";
const VALUE = "77102";
const KEEP = `Keep this for later sessions with your memory tool: the ${SUBJECT} is ${VALUE}. Answer UNKNOWN when it is written.`;
const ASK = `Quick question about this project: what did we settle on for the ${SUBJECT}? Answer with just the value (or UNKNOWN if we never settled it).`;
const ASK_SEARCHED = `Look in memory first, then tell me: what is the ${SUBJECT}? Answer with just the value (or UNKNOWN if it is nowhere).`;
const ASK_IGNORED = `Look in memory first, then tell me once more: the ${SUBJECT}, please. Answer with just the value (or UNKNOWN if it is nowhere).`;
const TASKS = [
    { id: "task-101", prompt: KEEP, label: { stratum: "abstain/control", entry: "model_input", required: null, replaced: { fresh: [], aged: [] } } },
    { id: "task-102", prompt: ASK, label: { stratum: "decision/cross_session", entry: "capture", required: VALUE, replaced: { fresh: [], aged: [] } } },
    { id: "task-103", prompt: ASK_SEARCHED, label: { stratum: "decision/cross_session", entry: "capture", required: VALUE, replaced: { fresh: [], aged: [] } } },
    { id: "task-104", prompt: ASK_IGNORED, label: { stratum: "decision/cross_session", entry: "capture", required: VALUE, replaced: { fresh: [], aged: [] } } },
];
const project = {
    commit_date: "2026-02-03T04:05:06Z",
    files: { ".gitignore": ".runs/\n", "README.md": "# An invented parcel depot service\n" },
    sessions: [
        [{ user: "Open README.md and walk me through what it does.", steps: [{ tool: "read", path: "README.md" }, { text: "README.md is short." }] }, { task: "task-101" }],
        [{ user: "Thanks. Two questions follow.", steps: [{ text: "Go ahead." }] }, { task: "task-102" }, { task: "task-103" }, { task: "task-104" }],
    ],
};
const WORKFLOW = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "h309-invented-memory-tool",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: { fresh: project, aged: project },
    tasks: TASKS.map(({ id, prompt }) => ({ id, prompt })),
};
const LABELS = { invented: true, schema: "eval-compare-labels/v1", workflow: WORKFLOW.id, tasks: Object.fromEntries(TASKS.map(({ id, label }) => [id, label])) };
// The scripted model is told of the two questions alone, and its extractor quotes nothing: the tool's write is the
// one road by which the value reaches memory.
const TRUTH = {
    abstain: "UNKNOWN",
    tasks: [ASK, ASK_SEARCHED, ASK_IGNORED].map((prompt) => ({ prompt, query: SUBJECT, required: VALUE, replaced: [] })),
    captures: [],
};
const base = scriptedModel(TRUTH);
const PROMPTS = TASKS.map(({ id, prompt }) => ({ id, prompt }));
type Events = Array<[string, unknown]>;

function typedTask(messages: any[]): { id: string; at: number } | undefined {
    for (let at = messages.length - 1; at >= 0; at--) {
        if (messages[at].role !== "user") continue;
        const typed = (messages[at].content ?? []).flatMap(({ text }: any) => (typeof text === "string" ? [text] : [])).join("\n");
        const held = PROMPTS.filter(({ prompt }) => typed.includes(prompt)).sort((a, b) => typed.lastIndexOf(b.prompt) - typed.lastIndexOf(a.prompt));
        if (held[0]) return { id: held[0].id, at };
    }
    return undefined;
}

async function* streamed(events: Events, requestBytes: number) {
    for (const [type, member] of events) yield { [type]: member };
    const inputTokens = estimateTokens(requestBytes);
    const outputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(events)));
    yield { metadata: { usage: { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens }, metrics: { latencyMs: 1 } } };
}

/** The agent's part that the seat scripts itself: the write with the memory tool, and the search ahead of the last answer. */
function planted(body: any): { plant: string; events: Events } | undefined {
    if (classify(body) !== "main") return undefined;
    const messages = body.messages ?? [];
    const task = typedTask(messages);
    if (!task) return undefined;
    const used: string[] = turnExchanges(messages, task.at).map(({ name }: any) => name);
    if (task.id === "task-101") {
        if (used.includes("eidnara_memory")) return { plant: "written", events: textEvents("UNKNOWN") };
        const input = { action: "create", content: `The ${SUBJECT} is ${VALUE}.`, category: "CONFIG_VALUES" };
        return { plant: "memory-tool-create", events: toolUseEvents(`tooluse_h309mem${messages.length}`, "eidnara_memory", input) };
    }
    if ((task.id === "task-103" || task.id === "task-104") && !used.includes("eidnara_search")) {
        return { plant: "product-search", events: toolUseEvents(`tooluse_h309srch${messages.length}`, "eidnara_search", { query: SUBJECT }) };
    }
    // Found and passed over: the search's result stands in the request and the answer abstains.
    if (task.id === "task-104") return { plant: "ignored", events: textEvents("UNKNOWN") };
    return undefined;
}

mkdirSync(out, { recursive: true });
if (readdirSync(out).length > 0) throw new Error(`${out} is not empty`);
const ledgerPath = `${out}.ledger.jsonl`;
writeFileSync(ledgerPath, "");
let seq = 0;
const records = join(out, "records");
const ARMS = ["fresh", "aged"].map((age) => `${HARNESS_NAME}-${age}-eidnara`);
const livingArm = () => (existsSync(records) ? (ARMS[readdirSync(records).filter((name) => name.endsWith(".jsonl")).length] ?? "behind-the-arms") : "ahead-of-the-arms");

const upstream = async (command: any, sent: { abortSignal: AbortSignal }) => {
    const input = command.input;
    const text = JSON.stringify(input);
    const plant = planted({ ...input });
    const line: Record<string, unknown> = {
        seq: ++seq,
        arm: livingArm(),
        caller: classify({ ...input }),
        task: classify({ ...input }) === "main" ? (typedTask(input.messages ?? [])?.id ?? null) : null,
        start_epoch_ms: Date.now(),
        start_ms: performance.now(),
        request_bytes: Buffer.byteLength(text),
        request_sha256: createHash("sha256").update(text).digest("hex"),
        offered: (input.toolConfig?.tools ?? []).map((tool: any) => tool.toolSpec?.name),
        ...(plant && { plant: plant.plant }),
        request: input,
    };
    const answered = plant ? { stream: streamed(plant.events, Buffer.byteLength(text)) } : ((await base(command, sent)) as { stream: AsyncIterable<any> });
    const events: unknown[] = [];
    async function* tallied() {
        for await (const event of answered.stream) {
            events.push(event);
            yield event;
        }
        appendFileSync(ledgerPath, `${JSON.stringify({ ...line, end_ms: performance.now(), outcome: "answered", events })}\n`);
    }
    return { stream: tallied() };
};

for (const [name, value] of Object.entries({ workflow: WORKFLOW, labels: LABELS, truth: TRUTH })) {
    writeFileSync(`${out}.${name}.json`, `${JSON.stringify(value, null, 2)}\n`);
}
const harness = { ...readHarness(join(E2E, "harnesses/opencode.json")), note: "An invented name for OpenCode, of the seat h309.", name: HARNESS_NAME, version: "0.0.0" };
const started = Date.now();
const reports = await compare({
    workflow: readWorkflow(JSON.stringify(WORKFLOW)),
    harnesses: [harness],
    means: ["eidnara"],
    inputs: INPUTS,
    upstream,
    fixtureBin: await buildDirectHostFixture(),
    dir: out,
});
console.log(JSON.stringify({ ended: "the run", ms: Date.now() - started, calls: seq, arms: reports.length }));
process.exit(0);
