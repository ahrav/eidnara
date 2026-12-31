/**
 * Outside seat h406 (explore, system; O5.3): one real Pi session (Pi in RPC mode, the repository's plugin, the
 * fixture daemon of this branch, the repository's mock provider) in which a person types a rule and then works
 * on until Eidnara folds several times. At the end the record holds what the daemon's ledger of this branch
 * (`edit_confirmation` of `session.status`, the lines `eidnara-edit-confirmation` of the daemon's log) says of
 * each answer: whether the request behind it named it as applied, and by which member.
 *
 * The frame of the run (the runners, the mock provider's answer, the configuration) is borrowed from seat h365's
 * `packages/e2e-tests/outside-h365/real-pi.ts` on `eid-outside/eid-1/outside-h365-ergonomics` (fa70716d1f).
 *
 * `H406_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h406/real-pi.ts`. Options by environment: `H406_NAME` (record's
 * name), `H406_TURNS` (prompts behind the first four, default 30), `H406_RESTART_AT` (a comma list of prompt
 * numbers behind which Pi's process is ended and begun anew on the same session file). No part of a tree that
 * lands; it asserts nothing about the product.
 */
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { publishedToolName } from "../src/scripted-tool-call";
import { ledgerLines, passLines, summarize } from "./ledger";

const SCRATCH = process.env.H406_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H406_SCRATCH names the seat's scratch directory");
const OUT = process.env.H406_OUT ?? join(SCRATCH, "out");
const NAME = process.env.H406_NAME ?? "real-pi";
const TURNS = Number(process.env.H406_TURNS ?? 30);
const RESTART_AT = new Set((process.env.H406_RESTART_AT ?? "").split(",").filter(Boolean).map(Number));
/** Tool calls that the model makes in each turn behind the first two, each a request of its own with a pass ahead of it. */
const TOOLS = Number(process.env.H406_TOOLS ?? 0);
/** `size`: the mock provider says that it counted each request at its bytes divided by 3.5, in place of 60,200 tokens always. */
const USAGE_BY_SIZE = process.env.H406_USAGE === "size";
const WINDOW = 70_000;
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(30);

mkdirSync(OUT, { recursive: true });
mkdirSync(tmpdir(), { recursive: true });
const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "h406-pi-host-")));
const dataDir = join(hostRoot, "data");
mkdirSync(dataDir, { recursive: true, mode: 0o700 });

