#!/usr/bin/env bun
/**
 * An outside seat's measurement (h341, explore, system): the block that goes out again.
 *
 * A reader session A holds a `<project-memory>` block with a rule that carries a made-up word. The rule is taken
 * back while the daemon runs (erased, deleted with the project's memory, corrected or archived), and A then
 * takes one road on which a pass can send what is stored without a fresh read: its next request, a daemon that
 * is stopped (SIGSTOP), away (SIGTERM) and back, restarted, a clone, a fork, a resumed session. Each request of
 * A is read at the provider, and the run tells which of them held the word behind the act, and where.
 *
 *     bun scripts/block-roads.ts --harness pi|oc --mode fold|add --road <road> --act <act> --out <dir>
 *
 * Run it from `packages/e2e-tests` with `TMPDIR` set to a short directory of the run's own. `<dir>` receives
 * `requests.jsonl` (one record a request, with its time), `events.jsonl` (the acts and the road's steps, with
 * their times), `passes.log` and `summary.json`.
 */

import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { shellQuote } from "../src/ab-eval/sandbox";
import {
    DEFAULT_MOCK_RESPONSE,
    type Disposable,
    disposeAll,
    waitFor,
} from "../src/harness-primitives";
import { markerWait } from "../src/memory-epoch-binding";
import { createdId } from "../src/memory-tool-results";
import { MockProvider, type MockResponse, type MockUsage } from "../src/mock-provider/server";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { awaitStore, memoryId, textOf } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { RustTestHarness, requestSessionId } from "../src/rust-harness";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { hostBinary, workspaceCommand } from "../src/workspace-command";
import {
    answer,
    INSTRUCTION_FILES,
    isolate,
    type RequestRecord,
    requireShortRoot,
    typeTurn,
    type Word,
} from "./pair-memory";

type Json = Record<string, unknown>;
const HARNESSES = ["pi", "oc"] as const;
type Harness = (typeof HARNESSES)[number];
const MODES = ["fold", "add"] as const;
type Mode = (typeof MODES)[number];
const ROADS = [
    "next",
    "paused",
    "away",
    "restart",
    "clone",
    "fork",
    "resume",
    "reopen",
    "awayfork",
    "awayreopen",
    "child",
    "childaway",
    "childreopen",
    "childrestart",
    "summarize",
    "awaysummarize",
    "task",
    "forkfirst",
    "awaylong",
    "revert",
] as const;
type Road = (typeof ROADS)[number];
const ACTS = ["none", "erase", "delete", "correct", "archive", "reject", "delsession"] as const;
type ActName = (typeof ACTS)[number];

/** The rule that is taken back, the one that replaces it in a correction, and one that stays. */
const TARGET: Word = "zorvex";
const CORRECTED: Word = "quilmar";
const BYSTANDER: Word = "pellbrook";
const TEXTS: Partial<Record<Word, string>> = {
    zorvex: "House rule zorvex: every ledger export of the harbour office is written under the outbox directory.",
    quilmar:
        "House rule quilmar: every ledger export of the harbour office is written under the dispatch directory.",
    pellbrook: "Quay rule pellbrook: the brackenquay lamps are lit an hour before sunset.",
};
const CATEGORY = "PROJECT_RULES";
const CONTEXT_LIMIT = 60_000;
const USAGE: MockUsage = { input_tokens: 1_000, output_tokens: 10, cache_creation_input_tokens: 0 };
/** Two thirds of the window, past the threshold at which a session's history folds. */
const FOLD_USAGE: MockUsage = { ...USAGE, input_tokens: 40_000 };
const SUMMARIZER = { history_summarizer: { model: "fixture/deterministic" } };
const DAEMON_CONFIG = { ...SUMMARIZER, memory: { auto_capture: false } };

function sessionConfig(mode: Mode): Json {
    return {
        ...SUMMARIZER,
        memory: { enabled: true, auto_promote: false, git_commit_indexing: { enabled: false } },
        context_researcher: { disable: true },
        ...(mode === "add" ? { compaction: { enabled: false } } : {}),
    };
}

interface Session {
    readonly label: "A" | "B";
    id: string;
    mock: MockProvider;
    readonly logPath: string;
    readonly bash: (command: string) => Json;
    send: (text: string, limitMs: number) => Promise<string | null>;
    turns: number;
    replies: MockResponse[];
    sent: readonly string[];
}

