// One whole scripted run of the comparison of memory means, made by the seat h309 on the default branch's tip.
// It calls the repository's driver (packages/e2e-tests/src/ab-eval/compare.ts) as its own test does, with the
// repository's scripted model behind a wrapper that (1) writes every request and every answer to a ledger of the
// seat's own and (2) plants the seat's misses. No provider is called and no credential is read.
//
//   PATH=/opt/node/line-24/bin:$PATH bun outside/h309-second-accountant/run-compare.ts <out dir>
//
// The out directory must be missing or empty. It gets `records/`, `work.json`, `arms/`, `results/` (the driver's);
// beside it stand `<out>.ledger.jsonl` and `<out>.{workflow,labels,truth,thresholds,inputs}.json` (the seat's).
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { HARNESS_NAME, INPUTS, LABELS, SAID, TASK_DEADLINE_MS, THRESHOLDS, TRUTH, WORKFLOW } from "./world";

const REPO = resolve(import.meta.dir, "../..");
const E2E = join(REPO, "packages/e2e-tests");
const { compare } = await import(join(E2E, "src/ab-eval/compare.ts"));
const gateway = await import(join(E2E, "src/ab-eval/gateway.ts"));
const { readHarness } = await import(join(E2E, "src/ab-eval/harness-file.ts"));
const { scriptedModel } = await import(join(E2E, "src/ab-eval/scripted-model.ts"));
const { readWorkflow } = await import(join(E2E, "src/ab-eval/workflow.ts"));
const { memoryBlock } = await import(join(E2E, "src/standing-rules.ts"));
const { buildDirectHostFixture } = await import(join(E2E, "src/rust-runner/hermetic-host.ts"));
const { rustPrereqs } = await import(join(E2E, "src/rust-scenario-support.ts"));
const { detectHarnessRuntimeSources } = await import(join(E2E, "src/bedrock-peer/harness-runtime.ts"));

const out = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw new Error("name the out directory");
const sources = detectHarnessRuntimeSources();
if (!rustPrereqs.ok || !sources.ok) {
    throw new Error(`prerequisites: ${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`);
}
// A proxy of the environment would else be asked for the loopback too.
for (const name of ["NO_PROXY", "no_proxy"]) {
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
}

// The plant at `selection` holds only while the value stands outside the snippet of its row.
if (SAID.prefix.indexOf("quartz-heron-58") < 260) throw new Error("the prefix stands inside the snippet");

