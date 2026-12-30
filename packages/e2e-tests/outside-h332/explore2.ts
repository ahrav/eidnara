// Exploration: the call sequence of one live fold (a summarizer run, the pass that renders it, Pi's eviction) in an in-process Pi session.
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { awaitStore, BASE_MS, body, pluginModules, textOf, userConfig } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

type Json = Record<string, unknown>;
const EVICTING = { compaction: { enabled: true, keepRecentTokens: 1 } };
const WINDOW = { limit: 200_000, input: 172_000 };
const SENTENCE = "The build reads its settings from a file and writes down what it found there. ";
const COUNT = Number(process.env.H332_COUNT ?? 80);
const TOKENS = Number(process.env.H332_TOKENS ?? 400);
const text = (n: number) => SENTENCE.repeat(Math.round(TOKENS / 16)) + body(n);
const short = (value: unknown, n = 160) => {
    const s = typeof value === "string" ? value : JSON.stringify(value);
    return s === undefined ? "undefined" : s.length > n ? `${s.slice(0, n)}…(${s.length})` : s;
};
const usage = { input: WINDOW.input, output: 0, cacheRead: 0, cacheWrite: 0, totalTokens: WINDOW.input, cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 } };
const message = (n: number, timestamp: number): Json =>
    n % 2 === 1
        ? { role: "user", content: [{ type: "text", text: text(n) }], timestamp }
        : { role: "assistant", content: [{ type: "text", text: text(n) }], api: "anthropic-messages", provider: "anthropic", model: "claude-sonnet-4-5", usage, stopReason: "stop", timestamp };

const fixtureBin = await buildDirectHostFixture();
const root = realpathSync(mkdtempSync(join(tmpdir(), "h332-x2-")));
const dataDir = join(root, "data");
mkdirSync(dataDir);
const stack = await HermeticHostStack.start({ dataDir, fixtureBin, startTimeoutMs: 120_000 });
await awaitStore(stack, root);
const session = "pi-live";
const project = join(root, "proj");
mkdirSync(project, { recursive: true });
const configHome = join(root, "config");
userConfig(configHome, stack.connectionFile);
const file = join(root, `${session}.jsonl`);
writeFileSync(
    file,
    [
        { type: "session", version: 3, id: session, timestamp: new Date(BASE_MS).toISOString(), cwd: project },
        ...Array.from({ length: COUNT }, (_, i) => ({ type: "message", id: `m${i + 1}`, parentId: i === 0 ? null : `m${i}`, timestamp: new Date(BASE_MS + (i + 1) * 1_000).toISOString(), message: message(i + 1, BASE_MS + (i + 1) * 1_000) })),
    ].map((line) => `${JSON.stringify(line)}\n`).join(""),
);
const { transport, agent, extension } = await pluginModules();
const original = transport.HostModuleTransport.prototype.call;
let n = 0;
transport.HostModuleTransport.prototype.call = async function recorded(this: unknown, args: { method: string; body: Json }) {
    const k = ++n;
    const b = args.body ?? {};
    const quiet = args.method.startsWith("memory.capture");
    const rows = (b.native_messages as { id: string }[] | undefined)?.map((r) => r.id);
    if (!quiet) console.log(`#${k} -> ${args.method} boundary=${short(b.boundary)} base=${short(b.base_revision, 12)} prev=${short(b.previous_output_revision, 30)} rows=${rows ? `${rows.length}[${rows[0]}..${rows.at(-1)}]` : "-"} usage=${short(b.usage)}`);
    try {
        const answer = (await original.call(this, args)) as Json;
        if (!quiet) {
            const { operations, timings, ...rest } = answer ?? {};
            console.log(`#${k} <- ${short(rest, 1400)} ops=${short((operations as Json[] | undefined)?.map((op) => (op.op === "keep" ? `keep:${op.source}:${op.start}+${op.count}` : `insert:${(op.values as unknown[]).length}`)))}`);
        }
        return answer;
    } catch (error) {
        console.log(`#${k} !! ${args.method} ${String(error)}`);
        throw error;
    }
};
process.env.XDG_CONFIG_HOME = configHome;
extension.__test.clearPiEidnaraActive();
let harness: any;
const countsUsage = (pi: { on(event: "message_end", handler: (event: { message: Json }) => unknown): void }): void => {
    pi.on("message_end", ({ message: answer }) => (answer.role !== "assistant" ? undefined : { message: { ...answer, usage } }));
};
harness = await agent.createTestAgentSession({ cwd: project, extensionFactories: [countsUsage, extension.default], sessionManager: agent.openSessionFile(file, project), contextWindow: WINDOW.limit, settings: EVICTING });
const identity = { project_root: project, harness: "pi", session };
const status = async () => (await stack.contextRequest(identity, { method: "session.status", session_id: session, include_history_segments_after_seq: -1 })) as Json;
try {
    for (let turn = 1; turn <= Number(process.env.H332_TURNS ?? 5); turn += 1) {
        console.log(`== turn ${turn}`);
        await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const first = COUNT + 2 * turn - 1;
        harness.respond([message(first + 1, Date.now())]);
        await harness.session.prompt(text(first));
        for (const end = Date.now() + 60_000; await stack.historySummarizerLive(); await Bun.sleep(5)) if (Date.now() > end) throw new Error("a summary did not end");
        await Bun.sleep(200);
        const request = harness.requests.at(-1)?.messages ?? [];
        console.log(`request: ${request.length} messages; [0]=${short(textOf(request[0]), 120)}`);
        const entries = harness.sessionManager.getEntries() as Json[];
        for (const entry of entries.filter((e) => e.type === "compaction")) console.log(`compaction entry: ${short({ ...entry, summary: short(entry.summary, 60), systemMessage: undefined }, 400)}`);
        const s = await status();
        const segments = s.history_segments as Json[];
        console.log(`status: boundary_present=${s.boundary_present} coverage_ordinal=${s.coverage_ordinal} max_sequence=${s.max_sequence} row_version=${s.row_version} segments=${segments.map((row) => `${row.sequence}:${row.start_message}-${row.end_message}`).join(" ")}`);
    }
} finally {
    transport.HostModuleTransport.prototype.call = original;
    await harness.dispose().catch(() => undefined);
    await stack.stop();
}