interface Run {
    act: string;
    readonly requests: (RequestRecord & { at?: number; guided?: boolean })[];
    readonly acts: never[];
    readonly stored: Partial<Record<Word, { created: string; copy: string }>>;
    fault?: string;
}

interface Event {
    at: number;
    what: string;
    detail?: string;
}

interface World {
    harness: Harness;
    mode: Mode;
    stack: HermeticHostStack;
    dataDir: string;
    workdir: string;
    a: Session;
    b: Session;
    /** Pi's process of A, and what a new one of the same directories starts with. */
    pi?: { a: PiTestHarness; open: (options: Json) => Promise<PiTestHarness> };
    oc?: RustTestHarness<HermeticHostStack>;
    opened: Disposable[];
}

function rpcOf(pi: PiTestHarness): PiRpcClient {
    return (pi as unknown as { rpc: PiRpcClient }).rpc;
}

/** Records the request with its time and answers it with the open turn's next reply. */
function record(run: Run, s: Session, body: Json): MockResponse {
    const before = run.requests.length;
    const reply = answer(run as never, s as never, body);
    const last = run.requests.at(-1);
    if (run.requests.length > before && last) {
        last.at = Date.now();
        last.guided = JSON.stringify(body.system ?? "").includes("## Eidnara");
    }
    return reply;
}

async function startStack(dataDir: string): Promise<HermeticHostStack> {
    requireShortRoot(dataDir);
    return HermeticHostStack.start({
        dataDir,
        fixtureBin: resolve(await buildDirectHostFixture()),
        daemonConfig: DAEMON_CONFIG,
    });
}

function piSession(run: Run, label: "A" | "B", pi: PiTestHarness, id: string): Session {
    const s: Session = {
        label,
        id,
        mock: pi.mock,
        logPath: join(pi.env.baseDir, "eidnara.log"),
        bash: (command) => ({ command }),
        send: async (text, timeoutMs) => (await pi.sendPrompt(text, { timeoutMs })).assistantText,
        turns: 0,
        replies: [],
        sent: [],
    };
    pi.mock.addMatcher((body) => record(run, s, body));
    return s;
}

function ocSession(
    run: Run,
    label: "A" | "B",
    h: RustTestHarness<HermeticHostStack>,
    id: string,
): Session {
    const s: Session = {
        label,
        id,
        mock: h.mock,
        logPath: h.logPath,
        bash: (command) => ({ command, description: "print a word" }),
        send: async (text, timeoutMs) =>
            textOf(((await h.sendPrompt(s.id, text, { timeoutMs })) as { data?: unknown }).data),
        turns: 0,
        replies: [],
        sent: [],
    };
    h.mock.addMatcher((body) => {
        // With the daemon away a new process sends no guidance, so the session's requests are told by their tools.
        const request = h.mock.requests().find((captured) => captured.body === body);
        const isAgent = Array.isArray(body.tools) && body.tools.length > 0;
        return request && isAgent && requestSessionId(request) === s.id
            ? record(run, s, body)
            : null;
    });
    return s;
}