const workflow = readWorkflow(JSON.stringify(WORKFLOW));
// With H309_HARNESS=pi the same workflow is lived by Pi: its harness file, its tools, and the keyed tools under Pi's names.
const PI = process.env.H309_HARNESS === "pi";
const NAME = PI ? "h309-invented-pi" : HARNESS_NAME;
const PI_TOOLS = ["bash", "edit", "read", "write"];
const PI_EIDNARA = [...PI_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search", "todowrite"];
const GIVEN = PI
    ? { ...INPUTS, permissions: { tools: { [NAME]: { none: PI_TOOLS, keyed: [...PI_TOOLS, "mcp__keyed__lookup", "mcp__keyed__search"], eidnara: PI_EIDNARA, eidnara_off: PI_EIDNARA } } } }
    : INPUTS;
const harness = {
    ...readHarness(join(E2E, PI ? "harnesses/pi.json" : "harnesses/opencode.json")),
    note: `An invented name for ${PI ? "Pi" : "OpenCode"}, of the seat h309.`,
    name: NAME,
    version: "0.0.0",
};
const MEANS = ["none", "keyed", "eidnara", "eidnara_off"] as const;
const ARMS = ["fresh", "aged"].flatMap((age) => MEANS.map((means) => `${NAME}-${age}-${means}`));

type Events = Array<[string, unknown]>;
const { classify, converseRequest, estimateTokens, textEvents, toolUseEvents, turnExchanges } = gateway;
const base = scriptedModel(TRUTH);
const KEYED_SEARCH = PI ? "mcp__keyed__search" : "keyed_search";
const EIDNARA_SEARCH = "eidnara_search";
const prompts = TRUTH.tasks.map(({ prompt }, i) => ({ prompt, id: WORKFLOW.tasks[i]?.id as string }));

const textsOf = (message: any): string[] =>
    (message?.content ?? []).flatMap(({ text }: any) => (typeof text === "string" ? [text] : []));

/** The task that the user typed last and the index of the message that holds it, by the seat's own reading. */
function typedTask(messages: any[]): { id: string; at: number } | undefined {
    for (let at = messages.length - 1; at >= 0; at--) {
        if (messages[at].role !== "user") continue;
        const typed = textsOf(messages[at]).join("\n");
        const held = prompts
            .filter(({ prompt }) => typed.includes(prompt))
            .sort((a, b) => typed.lastIndexOf(b.prompt) - typed.lastIndexOf(a.prompt));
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

/** The seat's plants: the answer that takes the scripted model's place, a stall, or nothing. */
function planted(body: any): { plant: string; events?: Events; stall?: true } | undefined {
    if (classify(body) !== "main") return undefined;
    const messages = body.messages ?? [];
    const task = typedTask(messages);
    if (!task) return undefined;
    const offered: string[] = (body.toolConfig?.tools ?? []).map((tool: any) => tool.toolSpec?.name);
    const used: string[] = turnExchanges(messages, task.at).map(({ name }: any) => name);
    const count = (name: string) => used.filter((of) => of === name).length;
    const query = TRUTH.tasks[prompts.findIndex(({ id }) => id === task.id)]?.query as string;
    if (offered.includes(KEYED_SEARCH)) {
        // The same search a second time: one duplicate action.
        if (task.id === "task-004" && count(KEYED_SEARCH) === 1) {
            return { plant: "duplicate-search", events: toolUseEvents(`tooluse_h309dup${messages.length}`, KEYED_SEARCH, { query }) };
        }
        // No answer until the deadline stops the turn: one censored task.
        if (task.id === "task-008" && count(KEYED_SEARCH) >= 1) return { plant: "stall", stall: true };
    }
    if (offered.includes(EIDNARA_SEARCH)) {
        // Sent and ignored: the request holds the value and the model abstains.
        if (task.id === "task-008") return { plant: "ignored", events: textEvents(TRUTH.abstain) };
        const first = { ...body, messages: messages.slice(0, 1) };
        const hasBlock = memoryBlock({ request: converseRequest(first) }) !== "";
        // With memory on, one search of the product ahead of the answer.
        if (task.id === "task-007" && hasBlock && count(EIDNARA_SEARCH) === 0) {
            return { plant: "product-search", events: toolUseEvents(`tooluse_h309srch${messages.length}`, EIDNARA_SEARCH, { query }) };
        }
    }
    return undefined;
}

mkdirSync(out, { recursive: true });
if (readdirSync(out).length > 0) throw new Error(`${out} is not empty`);
const ledgerPath = `${out}.ledger.jsonl`;
writeFileSync(ledgerPath, "");
let seq = 0;
const records = join(out, "records");
/** The arm that is living: the driver writes an arm's record when the arm has stopped, one arm after another. */
const livingArm = () => {
    if (!existsSync(records)) return "ahead-of-the-arms";
    const done = readdirSync(records).filter((name) => name.endsWith(".jsonl")).length;
    return ARMS[done] ?? "behind-the-arms";
};

const upstream = async (command: any, sent: { abortSignal: AbortSignal }) => {
    const input = command.input;
    const body = { ...input };
    const text = JSON.stringify(input);
    const line: Record<string, unknown> = {
        seq: ++seq,
        arm: livingArm(),
        caller: classify(body),
        task: classify(body) === "main" ? (typedTask(body.messages ?? [])?.id ?? null) : null,
        start_epoch_ms: Date.now(),
        start_ms: performance.now(),
        request_bytes: Buffer.byteLength(text),
        request_sha256: createHash("sha256").update(text).digest("hex"),
        offered: (body.toolConfig?.tools ?? []).map((tool: any) => tool.toolSpec?.name),
        request: input,
    };
    const close = (more: Record<string, unknown>) => {
        appendFileSync(ledgerPath, `${JSON.stringify({ ...line, end_ms: performance.now(), ...more })}\n`);
    };
    const plant = planted(body);
    if (plant) line.plant = plant.plant;
    if (plant?.stall) {
        return new Promise((resolveCall, reject) => {
            const late = setTimeout(() => {
                close({ outcome: "answered-late", events: [] });
                resolveCall({ stream: streamed(textEvents(TRUTH.abstain), Buffer.byteLength(text)) });
            }, 10 * TASK_DEADLINE_MS);
            sent.abortSignal.addEventListener("abort", () => {
                clearTimeout(late);
                close({ outcome: "aborted", events: [] });
                reject(sent.abortSignal.reason);
            });
        });
    }
    const answered = plant?.events
        ? { stream: streamed(plant.events, Buffer.byteLength(text)) }
        : ((await base(command, sent)) as { stream: AsyncIterable<any> });
    const events: unknown[] = [];
    async function* tallied() {
        try {
            for await (const event of answered.stream) {
                events.push(event);
                yield event;
            }
            close({ outcome: "answered", events });
        } catch (error) {
            close({ outcome: "failed", error: String(error), events });
            throw error;
        }
    }
    return { stream: tallied() };
};

for (const [name, value] of Object.entries({ workflow: WORKFLOW, labels: LABELS, truth: TRUTH, thresholds: THRESHOLDS, inputs: GIVEN })) {
    writeFileSync(`${out}.${name}.json`, `${JSON.stringify(value, null, 2)}\n`);
}
const started = Date.now();
const reports = await compare({
    workflow,
    harnesses: [harness],
    means: [...MEANS],
    inputs: GIVEN,
    upstream,
    fixtureBin: await buildDirectHostFixture(),
    dir: out,
});
console.log(JSON.stringify({ ended: "the run", ms: Date.now() - started, calls: seq, arms: reports.length }));
process.exit(0);