const record: Record<string, unknown> = { cell: NAME, turns: TURNS, restart_at: [...RESTART_AT], steps: [] as unknown[] };
const steps = record.steps as unknown[];
let stack: HermeticHostStack | undefined;
let rpc: PiRpcClient | undefined;
const mock = new MockProvider();
const env = createPiIsolatedEnv();
try {
    stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
        ...(process.env.H406_SERVE_AT_CONFIRMATION ? { daemonEnv: { EIDNARA_H406_SERVE_AT_CONFIRMATION: process.env.H406_SERVE_AT_CONFIRMATION } } : {}),
    });
    await awaitStore(stack, env.workdir);
    const { baseURL } = await mock.start();
    mock.setDefault({ text: `Done. ${FILL}`, usage: { input_tokens: 60_200, output_tokens: 20 } });
    let toolsLeft = 0;
    let toolCalls = 0;
    mock.addMatcher((body) => {
        if (toolsLeft <= 0) return null;
        const name = publishedToolName(body, "bash");
        if (!name) return null;
        toolsLeft -= 1;
        toolCalls += 1;
        return {
            content: [{ type: "tool_use", id: `toolu_h406_${toolCalls}`, name, input: { command: `echo step ${toolCalls}` } }],
            stop_reason: "tool_use" as const,
            usage: { input_tokens: 60_200, output_tokens: 20 },
        };
    });
    if (USAGE_BY_SIZE)
        mock.addMatcher((body) => ({
            text: `Done. ${FILL}`,
            usage: { input_tokens: Math.ceil(JSON.stringify(body.messages ?? []).length / 3.5), output_tokens: 20 },
        }));
    const options = {
        env,
        mockProviderURL: baseURL,
        modelContextLimit: WINDOW,
        eidnaraConfig: {
            host: { connection_file: stack.connectionFile },
            history_summarizer: { model: "fixture/deterministic" },
            memory: { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
        },
    };
    rpc = new PiRpcClient(options);
    await rpc.start();
    const command = async (name: string, params: Record<string, unknown> = {}, timeoutMs = 120_000): Promise<unknown> => {
        if (!rpc) throw new Error("no Pi process");
        return requireSuccessfulResponse(await rpc.sendCommand(name, params, { timeoutMs, label: name }));
    };
    const prompt = async (text: string): Promise<void> => {
        const client = rpc;
        if (!client) throw new Error("no Pi process");
        let started = false;
        const off = client.onEvent((event: PiRpcEvent) => {
            if (event.type === "agent_start") started = true;
        });
        const ended = client.waitForEvent((event) => started && event.type === "agent_end", { timeoutMs: 120_000, label: "agent_end" });
        try {
            await command("prompt", { message: text });
            await ended;
        } finally {
            off();
        }
        steps.push({ typed: text.slice(0, 60), requests: mock.requests().length });
    };
    const state = (await command("get_state")) as { sessionId?: string; sessionFile?: string };
    record.session = state.sessionId;
    const sessionFile = String(state.sessionFile);

    await prompt("Always run the linter before a commit.");
    await prompt("Thanks. Go on with the build.");
    for (let k = 1; k <= TURNS; k += 1) {
        toolsLeft = TOOLS;
        await prompt(`Step ${k} of the build. ${FILL}`);
        if (RESTART_AT.has(k)) {
            await rpc.shutdown().catch(() => undefined);
            rpc = new PiRpcClient({ ...options, sessionFile });
            await rpc.start();
            const again = (await command("get_state")) as { sessionId?: string };
            steps.push({ restarted_behind: k, session_again: again.sessionId });
        }
    }

    // The summarizer's runs end in the daemon; wait until none is alive, then read the ledger.
    const identity = { project_root: env.workdir, harness: "pi", session: String(state.sessionId) };
    let status: Record<string, unknown> = {};
    for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(200)) {
        status = await stack.contextRequest(identity, { method: "session.status", session_id: identity.session, include_history_segments_after_seq: -1 });
        if ((status.history_summarizer as { run_alive?: boolean } | undefined)?.run_alive !== true) break;
    }
    record.segments = ((status.history_segments as { start_message_id: string; end_message_id: string }[] | undefined) ?? []).map(
        (segment) => `${segment.start_message_id}..${segment.end_message_id}`,
    );
    record.edit_confirmation = status.edit_confirmation ?? null;
    await Bun.sleep(1_500);
    const ledger = ledgerLines(stack.hostLog(), String(state.sessionId));
    const passes = passLines(readFileSync(join(env.baseDir, "eidnara.log"), "utf8"));
    record.ledger = ledger;
    record.passes = passes;
    record.summary = summarize(ledger, passes);
    record.provider_requests = mock.requests().length;
    record.tool_calls = toolCalls;
} catch (error) {
    record.failure = { message: (error as Error).message, stack: (error as Error).stack };
    console.error(`${NAME} failed: ${(error as Error).message}`);
} finally {
    writeFileSync(join(OUT, `${NAME}.json`), `${JSON.stringify(record, null, 1)}\n`);
    await rpc?.shutdown().catch(() => undefined);
    await mock.stop().catch(() => undefined);
    await stack?.stop().catch(() => undefined);
    rmSync(env.baseDir, { recursive: true, force: true });
    rmSync(hostRoot, { recursive: true, force: true });
}
console.log(`${NAME} done: ${JSON.stringify(record.summary ?? record.failure)}`);
process.exit(0);