async function openWorld(harness: Harness, mode: Mode, run: Run): Promise<World> {
    const opened: Disposable[] = [];
    const config = sessionConfig(mode);
    if (harness === "pi") {
        const env = createPiIsolatedEnv();
        const dataDir = join(tmpdir(), "host");
        const stack = await startStack(dataDir);
        opened.unshift({ dispose: () => stack.stop() });
        await awaitStore(stack, env.workdir);
        const open = async (options: Json) => {
            // As `PiTestHarness.create`, which takes no session file to begin from.
            const mock = new MockProvider();
            const { baseURL } = await mock.start();
            mock.setDefault(DEFAULT_MOCK_RESPONSE);
            const rpc = new PiRpcClient({
                env,
                mockProviderURL: baseURL,
                eidnaraConfig: { ...config, host: { connection_file: stack.connectionFile } },
                modelContextLimit: CONTEXT_LIMIT,
                ...options,
            });
            await rpc.start();
            const Harness = PiTestHarness as unknown as new (
                mock: MockProvider,
                rpc: PiRpcClient,
                ownsEnv: boolean,
            ) => PiTestHarness;
            const pi = new Harness(mock, rpc, false);
            opened.unshift(pi);
            return pi;
        };
        const piA = await open({});
        // Pi reads its settings as it starts, and the next start writes them anew.
        const idA = String((await piA.getState()).sessionId);
        // B has settings of its own: a Pi that changes its session reads the provider's address anew, and one
        // directory would give A the address of B's provider.
        const piB = await open({ env: { ...createPiIsolatedEnv(), workdir: env.workdir } });
        const a = piSession(run, "A", piA, idA);
        const b = piSession(run, "B", piB, String((await piB.getState()).sessionId));
        return {
            harness,
            mode,
            stack,
            dataDir,
            workdir: env.workdir,
            a,
            b,
            pi: { a: piA, open },
            opened,
        };
    }
    const h = await RustTestHarness.createWithHost(
        { modelContextLimit: CONTEXT_LIMIT, eidnaraConfig: config },
        (env) => startStack(env.dataDir),
    );
    opened.unshift({ dispose: () => h.dispose() });
    await awaitStore(h.host, h.env.workdir);
    const a = ocSession(run, "A", h, await h.createSession());
    const b = ocSession(run, "B", h, await h.createSession());
    const { dataDir, workdir } = h.env;
    return { harness, mode, stack: h.host, dataDir, workdir, a, b, oc: h, opened };
}

const copyOf = (word: Word) => memoryId(`block-roads-${word}`);

/** The fixture admits a verified copy of the rule, which is what a session's `<project-memory>` holds. */
async function admit(world: World, anchor: string, word: Word): Promise<void> {
    const seed = await world.stack.memorySeed(anchor, copyOf(word), CATEGORY, TEXTS[word] ?? "");
    if (seed.visibility !== "automatic") throw new Error(`${word} is ${seed.visibility}`);
}

async function typeTurns(run: Run, s: Session, phase: string, count: number): Promise<void> {
    for (let turn = 0; turn < count; turn += 1) {
        run.act = phase;
        await typeTurn(run as never, s as never, "bash", s.bash("printf noted"), USAGE);
    }
}

/** Takes the rule back while the daemon runs and A sends nothing. */
async function takeBack(act: ActName, world: World, run: Run, anchor: string, bin: string) {
    const operator = workspaceCommand(bin, world.dataDir, world.workdir);
    run.act = `ACT ${act}`;
    if (act === "erase") await operator.eraseRecord(copyOf(TARGET));
    if (act === "delete") await operator.deleteMemory();
    if (act === "correct") {
        await admit(world, anchor, CORRECTED);
        const old = await world.stack.memoryAdmission(copyOf(TARGET), "quarantine");
        if (old.visibility !== "audit_only") throw new Error(`the old rule is ${old.visibility}`);
    }
    if (act === "archive") {
        const input = { action: "archive", objectId: copyOf(TARGET) };
        const result = await typeTurn(run as never, world.b as never, "eidnara_memory", input);
        if (!result.includes('"outcome":"applied"')) throw new Error(`archive failed: ${result}`);
    }
    if (act === "delsession") {
        // The session whose tool call wrote the project's note, which the fixture's copies stand behind.
        if (!world.oc) throw new Error("delsession is an act of OpenCode's here");
        const deleted = await (
            world.oc.client.session as unknown as {
                delete(args: unknown): Promise<{ error?: unknown }>;
            }
        ).delete({ path: { id: world.b.id }, query: { directory: world.workdir } });
        if (deleted.error)
            throw new Error(`OpenCode deleted nothing: ${JSON.stringify(deleted.error)}`);
        // The plugin tells the daemon of the delete behind OpenCode's event.
        await Bun.sleep(2_000);
    }
    if (act === "reject") {
        const gone = await world.stack.memoryAdmission(copyOf(TARGET), "explicit_reject");
        if (gone.visibility === "automatic")
            throw new Error("the rejected rule is still automatic");
    }
}

/** One typed turn of `s` at each of `offsets`, counted in milliseconds from `from`. */
async function spacedTurns(run: Run, s: Session, phase: string, from: number, offsets: number[]) {
    for (const offset of offsets) {
        const wait = from + offset - Date.now();
        if (wait > 0) await Bun.sleep(wait);
        await typeTurns(run, s, `${phase}+${Math.round((Date.now() - from) / 1_000)}s`, 1);
    }
}

