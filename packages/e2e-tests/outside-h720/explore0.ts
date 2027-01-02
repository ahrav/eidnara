// Outside seat h720: the call sequence of a fold in an in-process Pi session over the real fixture daemon, at the tip.
// Run from packages/e2e-tests: bun outside-h720/explore0.ts <scratch-dir>
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { awaitStore, pluginModules, userConfig } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { type Json, requestView, textFor, usageOf, writeSession } from "./lib";

const SCRATCH = process.argv[2] as string;
const COUNT = 80;
const TOKENS = 400;
const WINDOW = 200_000;
const short = (value: unknown, n = 200) => {
    const text = typeof value === "string" ? value : JSON.stringify(value);
    return text === undefined ? "undefined" : text.length > n ? `${text.slice(0, n)}…(${text.length})` : text;
};

const fixtureBin = await buildDirectHostFixture();
const root = realpathSync(mkdtempSync(join(SCRATCH, "x0-")));
const dataDir = join(root, "d");
mkdirSync(dataDir);
const stack = await HermeticHostStack.start({ dataDir, fixtureBin, startTimeoutMs: 120_000 });
await awaitStore(stack, root);
const session = "s";
const project = join(root, "proj");
const configHome = join(root, "config");
mkdirSync(project, { recursive: true });
userConfig(configHome, stack.connectionFile);
const file = join(root, `${session}.jsonl`);
writeSession(file, session, project, COUNT, TOKENS, 172_000);

const { transport, agent, extension } = await pluginModules();
const original = transport.HostModuleTransport.prototype.call;
let n = 0;
transport.HostModuleTransport.prototype.call = async function recorded(this: unknown, args: { method: string; body: Json }) {
    const k = ++n;
    const b = args.body ?? {};
    const rows = (b.native_messages as { id: string }[] | undefined)?.map((r) => r.id);
    console.log(
        `#${k} -> ${args.method} boundary=${short(b.boundary)} base=${short(b.base_revision, 14)} prev=${short(b.previous_output_revision, 14)} rows=${rows ? `${rows.length}[${rows[0]}..${rows.at(-1)}]` : "-"}`,
    );
    try {
        const answer = (await original.call(this, args)) as Json;
        const { operations, ...rest } = answer ?? {};
        console.log(
            `#${k} <- ${short(rest, 1200)} ops=${short((operations as Json[] | undefined)?.map((op) => (op.op === "keep" ? `keep:${op.source}:${op.start}+${op.count}` : `insert:${(op.values as unknown[]).length}`)))}`,
        );
        return answer;
    } catch (error) {
        console.log(`#${k} !! ${String(error)}`);
        throw error;
    }
};
process.env.XDG_CONFIG_HOME = configHome;
extension.__test.clearPiEidnaraActive();
let input = 172_000;
type Pi = { on(event: string, handler: (event: Json, ctx: unknown) => unknown): void };
const probes = (pi: Pi): void => {
    pi.on("message_end", ({ message }) => {
        const answer = message as Json;
        return answer.role === "assistant" ? { message: { ...answer, usage: usageOf(input) } } : undefined;
    });
    for (const name of ["agent_end", "session_before_compact", "session_compact", "session_tree", "agent_settled"])
        pi.on(name, () => {
            console.log(`   event ${name}`);
        });
};
const harness = await agent.createTestAgentSession({
    cwd: project,
    extensionFactories: [probes, extension.default],
    sessionManager: agent.openSessionFile(file, project),
    contextWindow: WINDOW,
    settings: { compaction: { enabled: true, keepRecentTokens: 1 } },
});
const status = async () =>
    (await stack.contextRequest(
        { project_root: project, harness: "pi", session },
        { method: "session.status", session_id: session, include_history_segments_after_seq: -1 },
    )) as Json;
try {
    for (let turn = 1; turn <= 5; turn += 1) {
        input = turn <= 2 ? 172_000 : 20_000;
        await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const first = COUNT + 2 * turn - 1;
        console.log(`== turn ${turn}: prompt ${first}`);
        harness.respond([
            {
                role: "assistant",
                content: [{ type: "text", text: textFor(first + 1, TOKENS) }],
                api: "faux",
                provider: "faux",
                model: "faux-model",
                usage: usageOf(input),
                stopReason: "stop",
                timestamp: Date.now(),
            } as never,
        ]);
        await harness.session.prompt(textFor(first, TOKENS));
        await Bun.sleep(500);
        for (const end = Date.now() + 60_000; await stack.historySummarizerLive(); await Bun.sleep(5))
            if (Date.now() > end) throw new Error("a summary did not end");
        await Bun.sleep(200);
        const request = harness.requests.at(-1)?.messages ?? [];
        const view = requestView(request);
        console.log(`request: ${view.count} msgs shape=${view.shape.join(" ").slice(0, 400)}`);
        console.log(`request ranges=${view.ranges.join(",")} told=${short(view.told, 300)} heads=${short(view.heads, 2500)}`);
        const entries = harness.sessionManager.getEntries() as unknown as Json[];
        console.log(`entries: ${entries.length}; tail: ${entries.slice(-5).map((e) => `${e.type}:${e.id}`).join(" ")}`);
        for (const entry of entries.filter((e) => e.type === "compaction"))
            console.log(`compaction entry: ${short({ ...entry, summary: short(entry.summary, 1500) }, 2400)}`);
        const s = await status();
        const { history_segments, ...rest } = s;
        console.log(`status: ${short(rest, 2000)}`);
        console.log(`segments: ${(history_segments as Json[]).length} last=${short((history_segments as Json[]).at(-1), 900)}`);
    }
    const last = harness.requests.at(-1)?.messages ?? [];
    console.log("==== first message of the last request, whole:");
    console.log(JSON.stringify(last[0]).slice(0, 6000));
    console.log("==== second message of the last request:");
    console.log(JSON.stringify(last[1]).slice(0, 1500));
} finally {
    transport.HostModuleTransport.prototype.call = original;
    await Promise.race([harness.dispose().catch(() => undefined), Bun.sleep(3_000)]);
    await stack.stop();
    process.exit(0);
}
