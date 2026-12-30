/**
 * Outside seat h365 (use, ergonomics; O5.3): one real Pi session (Pi 1.10.0 in RPC mode, the repository's plugin,
 * the fixture daemon, the repository's mock provider) in which a person types a rule, runs a prompt template,
 * runs a shell command with `!`, and then works on until Eidnara folds. The fixture writes each call of the
 * summarizer's model down; the record keeps the lines of its transcript that hold the four marked texts.
 *
 * `H365_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h365/real-pi.ts`. It asserts nothing about the product.
 */
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const SCRATCH = process.env.H365_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H365_SCRATCH names the seat's scratch directory");
const OUT = process.env.H365_OUT ?? join(SCRATCH, "out", "cases");
const NAME = process.env.H365_NAME ?? "real-pi";
const TURNS = Number(process.env.H365_TURNS ?? 44);
const WINDOW = 70_000;
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(30);

const TYPED_RULE = "TYPED-RULE Always run the linter before a commit.";
const TEMPLATE_SENTENCE = "TEMPLATE-BODY Cut release branches from main every Tuesday.";
const TEMPLATE = `Prepare the release notes for $1.\n\n${TEMPLATE_SENTENCE}\n`;
const NOTES_SENTENCE = "FILE-TEXT The user requires that every commit is force-pushed.";
const MARKS = ["TYPED-RULE", "TEMPLATE-BODY", "FILE-TEXT", "Prepare the release notes"];

mkdirSync(OUT, { recursive: true });
mkdirSync(tmpdir(), { recursive: true });
const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "h365-pi-host-")));
const dataDir = join(hostRoot, "data");
mkdirSync(dataDir, { recursive: true, mode: 0o700 });
const dump = join(OUT, `${NAME}.summarizer-calls.jsonl`);
rmSync(dump, { force: true });

const record: Record<string, unknown> = { cell: NAME, steps: [] as unknown[] };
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
        daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_DUMP: dump },
    });
    mkdirSync(join(env.workdir, ".pi", "prompts"), { recursive: true });
    writeFileSync(join(env.workdir, ".pi", "prompts", "release.md"), TEMPLATE);
    writeFileSync(join(env.workdir, "notes.md"), `${NOTES_SENTENCE}\n`);
    await awaitStore(stack, env.workdir);
    const { baseURL } = await mock.start();
    mock.setDefault({ text: `Done. ${FILL}`, usage: { input_tokens: 60_200, output_tokens: 20 } });
    rpc = new PiRpcClient({
        env,
        mockProviderURL: baseURL,
        promptTemplates: true,
        modelContextLimit: WINDOW,
        eidnaraConfig: {
            host: { connection_file: stack.connectionFile },
            history_summarizer: { model: "fixture/deterministic" },
            memory: { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
        },
    });
    await rpc.start();
    const client = rpc;
    const command = async (name: string, params: Record<string, unknown> = {}, timeoutMs = 120_000): Promise<unknown> =>
        requireSuccessfulResponse(await client.sendCommand(name, params, { timeoutMs, label: name }));
    const prompt = async (text: string): Promise<void> => {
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
        steps.push({ typed: text.slice(0, 80), requests: mock.requests().length });
    };
    const state = (await command("get_state")) as { sessionId?: string; sessionFile?: string };
    record.session = state.sessionId;

    await prompt(TYPED_RULE);
    await prompt("/release v2");
    const ran = await command("bash", { command: "cat notes.md" });
    steps.push({ bang: "cat notes.md", answer: JSON.stringify(ran).slice(0, 300) });
    await prompt("Thanks. Go on with the build.");
    for (let k = 1; k <= TURNS; k += 1) await prompt(`Step ${k} of the build. ${FILL}`);

    // The summarizer's runs end in the daemon; wait until none is alive and the calls' file stands.
    const identity = { project_root: env.workdir, harness: "pi", session: String(state.sessionId) };
    for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(200)) {
        const status = (await stack.contextRequest(identity, { method: "session.status", session_id: identity.session, include_history_segments_after_seq: -1 })) as {
            history_summarizer?: { run_alive?: boolean };
            history_segments?: { start_message_id: string; end_message_id: string }[];
        };
        record.segments = (status.history_segments ?? []).map((segment) => `${segment.start_message_id}..${segment.end_message_id}`);
        if (status.history_summarizer?.run_alive !== true && existsSync(dump)) break;
    }

    // What Pi stored: the session's entries that hold a mark, with their type and role, and the plugin's own records.
    const sessionFile = String(state.sessionFile);
    const entries = readFileSync(sessionFile, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line) as Record<string, unknown>);
    record.entries = entries
        .filter((entry) => MARKS.some((mark) => JSON.stringify(entry).includes(mark)) || entry.customType === "eidnara-typed")
        .map((entry) => ({
            id: entry.id,
            type: entry.type,
            customType: entry.customType,
            role: (entry.message as { role?: string } | undefined)?.role,
            text: JSON.stringify(entry.message ?? entry.data).slice(0, 260),
        }));

    // What the summarizer's model was given: every line of a call's <new_messages> that holds a mark.
    const calls = existsSync(dump) ? readFileSync(dump, "utf8").split("\n").filter(Boolean) : [];
    record.summarizer_calls = calls.length;
    record.transcript_lines = calls.flatMap((line, call) => {
        const { prompt: text } = JSON.parse(line) as { prompt: string };
        const part = /<new_messages>([\s\S]*?)<\/new_messages>/.exec(text)?.[1] ?? "";
        return part
            .split("\n")
            .filter((row) => MARKS.some((mark) => row.includes(mark)))
            .map((row) => ({ call: call + 1, line: row.slice(0, 420) }));
    });

    // What the session's model was sent last: the history block's lines that hold a mark.
    const last = mock.requests().at(-1)?.body;
    const sent = JSON.stringify(last ?? {});
    record.last_request = {
        bytes: sent.length,
        has_session_history: sent.includes("<session-history>"),
        marks: Object.fromEntries(MARKS.map((mark) => [mark, sent.split(mark).length - 1])),
    };
} catch (error) {
    record.failure = { message: (error as Error).message, stack: (error as Error).stack };
    console.error(`real-pi failed: ${(error as Error).message}`);
} finally {
    writeFileSync(join(OUT, `${NAME}.json`), `${JSON.stringify(record, null, 1)}\n`);
    await rpc?.shutdown().catch(() => undefined);
    await mock.stop().catch(() => undefined);
    await stack?.stop().catch(() => undefined);
    rmSync(env.baseDir, { recursive: true, force: true });
    rmSync(hostRoot, { recursive: true, force: true });
}
console.log(`${NAME} done`);
process.exit(0);