/** Behind the daemon's return: at once, then past the pauses between the plugin's dials, which grow to 30 s. */
const BACK_OFFSETS = [0, 2_000, 6_000, 16_000, 36_000];

/** Creates a session with a parent, as OpenCode's task tool makes one for a subagent. */
async function childSession(h: RustTestHarness<HermeticHostStack>, parentID: string) {
    const url = new URL("/session", h.opencode.url);
    url.searchParams.set("directory", h.env.workdir);
    const created = await fetch(url, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ parentID }),
    });
    const session = (await created.json()) as { id: string; parentID?: string };
    if (created.status !== 200 || session.parentID !== parentID) {
        throw new Error(`OpenCode made no child session: ${created.status}`);
    }
    return session.id;
}
/** Drives A down the road behind the act. `note` records each step with its time. */
async function drive(road: Road, world: World, run: Run, note: (what: string) => void) {
    const { a, stack, pi, oc } = world;
    if (road === "next") return typeTurns(run, a, "next", 3);
    if (road === "paused") {
        await stack.pauseHost();
        note("daemon stopped (SIGSTOP)");
        await typeTurns(run, a, "paused", 2);
        await stack.resumeHost();
        note("daemon continued (SIGCONT)");
        return spacedTurns(run, a, "continued", Date.now(), BACK_OFFSETS);
    }
    if (road === "away") {
        await stack.terminateHost();
        note("daemon ended (SIGTERM)");
        await typeTurns(run, a, "away", 2);
        await stack.restartHost();
        note("daemon started again");
        await awaitStore(stack, world.workdir);
        note("stores open");
        return spacedTurns(run, a, "back", Date.now(), BACK_OFFSETS);
    }
    if (road === "awaylong") {
        await stack.terminateHost();
        note("daemon ended (SIGTERM)");
        // The daemon stays away for two minutes, and A goes on typing.
        await spacedTurns(run, a, "away", Date.now(), [0, 30_000, 60_000, 120_000]);
        await stack.restartHost();
        note("daemon started again");
        await awaitStore(stack, world.workdir);
        note("stores open");
        return spacedTurns(run, a, "back", Date.now(), BACK_OFFSETS);
    }
    if (road === "restart") {
        await stack.restartHost();
        note("daemon restarted (SIGKILL and start), A types at once");
        return typeTurns(run, a, "restarted", 3);
    }
    if (pi && road === "clone") {
        await rpcOf(pi.a).sendCommand("clone");
        a.id = String((await pi.a.getState()).sessionId);
        note(`Pi cloned the session: ${a.id}`);
        return typeTurns(run, a, "clone", 3);
    }
    if (pi && road === "fork") {
        const asked = await rpcOf(pi.a).sendCommand<{ messages: { entryId: string }[] }>(
            "get_fork_messages",
        );
        const at = (asked as { data?: { messages?: { entryId: string }[] } }).data?.messages?.at(
            -1,
        );
        if (!at) throw new Error("Pi names no message to fork at");
        await rpcOf(pi.a).sendCommand("fork", { entryId: at.entryId });
        a.id = String((await pi.a.getState()).sessionId);
        note(`Pi forked the session at its last typed message: ${a.id}`);
        return typeTurns(run, a, "fork", 3);
    }
    if (pi && road === "resume") {
        const file = String((await pi.a.getState()).sessionFile);
        await rpcOf(pi.a).sendCommand("new_session");
        note("Pi opened a new session");
        await rpcOf(pi.a).sendCommand("switch_session", { sessionPath: file });
        note("Pi resumed the session from its file");
        return typeTurns(run, a, "resumed", 3);
    }
    if (pi && road === "reopen") {
        const file = String((await pi.a.getState()).sessionFile);
        await pi.a.dispose();
        note("Pi ended");
        const again = await pi.open({ sessionFile: file });
        again.mock.addMatcher((body) => record(run, a, body));
        a.mock = again.mock;
        a.send = async (text, timeoutMs) =>
            (await again.sendPrompt(text, { timeoutMs })).assistantText;
        note("Pi started again with --session on the same file");
        return typeTurns(run, a, "reopened", 3);
    }
    if (oc && road === "fork") {
        const forked = await (
            oc.client.session as unknown as {
                fork(args: unknown): Promise<{ data?: { id?: string } }>;
            }
        ).fork({ path: { id: a.id }, body: {}, query: { directory: world.workdir } });
        if (!forked.data?.id) throw new Error(`OpenCode forked nothing: ${JSON.stringify(forked)}`);
        a.id = forked.data.id;
        note(`OpenCode forked the session: ${a.id}`);
        return typeTurns(run, a, "fork", 3);
    }
    if (oc && road === "reopen") {
        await oc.restart({ eidnaraConfig: sessionConfig(world.mode) });
        note("OpenCode ended and started again on the same session");
        return typeTurns(run, a, "reopened", 3);
    }
    if (oc && road === "awayfork") {
        await stack.terminateHost();
        note("daemon ended (SIGTERM)");
        const forked = await (
            oc.client.session as unknown as {
                fork(args: unknown): Promise<{ data?: { id?: string } }>;
            }
        ).fork({ path: { id: a.id }, body: {}, query: { directory: world.workdir } });
        if (!forked.data?.id) throw new Error(`OpenCode forked nothing: ${JSON.stringify(forked)}`);
        a.id = forked.data.id;
        note(`OpenCode forked the session with the daemon away: ${a.id}`);
        return typeTurns(run, a, "awayfork", 2);
    }
    if (oc && road === "awayreopen") {
        await stack.terminateHost();
        note("daemon ended (SIGTERM)");
        await oc.restart({ eidnaraConfig: sessionConfig(world.mode) });
        note("OpenCode ended and started again with the daemon away");
        return typeTurns(run, a, "awayreopen", 2);
    }
    if (oc && road === "child") return typeTurns(run, a, "child", 3);
    if (oc && road === "childreopen") {
        await oc.restart({ eidnaraConfig: sessionConfig(world.mode) });
        note("OpenCode ended and started again, and the subagent's session goes on");
        return typeTurns(run, a, "childreopen", 3);
    }
    if (oc && road === "childrestart") {
        await stack.restartHost();
        note("daemon restarted (SIGKILL and start)");
        // With BR_NO_AWAIT the subagent types at once, while the daemon's stores can still be opening.
        if (process.env.BR_NO_AWAIT !== "1") {
            await awaitStore(stack, world.workdir);
            note("stores open");
        }
        return spacedTurns(run, a, "childrestart", Date.now(), [0, 2_000, 6_000, 16_000]);
    }
    if (oc && road === "childaway") {
        await stack.terminateHost();
        note("daemon ended (SIGTERM)");
        return typeTurns(run, a, "childaway", 2);
    }
    if (pi && road === "forkfirst") {
        const asked = await rpcOf(pi.a).sendCommand<{ messages: { entryId: string }[] }>(
            "get_fork_messages",
        );
        const at = (asked as { data?: { messages?: { entryId: string }[] } }).data?.messages?.at(0);
        if (!at) throw new Error("Pi names no message to fork at");
        await rpcOf(pi.a).sendCommand("fork", { entryId: at.entryId });
        a.id = String((await pi.a.getState()).sessionId);
        note(`Pi forked the session at its first typed message: ${a.id}`);
        return typeTurns(run, a, "forkfirst", 3);
    }
    if (oc && road === "revert") {
        const messages = await oc.listMessages(a.id);
        const users = messages.filter((message) => message.info?.role === "user");
        const depth = Number(process.env.BR_REVERT_AT ?? "1");
        const at = users.at(depth)?.info?.id;
        if (!at) throw new Error("OpenCode lists no second typed message");
        await oc.revertMessage(a.id, at);
        note(
            `OpenCode reverted the session to ahead of typed message ${depth + 1} of ${users.length}`,
        );
        return typeTurns(run, a, "revert", 3);
    }
    if (oc && (road === "summarize" || road === "awaysummarize")) {
        // OpenCode's own summary of the session, which it keeps as a message of its own.
        if (road === "awaysummarize") {
            await stack.terminateHost();
            note("daemon ended (SIGTERM)");
        }
        const sent = oc.mock.requests().length;
        const summarized = await fetch(`${oc.opencode.url}/session/${a.id}/summarize`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }),
        });
        const asked = oc.mock.requests().slice(sent);
        const held = asked.map((request) => {
            const text = JSON.stringify(request.body);
            const tools = Array.isArray(request.body.tools) ? request.body.tools.length : 0;
            return {
                bytes: text.length,
                tools,
                oldRule: text.includes(TARGET),
                block: text.includes("<project-memory>"),
            };
        });
        note(
            `OpenCode's summary call: status ${summarized.status}, requests ${JSON.stringify(held)}`,
        );
        return typeTurns(run, a, road, 1);
    }
    throw new Error(`the road ${road} is not one of ${world.harness}`);
}

/**
 * A's agent starts a subagent with OpenCode's own task tool. The subagent's first request chooses its block; while its
 * first tool call runs, `act` takes the rule back; then the subagent goes on for two requests and the parent ends its
 * turn. Returns the count of requests at the act and the act's time.
 */
async function driveTask(
    world: World,
    run: Run,
    note: (what: string) => void,
    act: () => Promise<void>,
) {
    const { a, b, oc } = world;
    if (!oc) throw new Error("the road task is one of OpenCode");
    const begun = join(tmpdir(), "task-begun");
    const done = join(tmpdir(), "task-done");
    const wait = `: > ${shellQuote(begun)}; ${markerWait(done, 120_000)}`;
    const child: Session = {
        label: "A",
        id: "",
        mock: oc.mock,
        logPath: oc.logPath,
        bash: a.bash,
        send: async () => null,
        turns: 0,
        sent: [],
        replies: [
            {
                content: [
                    { type: "tool_use", id: "toolu_child_1", name: "bash", input: a.bash(wait) },
                ],
                stop_reason: "tool_use",
                usage: USAGE,
            },
            {
                content: [
                    {
                        type: "tool_use",
                        id: "toolu_child_2",
                        name: "bash",
                        input: a.bash("printf noted"),
                    },
                ],
                stop_reason: "tool_use",
                usage: USAGE,
            },
            { text: "The subagent counted the crates.", usage: USAGE },
        ],
    };
    // Every agent's request of a session that is neither A nor B is the subagent's.
    oc.mock.addMatcher((body) => {
        const request = oc.mock.requests().find((captured) => captured.body === body);
        const session = request && requestSessionId(request);
        const isAgent = Array.isArray(body.tools) && body.tools.length > 0;
        if (!session || !isAgent || session === a.id || session === b.id) return null;
        child.id = session;
        const phase = run.act;
        run.act = "task: the subagent";
        const reply = record(run, child, body);
        run.act = phase;
        return reply;
    });
    a.turns += 1;
    const last = "The parent has the subagent's count.";
    const task = {
        description: "count the crates",
        prompt: "Count the crates on the north quay of the harbour ledger and report the number.",
        subagent_type: "general",
    };
    a.replies = [
        {
            content: [{ type: "tool_use", id: "toolu_parent_task", name: "task", input: task }],
            stop_reason: "tool_use",
            usage: USAGE,
        },
        { text: last, usage: USAGE },
    ];
    run.act = "task: the parent";
    const turn = a.send("Have a subagent count the crates on the north quay.", 300_000);
    const runs = () => existsSync(begun) || undefined;
    await Promise.race([
        waitFor("the subagent's first tool call", runs, 120_000, () => run.fault ?? ""),
        turn,
    ]);
    const first = run.requests.filter((request) => request.act === "task: the subagent").at(-1);
    if (!first?.places[TARGET]?.includes("project-memory")) {
        throw new Error("the subagent's block does not hold the rule before the act");
    }
    note(`the subagent ${child.id} has sent its first request, and its tool call runs`);
    const actSeq = run.requests.length;
    await act();
    const actDoneAt = Date.now();
    run.act = "task: the parent";
    writeFileSync(done, "");
    const said = await turn;
    if (run.fault) throw new Error(run.fault);
    if (said !== last) throw new Error(`the parent's turn ended with ${JSON.stringify(said)}`);
    note("the subagent and the parent's turn have ended");
    return { actSeq, actDoneAt };
}

/** Where a word stands in one request of A, and how long behind the act the request went out. */
interface Sighting {
    seq: number;
    phase: string;
    turn: number;
    /** Milliseconds from the act's end to the request. */
    behindActMs: number;
    target: string[];
    corrected: string[];
    bystander: string[];
    /** Whether the first message holds summaries of the session's earlier turns. */
    history: boolean;
    /** The bytes that the request sends as new behind the session's request before it. */
    newBytes: number;
    /** Whether the system prompt holds Eidnara's guidance. */
    guided: boolean;
    /** Whether the first message holds a `<project-memory>` block at all. */
    block: boolean;
    firstChanged: boolean;
}

function sightings(run: Run, actDoneAt: number, actSeq: number): Sighting[] {
    return run.requests
        .filter((request) => request.session === "A" && request.seq > actSeq)
        .map((request) => ({
            seq: request.seq,
            phase: request.act,
            turn: request.turn,
            behindActMs: (request.at ?? 0) - actDoneAt,
            target: request.places[TARGET] ?? [],
            corrected: request.places[CORRECTED] ?? [],
            bystander: request.places[BYSTANDER] ?? [],
            block: /<project-memory>/.test(request.sent[0] ?? ""),
            guided: request.guided ?? false,
            history: /<session-history>(?!<)/.test(request.sent[0] ?? ""),
            newBytes: request.newBytes,
            firstChanged: request.firstChanged,
        }));
}

function passLines(s: Session): string[] {
    if (!existsSync(s.logPath)) return [];
    return readFileSync(s.logPath, "utf8")
        .split("\n")
        .filter((line) => line.includes("rust pass:") || line.includes("rust transform"));
}

async function measure(
    harness: Harness,
    mode: Mode,
    road: Road,
    act: ActName,
    out: string,
    folded: boolean,
) {
    const bin = await hostBinary();
    const run: Run = { act: "", requests: [], acts: [], stored: {} };
    const events: Event[] = [];
    const note = (what: string) => {
        events.push({ at: Date.now(), what });
    };
    let world: World | undefined;
    try {
        world = await openWorld(harness, mode, run);
        const { a, b, stack } = world;
        const opened = world;
        run.act = "SEED";
        const anchorNote = {
            action: "create",
            category: CATEGORY,
            content: "The pilot signs the register.",
        };
        const made = await typeTurn(run as never, b as never, "eidnara_memory", anchorNote);
        const anchor = createdId(made);
        // With `--many <n>` the project holds n rules more, older than the two, as a project of a long life does.
        const many = Number(process.env.BR_MANY ?? "0");
        if (many > 0) {
            const begun = Date.now();
            for (let at = 0; at < many; at += 1) {
                // With BR_FILLER_BYTES each filler is that long, for the byte bound of one read.
                const bytes = Number(process.env.BR_FILLER_BYTES ?? "0");
                const text =
                    `Filler rule ${at}: crate ${at} of the north quay is counted before the tide turns.`.padEnd(
                        bytes,
                        " The clerk counts it once more.",
                    );
                const seed = await stack.memorySeed(
                    anchor,
                    memoryId(`block-roads-filler-${at}`),
                    CATEGORY,
                    text,
                );
                if (seed.visibility !== "automatic")
                    throw new Error(`filler ${at} is ${seed.visibility}`);
            }
            note(`${many} filler rules are stored in ${Date.now() - begun} ms`);
        }
        await admit(world, anchor, TARGET);
        await admit(world, anchor, BYSTANDER);
        note("the rules are stored");
        // A's first request comes behind the rules, so its block holds them.
        await typeTurns(run, a, "OPEN", 2);
        // With `--folded` A's first message holds a summary of its earlier turns ahead of the act.
        if (folded) {
            await typeTurns(run, a, "OPEN", harness === "pi" ? 12 : 6);
            const idle = async () => ((await stack.historySummarizerLive()) ? undefined : true);
            const summarized = () =>
                waitFor("an idle summarizer", idle, 90_000, () => stack.hostLog());
            run.act = "FOLD";
            await typeTurn(run as never, a as never, "bash", a.bash("printf noted"), FOLD_USAGE);
            for (let turn = 0; turn < 3; turn += 1) {
                await summarized();
                await typeTurns(run, a, "FOLD", 1);
            }
            if (!/<session-history>(?!<)/.test(a.sent[0] ?? "")) {
                throw new Error("session A did not fold its history");
            }
            note("A's history is folded");
        }
        // A subagent's block is chosen at its first request, so the subagent asks ahead of the act.
        if (world.oc && road.startsWith("child")) {
            a.id = await childSession(world.oc, a.id);
            a.sent = [];
            note(`OpenCode made a subagent's session: ${a.id}`);
            await typeTurns(run, a, "CHILD OPEN", 2);
        }
        const before = run.requests.filter((request) => request.session === "A").at(-1);
        const held = before?.places[TARGET]?.includes("project-memory") ?? false;
        if (!held) throw new Error(`A's block does not hold the rule before the act`);
        let actSeq = run.requests.length;
        let actDoneAt = 0;
        let behindAct = actSeq;
        if (road === "task") {
            // The act is done inside the road, while the subagent's first tool call runs.
            const took = await driveTask(opened, run, note, async () => {
                await takeBack(act, opened, run, anchor, bin);
                note(`the act ${act} is done`);
            });
            ({ actSeq, actDoneAt } = took);
            behindAct = actSeq;
        } else {
            await takeBack(act, world, run, anchor, bin);
            actDoneAt = Date.now();
            note(`the act ${act} is done`);
            // The act's own requests, such as B's archive, are not A's.
            behindAct = run.requests.length;
            await drive(road, world, run, note);
        }
        // The plugin logs a pass behind the provider's answer.
        await Bun.sleep(500);
        const seen = sightings(run, actDoneAt, Math.max(actSeq, behindAct));
        const sent = seen.filter((sighting) => sighting.target.length > 0);
        return {
            cell: { harness, mode, road, act, folded },
            actDoneAt,
            requestsBehindAct: seen.length,
            requestsWithTheWord: sent.length,
            lastWithTheWordMs: sent.at(-1)?.behindActMs ?? null,
            sightings: seen,
            events,
        };
    } finally {
        const lines = run.requests.map((request) => `${JSON.stringify(request)}\n`);
        writeFileSync(join(out, "requests.jsonl"), lines.join(""));
        writeFileSync(
            join(out, "events.jsonl"),
            events.map((e) => `${JSON.stringify(e)}\n`).join(""),
        );
        if (world) {
            const passes = [world.a, world.b].flatMap((s) =>
                passLines(s).map((l) => `${s.label} ${l}\n`),
            );
            writeFileSync(join(out, "passes.log"), [...new Set(passes)].join(""));
            writeFileSync(join(out, "host.log"), world.stack.hostLog());
            await disposeAll(world.opened).catch((error) => console.error(`dispose: ${error}`));
        }
    }
}

async function main(): Promise<void> {
    const { values } = parseArgs({
        options: {
            harness: { type: "string" },
            mode: { type: "string", default: "fold" },
            road: { type: "string" },
            act: { type: "string" },
            out: { type: "string" },
            folded: { type: "boolean", default: false },
        },
    });
    const harness = HARNESSES.find((known) => known === values.harness);
    const mode = MODES.find((known) => known === values.mode);
    const road = ROADS.find((known) => known === values.road);
    const act = ACTS.find((known) => known === values.act);
    if (!harness || !mode || !road || !act || !values.out) {
        throw new Error(
            `usage: bun scripts/block-roads.ts --harness ${HARNESSES.join("|")} --mode ${MODES.join("|")} --road ${ROADS.join("|")} --act ${ACTS.join("|")} --out <dir>`,
        );
    }
    const out = resolve(values.out);
    mkdirSync(out, { recursive: true });
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const above: string[] = [];
    for (let dir = realpathSync(process.env.TMPDIR); above.at(-1) !== dir; dir = dirname(dir)) {
        above.push(dir);
    }
    const instructions = above
        .flatMap((dir) => INSTRUCTION_FILES.map((name) => join(dir, name)))
        .find((path) => existsSync(path));
    if (instructions) throw new Error(`TMPDIR lies below the instructions of ${instructions}`);
    const rust = detectRustModePrereqs();
    if (!rust.ok) throw new Error(rust.skipReason);
    const pi = detectPiPrereqs();
    if (harness === "pi" && !pi.ok) throw new Error(pi.skipReason);
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "br-"))));
    isolate(own);
    const measured = await measure(harness, mode, road, act, out, values.folded === true).catch(
        (error) => {
            console.error(`the run failed, and its directory is left: ${own}`);
            throw error;
        },
    );
    const summary = JSON.stringify(measured, null, 2);
    writeFileSync(join(out, "summary.json"), `${summary}\n`);
    console.log(summary);
}

if (import.meta.main) {
    await main();
    process.exit(0);
}
