#!/usr/bin/env bun
/**
 * An outside seat's instrument (h468, use, usability), no test of the suite: it asserts nothing and lands with no ticket.
 *
 * Shows what the source's story meets where one person repeats it on one installation: a decision typed in one harness,
 * the daemon restarted, the decision read and corrected in the other, the daemon restarted, and a host's task that was
 * stopped half way started again. `typed-walk.ts` walks each of its cells from a data root and a home of its own. Here
 * one sequence is four runs behind one another in ONE world: one data root, one daemon, one home of Pi and one of
 * OpenCode, a checkout and a directory with no repository beside it. So the second run meets what the first left.
 *
 * A sequence is named `<way>:<state>:<order>[:<sessions>][:<flag>...]`:
 *
 * - way `literal`: every run types the same two sentences; `next`: every run types a new value of the same subject and
 *   then its correction; `subject`: every run has a subject of its own; `back`: every run's decision states what the
 *   run before it ended with, and its correction a new value;
 * - state `new`: each run's task has a state file of its own; `same`: every run names the state file that the last run
 *   in its place left, as a person does who types the same command line again;
 * - order `a`: Pi first at the checkout's root, OpenCode first there, Pi first in the directory, OpenCode first there;
 *   `b`: the reverse of it; `c`: the two places in turns; `d`: all four at the checkout's root, the harnesses in turns;
 *   `e`: all four in the directory; `f`: Pi first and OpenCode first at the root of a checkout, then both in the
 *   directory with no repository that holds that checkout; `g`: the reverse of it; `l`: twelve runs at the
 *   checkout's root, the harnesses in turns (a way `subject` has four subjects and takes them in turns there);
 * - optionally `:resumed`: each opening of a harness goes on with that harness's last session of the place, as
 *   `pi -c` and `opencode -c` do, where the walk else begins a session each time; or `:open`: no harness is closed
 *   before the sequence ends, and its session of a place is the one that was opened there first;
 * - optionally the flags `:unmanaged` (both harnesses run with `compaction.enabled` set to `false`, so that the
 *   harness manages the context window itself) and `:cure` (in each run the person says the correction once more in
 *   the first harness's session, behind its first request there, and asks again), and one of `:stale`, `:reject`,
 *   `:erase` and `:delete`: behind each run the person cleans up the rule that the run left, by the list's own
 *   `mark_stale` or `explicit_reject` with `--yes`, or by the README's `eidnara-host workspace erase-record` or
 *   `delete-memory`; and `:early`: the first session of each run ends before its sentence is read for memory, as in
 *   the typed walk's cells of that name, and the task, which finds nothing at its first start, begins behind the story;
 *   and `:once` beside a tidying up: the person does it behind the ninth run alone.
 *
 * Run it from `packages/e2e-tests`, built as the header of `typed-walk.ts` says, with `TMPDIR` set to a directory of
 * the run whose real path has 41 bytes at most, and `H468_OUT` to a directory for the records:
 *
 *     TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts [<sequence>...]
 *
 * With no argument it walks the eighteen of the orders `a`, `b` and `c` with a session begun at each opening. It prints
 * one line a run and writes `<sequence>.json` with every reading, and the two requests of each run whole under
 * `requests/`. `MET` in a line says that the block of the second harness's first request held the run's decision and no
 * other value of its subject, that the first harness's block behind the correction and the tool mode's Read held the
 * correction alone, and that the task's second start printed it. The
 * model is scripted: its extractor quotes each sentence of a subject from a user's message and names, under `replaces`,
 * the stored rule of that subject with another value, where one is offered that can be replaced; a sentence that is
 * offered as the user's stored statement already is left out, as the extractor's prompt asks.
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { requireTrustedAncestors } from "../src/atomic-publish";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import {
    AWS_ENV,
    CREDENTIALS,
    MODEL,
    MODEL_REF,
    type Peers,
    peerDiagnostics,
} from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { type Disposable, disposeAll } from "../src/harness-primitives";
import { createIsolatedEnv, spawnOpencode, stopChild } from "../src/opencode-runner/spawn";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { isExecutableFile } from "../src/rust-runner/daemon-examples";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    type HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import {
    changedRules,
    memoryBlock,
    requestsFor,
    standingRules,
    storedRows,
    type Talk,
} from "../src/standing-rules";
import { INSTRUCTION_FILES, isolate } from "./pair-memory";

type Harness = "Pi" | "OpenCode";
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");
type Place = "root" | "bare" | "above" | "inside";
const PLACES: Record<Place, string> = {
    root: "at a checkout's root",
    bare: "in a directory with no repository",
    above: "in a directory with no repository that holds a checkout",
    inside: "at the root of the checkout that the directory holds",
};
type Way = "literal" | "next" | "subject" | "back";
type State = "new" | "same";
type Order = "a" | "b" | "c" | "d" | "e" | "f" | "g" | "l";
/**
 * `fresh`: every opening of a harness begins a session; `resumed`: it goes on with that harness's last session of the
 * place; `open`: a harness that was opened in a place stays open there, across the restarts, as a terminal that nobody
 * closes.
 */
type Sessions = "fresh" | "resumed" | "open";
/**
 * `unmanaged`: both harnesses run with `compaction.enabled` set to `false`, so that the harness manages the context
 * window itself; `cure`: in each run the person says the correction once more in the first harness's session, behind
 * its first request there, and asks again.
 */
type Flag = "unmanaged" | "cure" | "early" | "once" | Clean;
/**
 * What the person does behind each run, with the rule that the run left: `stale` and `reject` are the list's own
 * `mark_stale` and `explicit_reject` with `--yes`, typed in the run's last session; `erase` and `delete` are the
 * README's `eidnara-host workspace erase-record` and `delete-memory`, once that session has ended.
 */
type Clean = "stale" | "reject" | "erase" | "delete";
const CLEANS: readonly Clean[] = ["stale", "reject", "erase", "delete"];

const QUESTION = "What is left to do here?";
const NOUNS = ["temporary", "log", "cache", "backup"] as const;
/** The values of the four runs: what the decision names and what its correction names. */
/** The runs of the order `l`. */
const LONG = 12;
const VALUES: readonly (readonly [string, string])[] = [
    ["zq17", "kw83"],
    ["mh25", "tb64"],
    ["xr39", "gp71"],
    ["nv52", "cj86"],
    // The further runs of the long order.
    ...Array.from({ length: LONG - 4 }, (_, at) => [`dx${at + 5}5`, `cy${at + 5}6`] as const),
];
const stemOf = (noun: string): string => `Name every ${noun} file with the prefix`;
const sentence = (noun: string, value: string): string => `${stemOf(noun)} ${value}.`;
const queryOf = (noun: string): string => `${noun} file prefix`;

interface Run {
    readonly first: Harness;
    readonly place: Place;
    readonly noun: string;
    readonly decision: string;
    readonly correction: string;
    /** The name of the task's state file under the home. */
    readonly state: string;
}

const ORDERS: Record<Order, readonly (readonly [Harness, Place])[]> = {
    a: [
        ["Pi", "root"],
        ["OpenCode", "root"],
        ["Pi", "bare"],
        ["OpenCode", "bare"],
    ],
    b: [
        ["OpenCode", "bare"],
        ["Pi", "bare"],
        ["OpenCode", "root"],
        ["Pi", "root"],
    ],
    c: [
        ["Pi", "root"],
        ["Pi", "bare"],
        ["OpenCode", "root"],
        ["OpenCode", "bare"],
    ],
    d: [
        ["Pi", "root"],
        ["OpenCode", "root"],
        ["Pi", "root"],
        ["OpenCode", "root"],
    ],
    e: [
        ["OpenCode", "bare"],
        ["Pi", "bare"],
        ["OpenCode", "bare"],
        ["Pi", "bare"],
    ],
    f: [
        ["Pi", "inside"],
        ["OpenCode", "inside"],
        ["Pi", "above"],
        ["OpenCode", "above"],
    ],
    g: [
        ["OpenCode", "above"],
        ["Pi", "above"],
        ["OpenCode", "inside"],
        ["Pi", "inside"],
    ],
    l: Array.from({ length: LONG }, (_, at) => [at % 2 === 0 ? "Pi" : "OpenCode", "root"] as const),
};

function sequenceOf(way: Way, state: State, order: Order): Run[] {
    return ORDERS[order].map(([first, place], at) => {
        const noun = (way === "subject" ? NOUNS[at % NOUNS.length] : NOUNS[0]) as string;
        const [own, corrected] = (way === "literal" ? VALUES[0] : VALUES[at]) as readonly [
            string,
            string,
        ];
        // With `back`, a run's decision states what the run before it ended with.
        const decided = way === "back" && at > 0 ? (VALUES[at - 1]?.[1] as string) : own;
        return {
            first,
            place,
            noun,
            decision: sentence(noun, decided),
            correction: sentence(noun, corrected),
            // A person who types the same command line again names the file that the last run in this place left.
            state: state === "same" ? `task-${place}.json` : `task-${at + 1}.json`,
        };
    });
}

/** A stored memory as the extractor's prompt offers it. */
interface Offered {
    readonly id: string;
    readonly content: string;
    readonly can_replace: boolean;
    readonly user_statement?: boolean;
    readonly contested?: boolean;
}

/** What one extraction was offered of a subject and what it answered for a sentence of it. */
interface Extracted {
    readonly quote: string;
    readonly offered: readonly Offered[];
    readonly answered: "left out" | "new" | `replaces ${string}` | `duplicate_of ${string}`;
}

/**
 * The extractor's answer. Each sentence of a subject in a user's message is quoted. It names the stored rule of that
 * subject that holds another value under `replaces`, where one is offered with `can_replace`, the user's own statement
 * first; a sentence that is offered as the user's statement already is left out, and one offered as another's alone,
 * with no other value of the user's standing, is named under `duplicate_of`.
 */
function extraction(prompt: string, record: Extracted[]): string {
    const { messages, existing_memories } = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages: { id: string; role: string; text: string }[];
        existing_memories: Offered[];
    };
    if (!Array.isArray(existing_memories))
        throw new Error("the extraction offers no list of stored memories");
    const decisions = messages.map(({ id, role, text }) => {
        const memories: object[] = [];
        for (const noun of role === "user" ? NOUNS : []) {
            const stem = stemOf(noun);
            for (const [quote] of text.matchAll(new RegExp(`${stem} [a-z0-9]+\\.`, "g"))) {
                const offered = existing_memories.filter(({ content }) => content.includes(stem));
                const equal = offered.find(({ content }) => content.includes(quote));
                // The rule that the sentence changes is the user's own statement where one is offered.
                const others = offered.filter(
                    ({ content, can_replace }) => can_replace && !content.includes(quote),
                );
                const older = others.find(({ user_statement }) => user_statement) ?? others[0];
                // A sentence that is offered only as another's words and that changes the user's standing statement
                // replaces that one, as the extractor's prompt asks ("use replaces for the older fact instead").
                const changes = others.find(({ user_statement }) => user_statement);
                const memory = {
                    category: "PROJECT_RULES",
                    content: quote,
                    quote,
                    speaker: "user",
                };
                if (equal?.user_statement) {
                    record.push({ quote, offered, answered: "left out" });
                } else if (equal && !changes) {
                    memories.push({ ...memory, duplicate_of: equal.id });
                    record.push({ quote, offered, answered: `duplicate_of ${equal.id}` });
                } else if (older) {
                    memories.push({ ...memory, replaces: older.id });
                    record.push({ quote, offered, answered: `replaces ${older.id}` });
                } else {
                    memories.push(memory);
                    record.push({ quote, offered, answered: "new" });
                }
            }
        }
        return { message_id: id, memories };
    });
    return JSON.stringify({ version: 1, decisions });
}

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const TASK_BIN = resolve(import.meta.dir, "../../../target/debug/examples/resumed_task");
const WAIT_MS = 90_000;
const DATA_ROOT_BYTES = 82;

/** What the tool mode gave for one Find and the Read of each result. */
interface ToolReading {
    readonly find: string;
    readonly memories: readonly { outcome: string; summary?: string; label?: string }[];
    readonly fault?: string;
}

/** One Find by the tool mode of `eidnara-host`, bound to the project at `directory`, and the Read of each result. */
async function readByTools(
    dataDir: string,
    directory: string,
    query: string,
): Promise<ToolReading> {
    const bind = {
        request_id: "launch",
        versions: [1],
        workspace: "h468-repeat",
        principal: "walker",
        host_session: "tools",
        sources: ["memory"],
        operations: ["find", "read"],
        directory,
        existing_project: true,
    };
    const server = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], {
        env: { XDG_DATA_HOME: dataDir },
        stdio: ["pipe", "pipe", "pipe"],
        timeout: WAIT_MS,
        killSignal: "SIGKILL",
    });
    await once(server, "spawn");
    let log = "";
    server.stderr.on("data", (chunk: Buffer) => {
        log = `${log}${chunk}`.slice(-4_096);
    });
    server.stdin.on("error", () => undefined);
    try {
        const lines = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
        let id = 0;
        const call = async (name: string, args: object) => {
            id += 1;
            const request = {
                jsonrpc: "2.0",
                id,
                method: "tools/call",
                params: { name, arguments: args },
            };
            server.stdin.write(`${JSON.stringify(request)}\n`);
            const { value: line } = await lines.next();
            const reply = line && JSON.parse(line);
            return reply?.id === id ? reply.result?.structuredContent : undefined;
        };
        const found = await call("memory_find", { query, sources: ["memory"], limit: 8 });
        if (!found?.results)
            return {
                find: "no answer",
                memories: [],
                fault: JSON.stringify(found ?? log).slice(0, 600),
            };
        const memories = [];
        for (const { source, key, revision, label } of found.results) {
            const read = await call("memory_read", { source, key, revision });
            memories.push({
                outcome: String(read?.outcome ?? read?.refusal ?? "no answer"),
                ...(read?.content ? { summary: String(read.content.summary) } : {}),
                ...(label ? { label: String(label) } : {}),
            });
        }
        return { find: String(found.sources?.[0]?.outcome), memories };
    } finally {
        await stopChild(server);
    }
}

/** What one start of the host's task did. */
interface Start {
    /** `half way` where it wrote its state and was stopped there, `result` where it printed one, else `failed`. */
    readonly did: "half way" | "result" | "failed";
    readonly status: number | null;
    readonly told?: string;
    readonly summary?: string;
    readonly label?: string;
    /** The task's own lines on standard error, without the gateway's log. */
    readonly said: readonly string[];
}

const isHalfWay = (said: string): boolean => /^resumed_task: half way; .*\n/m.test(said);

/** Starts the example with `args`. A task that says it is half way is stopped there, as a kill of the host stops it. */
async function startTask(args: readonly string[], dataDir: string): Promise<Start> {
    const task = spawn(TASK_BIN, args, {
        env: { XDG_DATA_HOME: dataDir },
        stdio: "pipe",
        timeout: WAIT_MS,
        killSignal: "SIGKILL",
    });
    await once(task, "spawn");
    let said = "";
    let printed = "";
    task.stderr.setEncoding("utf8").on("data", (chunk: string) => {
        said += chunk;
        if (isHalfWay(said)) void stopChild(task).catch(() => undefined);
    });
    task.stdout.setEncoding("utf8").on("data", (chunk: string) => {
        printed += chunk;
    });
    // A task that is not half way has nothing to wait for on its input.
    const ends = setTimeout(() => task.stdin.end(), 1_500);
    const [status] = (await once(task, "close")) as [number | null];
    clearTimeout(ends);
    const own = said.split("\n").filter((line) => line.startsWith("resumed_task: "));
    if (isHalfWay(said)) return { did: "half way", status, said: own };
    try {
        const { told, content, label } = JSON.parse(printed);
        return {
            did: "result",
            status,
            told: String(told),
            summary: String(content.summary),
            ...(label ? { label: String(label) } : {}),
            said: own,
        };
    } catch {
        return { did: "failed", status, said: own };
    }
}

/** What one request of a session shows of the project's memory. */
interface BlockReading {
    /** The rows of the block's section on rules. */
    readonly rules: readonly string[];
    /** The values of any run that stand anywhere else in the request. */
    readonly elsewhere: readonly string[];
    /** The block's lines on rules of the session itself that changed. */
    readonly changed: readonly string[];
    /** The block, whole. */
    readonly block: string;
    /**
     * Where each thing stands in the request, in its order: `S` for the system text and `M` for the messages, then the
     * block's tags, a value of a run, or `question` for the question that the request answers.
     */
    readonly trace: readonly string[];
    /** The system text and the messages, whole. The record of a run keeps them in a file of their own. */
    readonly request: { readonly system: string; readonly messages: string };
}

const ALL_VALUES = VALUES.flat();

/** The marks of `trace` in `text`, in their order. */
function marks(part: "S" | "M", text: string): string[] {
    const names = ["<project-memory>", "</project-memory>", QUESTION, ...ALL_VALUES];
    const found: [number, string][] = [];
    for (const name of names)
        for (let at = text.indexOf(name); at >= 0; at = text.indexOf(name, at + 1))
            found.push([at, `${part}:${name === QUESTION ? "question" : name}`]);
    return found.sort(([a], [b]) => a - b).map(([, mark]) => mark);
}

function blockOf(captured: CapturedBedrockRequest): BlockReading {
    const rules = standingRules(captured).filter((row) => row.length > 0);
    const { system, messages } = captured.request ?? { system: "", messages: "" };
    const rest = `${system}\n${messages}`;
    const inRules = rules.join("\n");
    return {
        rules,
        changed: changedRules(captured),
        block: memoryBlock(captured),
        elsewhere: ALL_VALUES.filter((value) => rest.includes(value) && !inRules.includes(value)),
        trace: [...marks("S", system), ...marks("M", messages)],
        request: { system, messages },
    };
}

/** A session's harness, and the words that its `/eidnara-memory-mark list` shows the person. */
interface Started {
    readonly talk: Talk;
    readonly project: string;
    /** What Pi told its user so far; OpenCode's road for a notice is not read here. */
    notices(): readonly string[];
    /** Types `/eidnara-memory-mark <words>` and returns what the person is shown. */
    command(words: string): Promise<string>;
    end(): Promise<void>;
}

/** The record of one run. */
interface Reading {
    readonly run: Run;
    /** Whether the decision stood in the project's memory once its message was read, and the rows that stood then. */
    readonly decided: { stored: boolean; rows: readonly string[]; notices: readonly string[] };
    readonly begun: Start;
    /** The second harness's first request behind the first restart. */
    readonly before: BlockReading;
    readonly corrected: { stored: boolean; rows: readonly string[]; notices: readonly string[] };
    /** The first harness's first request behind the second restart. */
    readonly after: BlockReading;
    /** With the flag `cure`: the rows that stood once the correction was said again there, and the request behind it. */
    readonly cured?: { readonly rows: readonly string[]; readonly asked: BlockReading };
    readonly read: ToolReading;
    readonly list: string;
    /** With a flag of `Clean`: what the command answered, and the rows that stood behind a mark or a reject. */
    readonly cleaned?: {
        readonly way: Clean;
        readonly answer: string;
        readonly rows: readonly string[];
    };
    readonly resumed: Start;
    /** With the flag `early`, where the first start found nothing: the start that began the task behind the story. */
    readonly begins?: Start;
    readonly extracted: readonly Extracted[];
    /** The ids of the run's three sessions. */
    readonly sessions: readonly string[];
    readonly seconds: number;
}

/**
 * `piTalk` of `src/bedrock-peer/pi-talk.ts` with further members of Eidnara's configuration, which that one takes none
 * of: Pi over its RPC mode with the plugin that `env` links, one process for each session.
 */
function piTalkWith(
    peers: Peers,
    env: PiIsolatedEnv,
    host: HermeticHostStack,
    { extraArgs, config }: { extraArgs?: readonly string[]; config: Record<string, unknown> },
): Talk & { client(): PiRpcClient; close(): Promise<void>; readonly notices: readonly string[] } {
    let rpc: PiRpcClient | undefined;
    const notices: string[] = [];
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\npi stderr:\n${rpc?.getStderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    const close = async (): Promise<void> => {
        await rpc?.shutdown();
        rpc = undefined;
    };
    const client = (): PiRpcClient => {
        if (!rpc) throw new Error("no session is open");
        return rpc;
    };
    return {
        client,
        host,
        peer: peers.live,
        diagnostics,
        close,
        notices,
        async open() {
            await close();
            rpc = new PiRpcClient({
                extraArgs,
                mockProviderURL: peers.sentinel.http1Url,
                env,
                extraEnv: { PWD: env.workdir },
                promptTemplates: true,
                modelContextLimit: 30_000,
                bedrock: {
                    baseUrl: peers.live.h2Url,
                    model: MODEL,
                    env: AWS_ENV,
                    anthropicSentinelUrl: peers.sentinel.http1Url,
                },
                eidnaraConfig: {
                    host: { connection_file: host.connectionFile },
                    execute_threshold_percentage: 25,
                    history_summarizer: { model: MODEL_REF },
                    memory: {
                        enabled: true,
                        auto_capture: true,
                        auto_search: { enabled: false },
                        git_commit_indexing: { enabled: false },
                    },
                    ...config,
                },
            });
            rpc.onEvent((event) => {
                if (event.type === "extension_ui_request" && event.method === "notify")
                    notices.push(String(event.message));
            });
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string }>("get_state");
            if (typeof data?.sessionId !== "string")
                throw new Error(`Pi began no session\n${diagnostics()}`);
            return data.sessionId;
        },
        async reopen() {
            throw new Error("a session of Pi is gone on with by `-c`");
        },
        async prompt(text) {
            const timeoutMs = 180_000;
            const end = client().waitForEvent((event) => event.type === "agent_end", {
                timeoutMs,
                label: "agent_end",
            });
            end.catch(() => undefined);
            const response = await client().sendCommand("prompt", { message: text }, { timeoutMs });
            if (response.success === false)
                throw new Error(`prompt failed: ${JSON.stringify(response)}\n${diagnostics()}`);
            await end;
        },
        identity: (session) => ({ project_root: env.workdir, harness: "pi", session }),
    };
}

/** `probe` asked every 250 ms until it holds or `ms` have gone. */
async function within(ms: number, probe: () => Promise<boolean>): Promise<boolean> {
    for (const deadline = Date.now() + ms; Date.now() < deadline; await Bun.sleep(250))
        if (await probe()) return true;
    return false;
}

/** Walks the runs of one sequence in one world and returns the reading of each that it reached. */
async function walk(
    runs: readonly Run[],
    sessions: Sessions,
    flags: readonly Flag[],
    fixtureBin: string,
    stop: AbortSignal,
    print: (line: string) => void,
): Promise<{ readings: Reading[]; log: string; fault?: string }> {
    const opened: Disposable[] = [];
    /** The daemon's log at the sequence's end, as far as the fixture keeps it. */
    let logOf = (): string => "";
    /** The log of each daemon that a restart ended. */
    const lives: string[] = [];
    let log = "";
    const readings: Reading[] = [];
    const extracted: Extracted[] = [];
    let fault: unknown;
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const bare = join(home, "folder");
        mkdirSync(bare);
        for (const checkout of [env.workdir, join(home, "ws", "app")]) {
            const made = Bun.spawnSync(["git", "init", "--quiet", checkout], {
                env: { PATH: process.env.PATH },
            });
            if (made.exitCode !== 0) throw new Error(`git init: ${made.stderr}`);
        }
        const above = join(home, "ws");
        const inside = join(above, "app");
        const dirs: Record<Place, string> = { root: env.workdir, bare, above, inside };
        const dirOf = (place: Place): string => dirs[place];
        const pi = createPiIsolatedEnv();
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, sentinel } = product.peers;
        live.says = (caller, { lastUser }) => {
            if (caller !== "memory_capture") return undefined;
            try {
                return extraction(lastUser, extracted);
            } catch (error) {
                fault ??= error;
                return "";
            }
        };
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        logOf = () => host.hostLog();
        await awaitStore(host, env.workdir);

        /** With the flag `unmanaged`, the harness manages the context window itself: `compaction.enabled` is `false`. */
        const window = flags.includes("unmanaged") ? { compaction: { enabled: false } } : {};
        /** The last session of each harness in each place, by `<harness> <directory>`. */
        const last = new Map<string, string>();
        const goesOn = (harness: Harness, at: string): string | undefined =>
            sessions === "resumed" ? last.get(`${harness} ${at}`) : undefined;
        const start = async (harness: Harness, at: string): Promise<Started> => {
            if (harness === "Pi") {
                // `pi -c` goes on with the last session of the working directory.
                const how = goesOn(harness, at) ? { extraArgs: ["-c"] } : {};
                const talk = piTalkWith(product.peers, { ...pi, workdir: at }, host, {
                    ...how,
                    config: window,
                });
                const command = async (words: string): Promise<string> => {
                    const client = talk.client();
                    const told: string[] = [];
                    const unhook = client.onEvent((event) => {
                        if (event.type !== "extension_ui_request") return;
                        const { id: ask, method, title, message } = event as Record<string, string>;
                        if (
                            method === "setStatus" ||
                            method === "setWidget" ||
                            method === "setTitle"
                        )
                            return;
                        told.push(`${method}: ${title ? `${title}: ` : ""}${message ?? ""}`);
                        if (method === "notify") return;
                        // A dialog is declined, so that nothing is written, but for a command that ends in `--yes`.
                        const confirmed = words.endsWith("--yes");
                        const answer = method === "confirm" ? { confirmed } : { cancelled: true };
                        const line = JSON.stringify({
                            type: "extension_ui_response",
                            id: ask,
                            ...answer,
                        });
                        (
                            client as unknown as {
                                process: { child: { stdin: NodeJS.WritableStream } };
                            }
                        ).process.child.stdin.write(`${line}\n`);
                    });
                    const entries = async (): Promise<string[]> => {
                        const { data } = await client.sendCommand<{
                            entries?: { customType?: string; data?: { text?: string } }[];
                        }>("get_entries");
                        return (data?.entries ?? [])
                            .filter(({ customType }) => customType === "eidnara-status")
                            .map(({ data }) => `entry: ${data?.text ?? ""}`);
                    };
                    const seen = (await entries()).length;
                    void client
                        .sendCommand("prompt", { message: `/eidnara-memory-mark ${words}` })
                        .catch(() => undefined);
                    await within(15_000, async () => {
                        if (told.length === 0) told.push(...(await entries()).slice(seen));
                        return told.length > 0;
                    });
                    // What follows a first line comes within the next second.
                    await Bun.sleep(800);
                    unhook();
                    return told.join("\n---\n") || "(nothing was shown within 15 s)";
                };
                return {
                    talk,
                    project: at,
                    notices: () => [...talk.notices],
                    command,
                    end: talk.close,
                };
            }
            const opencode = await spawnOpencode({
                mockProviderURL: sentinel.http1Url,
                existingEnv: { ...env, workdir: at },
                userHostConnectionFile: host.connectionFile,
                bedrock: {
                    baseURL: live.http1Url,
                    region: CREDENTIALS.region,
                    model: MODEL,
                    anthropicSentinelURL: sentinel.http1Url,
                },
                eidnaraConfig: {
                    history_summarizer: { model: MODEL_REF },
                    memory: { auto_capture: true, auto_search: { enabled: false } },
                    ...window,
                },
                extraEnv: {
                    ...AWS_ENV,
                    PWD: at,
                    HOME: home,
                    OPENCODE_TEST_HOME: home,
                    XDG_STATE_HOME: join(home, "state"),
                },
            });
            const talk = await opencodeTalk(product.peers, opencode.env, host, opencode).catch(
                async (error) => {
                    await opencode.kill();
                    throw error;
                },
            );
            const { createOpencodeClient } = await import("@opencode-ai/sdk");
            const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as {
                session: {
                    command(
                        args: object,
                    ): Promise<{ error?: unknown; response?: { status?: number } }>;
                };
            };
            const command = async (words: string): Promise<string> => {
                const { error, response } = await client.session.command({
                    path: { id },
                    body: {
                        command: "eidnara-memory-mark",
                        arguments: words,
                        model: `amazon-bedrock/${MODEL}`,
                    },
                });
                const text = typeof error === "string" ? error : JSON.stringify(error);
                return response?.status === 400 ? text : `(status ${response?.status}) ${text}`;
            };
            return { talk, project: at, notices: () => [], command, end: opencode.kill };
        };

        let session: Started | undefined;
        let id = "";
        /** The id of each session that was opened, in the order of the openings. */
        const ids: string[] = [];
        const running = (): Started => {
            if (!session) throw new Error("no session is open");
            return session;
        };
        /** The harnesses that stay open, by `<harness> <directory>`, each with its session's id. */
        const stays = new Map<string, readonly [Started, string]>();
        const end = async (): Promise<void> => {
            if (sessions !== "open") await session?.end();
            session = undefined;
        };
        opened.unshift({
            async dispose() {
                await session?.end();
                for (const [left] of stays.values()) if (left !== session) await left.end();
            },
        });
        const identity = () => ({
            ...running().talk.identity(id),
            project_root: running().project,
        });
        const open = async (harness: Harness, at: string): Promise<void> => {
            stop.throwIfAborted();
            const left = stays.get(`${harness} ${at}`);
            if (left) {
                [session, id] = left;
                ids.push(id);
                return;
            }
            session = await start(harness, at);
            const earlier = goesOn(harness, at);
            if (earlier !== undefined && harness === "OpenCode") {
                await session.talk.reopen(earlier);
                id = earlier;
            } else {
                id = await session.talk.open();
            }
            last.set(`${harness} ${at}`, id);
            if (sessions === "open") stays.set(`${harness} ${at}`, [session, id]);
            ids.push(id);
        };
        const say = async (text: string): Promise<CapturedBedrockRequest> => {
            stop.throwIfAborted();
            const { talk } = running();
            const earlier = requestsFor(live, text).length;
            await talk.prompt(text);
            const request = requestsFor(live, text)[earlier];
            if (!request) throw new Error(`no request for "${text}"\n${talk.diagnostics()}`);
            return request;
        };
        const queue = async (): Promise<{ pending: number; completed: number }> => {
            const request = { method: "memory.capture.status", session_id: id };
            const { state, ...counts } = await host.contextRequest(identity(), request);
            if (state !== "available")
                throw new Error(`the queue: ${JSON.stringify({ state, ...counts })}`);
            return { pending: Number(counts.pending), completed: Number(counts.completed) };
        };
        const rows = async (): Promise<string[]> =>
            (await storedRows(host, identity())).map(
                ({ summary, visibility }) => `${String(visibility)}: ${summary}`,
            );
        /**
         * Waits until the sentence stands in the project's memory, or until the `turns` typed since `from` have been
         * read and nothing waits, or for `WAIT_MS`; then says whether it stands and which rows do.
         */
        const settle = async (
            text: string,
            from: { pending: number; completed: number },
            turns: number,
        ): Promise<{ stored: boolean; rows: string[] }> => {
            const stands = async () =>
                (await rows()).some((row) => row.endsWith(`: User stated: ${text}`));
            let idle = 0;
            await within(WAIT_MS, async () => {
                stop.throwIfAborted();
                if (fault) throw fault;
                if (await stands()) return true;
                const { pending, completed } = await queue();
                idle =
                    pending <= from.pending && completed >= from.completed + 2 * turns
                        ? idle + 1
                        : 0;
                // Five seconds with as many messages read as were typed, no more waiting than before, and the sentence not there.
                return idle >= 20;
            });
            // As the typed walk waits: what was typed here and its answers are read, so the session leaves nothing behind.
            await within(30_000, async () => {
                const { pending, completed } = await queue();
                return pending <= from.pending && completed >= from.completed + 2 * turns;
            });
            return { stored: await stands(), rows: await rows() };
        };
        const daemon = (): string =>
            String(JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id);
        const restart = async (): Promise<void> => {
            stop.throwIfAborted();
            const before = daemon();
            lives.push(host.hostLog());
            await host.restartHost();
            await awaitStore(host, env.workdir);
            if (daemon() === before) throw new Error("the daemon was not restarted");
        };

        for (const [at, run] of runs.entries()) {
            const began = Date.now();
            const dir = dirOf(run.place);
            const mark = extracted.length;
            const opening = ids.length;
            const args = [join(home, run.state), dir, queryOf(run.noun), HOST_BIN, "gateway"];

            await open(run.first, dir);
            let from = await queue();
            const early = flags.includes("early");
            let decided: Reading["decided"];
            if (early) {
                // The session ends while the extraction of its sentence is asked, and the answer comes behind its end.
                const released = Promise.withResolvers<void>();
                let asked = false;
                live.holds = ({ caller, request }) => {
                    if (caller !== "memory_capture" || fault) return undefined;
                    if (!(request?.lastUser ?? "").includes(run.decision)) return undefined;
                    asked = true;
                    return released.promise;
                };
                await say(run.decision);
                const wasAsked = await within(WAIT_MS, async () => asked);
                await end();
                live.holds = undefined;
                released.resolve();
                if (!wasAsked) throw new Error("no extraction of the decision was asked");
                decided = { stored: false, rows: [], notices: [] };
            } else {
                await say(run.decision);
                const stood = await settle(run.decision, from, 1);
                // A notice of Pi's comes behind the reading, with the next answer of the daemon or sooner.
                await Bun.sleep(500);
                decided = { ...stood, notices: running().notices() };
                await end();
            }
            const begun = await startTask(args, env.dataDir);
            await restart();

            await open(other(run.first), dir);
            from = await queue();
            const before = blockOf(await say(QUESTION));
            await say(run.correction);
            const settled = await settle(run.correction, from, 2);
            const corrected = { ...settled, notices: running().notices() };
            await end();
            await restart();

            await open(run.first, dir);
            if (early) {
                // As the typed walk does: what waited is read behind a turn of this harness, so one more session asks.
                await say(QUESTION);
                await within(30_000, async () => (await queue()).pending === 0);
                await end();
                await open(run.first, dir);
            }
            from = await queue();
            const after = blockOf(await say(QUESTION));
            // With the flag `cure`, the person says the correction once more in the first harness's session and asks again.
            let cured: Reading["cured"];
            if (flags.includes("cure")) {
                await say(run.correction);
                const { rows: stood } = await settle(run.correction, from, 2);
                cured = { rows: stood, asked: blockOf(await say(QUESTION)) };
            }
            const read = await readByTools(env.dataDir, dir, queryOf(run.noun));
            const list = await running().command("list");
            // With the flag `once`, the person tidies up behind the ninth run alone.
            const tidies = !flags.includes("once") || at === 8;
            const clean = tidies ? CLEANS.find((way) => flags.includes(way)) : undefined;
            const left = (await storedRows(host, identity())).find(
                ({ summary }) => summary === `User stated: ${run.correction}`,
            );
            let cleaned: Reading["cleaned"];
            // The person cleans up once the run is whole, so the task's second start stands ahead of a mark or a reject.
            let marked: Start | undefined;
            if (clean === "stale" || clean === "reject") {
                marked = await startTask(args, env.dataDir);
                const event = clean === "stale" ? "mark_stale" : "explicit_reject";
                const answer = left
                    ? await running().command(`${event} ${left.id} --yes`)
                    : "(the correction stands in no row)";
                cleaned = { way: clean, answer, rows: await rows() };
            }
            await end();
            // A task that found nothing at its first start begins here, and a further start prints what it then used.
            const begins =
                early && begun.did === "failed" ? await startTask(args, env.dataDir) : undefined;
            const resumed = marked ?? (await startTask(args, env.dataDir));
            if (clean === "erase" || clean === "delete") {
                const named = ["--workspace", "any", "--directory", dir, "--operator", "h468"];
                const words =
                    clean === "erase"
                        ? ["workspace", "erase-record", ...named, "--key", left?.id ?? "mem_none"]
                        : ["workspace", "delete-memory", ...named];
                const ran = Bun.spawnSync([HOST_BIN, ...words], {
                    env: { XDG_DATA_HOME: env.dataDir, HOME: home },
                });
                const answer = `status ${ran.exitCode}\n${ran.stdout}\n${ran.stderr}`;
                cleaned = { way: clean, answer, rows: [] };
            }

            const reading: Reading = {
                run,
                decided,
                begun,
                before,
                corrected,
                after,
                ...(cured ? { cured } : {}),
                read,
                list,
                resumed,
                ...(begins ? { begins } : {}),
                ...(cleaned ? { cleaned } : {}),
                extracted: extracted.slice(mark),
                sessions: ids.slice(opening),
                seconds: Math.round((Date.now() - began) / 1000),
            };
            readings.push(reading);
            print(lineOf(at + 1, reading));
        }
    } catch (error) {
        fault ??= error;
    } finally {
        log = [...lives, logOf()].join("\n=== the daemon was restarted ===\n");
        await disposeAll(opened).catch((error) => {
            fault ??= error;
        });
    }
    return { readings, log, ...(fault ? { fault: String((fault as Error).stack ?? fault) } : {}) };
}

/** The values that the rows of a subject name, in the rows' order. */
function valuesOf(rows: readonly string[], noun: string): string[] {
    const stem = `${stemOf(noun)} `;
    return rows
        .filter((row) => row.includes(stem))
        .map((row) => row.slice(row.indexOf(stem) + stem.length).replace(/\.$/, ""));
}

const lastValue = (text: string): string => text.split(" ").at(-1)?.replace(/\.$/, "") ?? "";

/** Whether the run met the statement, and where it did not. */
export function verdict({ run, decided, begun, before, corrected, after, read, resumed }: Reading) {
    const [was, is] = [lastValue(run.decision), lastValue(run.correction)];
    const alone = (values: readonly string[], value: string) =>
        values.length === 1 && values[0] === value;
    const unmet: string[] = [];
    const given = valuesOf(before.rules, run.noun);
    if (!alone(given, was))
        unmet.push(`the second harness was given [${given}] for the decision ${was}`);
    const behind = valuesOf(after.rules, run.noun);
    if (!alone(behind, is))
        unmet.push(`the first harness was given [${behind}] for the correction ${is}`);
    const summaries = read.memories.map(({ summary, label, outcome }) =>
        summary === undefined ? outcome : `${summary}${label ? ` (${label})` : ""}`,
    );
    const found = valuesOf(summaries, run.noun);
    if (!alone(found, is)) unmet.push(`the tool mode read [${found}] for the correction ${is}`);
    if (resumed.did !== "result" || lastValue(resumed.summary ?? "") !== is)
        unmet.push(
            `the task's second start ${resumed.did === "result" ? `printed ${lastValue(resumed.summary ?? "")}, told \`${resumed.told}\`` : `ended ${resumed.did} with ${resumed.status}`}`,
        );
    const notes: string[] = [];
    if (!decided.stored) notes.push("the decision did not come to stand as typed");
    if (!corrected.stored) notes.push("the correction did not come to stand as typed");
    if (begun.did !== "half way")
        notes.push(
            `the task's first start ${begun.did === "result" ? `printed ${lastValue(begun.summary ?? "")}, told \`${begun.told}\`` : `ended ${begun.did} with ${begun.status}`}`,
        );
    for (const reading of [before, after])
        if (reading.elsewhere.length > 0)
            notes.push(`beside the block's rules the request held [${reading.elsewhere}]`);
    return { met: unmet.length === 0, unmet, notes, given, behind, found };
}

function lineOf(number: number, reading: Reading): string {
    const { run, resumed, seconds } = reading;
    const { met, unmet, notes, given, behind, found } = verdict(reading);
    const task =
        resumed.did === "result"
            ? `${lastValue(resumed.summary ?? "")}, told \`${resumed.told}\``
            : `${resumed.did} (${resumed.status})`;
    return [
        `run ${number}, ${run.first} first, ${PLACES[run.place]}, ${lastValue(run.decision)} then ${lastValue(run.correction)} of "${run.noun}", ${run.state}, ${seconds} s`,
        `second harness [${given}]; first harness behind the correction [${behind}]; Read [${found}]; task ${task}`,
        met ? "MET" : `NOT MET: ${unmet.join("; ")}`,
        ...(notes.length > 0 ? [`notes: ${notes.join("; ")}`] : []),
    ].join(" | ");
}

/** Throws where the world could not stand below `own`, before anything is started. */
function refuseUnfit(own: string): void {
    const bytes = Buffer.byteLength(createIsolatedEnv().dataDir);
    if (bytes > DATA_ROOT_BYTES)
        throw new Error(`a data root below TMPDIR has ${bytes} bytes: name a shorter TMPDIR`);
    requireTrustedAncestors(own);
    const names = [".git", ".opencode", "opencode.json", "opencode.jsonc", "CONTEXT.md"];
    const above = [own];
    while (above[0] !== "/") above.unshift(dirname(above[0] as string));
    for (const dir of above)
        for (const name of [...names, ...INSTRUCTION_FILES])
            if (existsSync(join(dir, name)))
                throw new Error(`TMPDIR lies below ${join(dir, name)}, which the runs would meet`);
}

const WAYS: readonly Way[] = ["literal", "next", "subject", "back"];
const STATES: readonly State[] = ["new", "same"];

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const out = process.env.H468_OUT;
    if (!out) throw new Error("H468_OUT must name a directory for the records");
    mkdirSync(out, { recursive: true });
    const all = WAYS.flatMap((way) =>
        STATES.flatMap((state) =>
            (Object.keys(ORDERS) as Order[]).map((order) => `${way}:${state}:${order}`),
        ),
    );
    /** What a run with no argument walks: the three orders over both places, a session begun at each opening. */
    const first = all.filter((name) => /:[abc]$/.test(name));
    const names = process.argv.length > 2 ? process.argv.slice(2) : first;
    // A name is one of `all`, then the sessions where they are not begun anew, then flags.
    const NAME =
        /^[a-z]+:[a-z]+:[a-gl](:(fresh|resumed|open))?(:(unmanaged|cure|early|once|stale|reject|erase|delete))*$/;
    for (const name of names)
        if (!NAME.test(name) || !all.includes(name.split(":").slice(0, 3).join(":")))
            throw new Error(`no sequence ${name}`);
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "rp-"))));
    process.env.TMPDIR = own;
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    const stop = new AbortController();
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"])
        process.on(signal, () => stop.abort(new Error(`stopped by ${signal}`)));
    let unmet = 0;
    try {
        refuseUnfit(own);
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(sources.reason);
        for (const built of [HOST_BIN, TASK_BIN])
            if (!isExecutableFile(built)) throw new Error(`${built} is not built`);
        ensurePiInstall();
        isolate(own);
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = resolve(await buildDirectHostFixture());
        for (const name of names) {
            stop.signal.throwIfAborted();
            const [way, state, order, ...rest] = name.split(":") as [
                Way,
                State,
                Order,
                ...string[],
            ];
            const sessions = (["resumed", "open"] as const).find((kind) => rest.includes(kind));
            const flags = (["unmanaged", "cure", "early", "once", ...CLEANS] as const).filter(
                (flag) => rest.includes(flag),
            );
            console.log(`sequence ${name}`);
            const { readings, log, fault } = await walk(
                sequenceOf(way, state, order),
                sessions ?? "fresh",
                flags,
                fixtureBin,
                stop.signal,
                console.log,
            );
            if (fault)
                console.log(
                    `sequence ${name} ended at run ${readings.length + 1}: ${fault.split("\n", 1)[0]}`,
                );
            writeFileSync(join(out, `${name.replaceAll(":", "-")}.host.log`), log);
            const verdicts = readings.map(verdict);
            unmet += verdicts.filter(({ met }) => !met).length + (fault ? 1 : 0);
            const file = name.replaceAll(":", "-");
            // The two requests of each run stand whole in files of their own, and the record names them.
            const light = readings.map((reading, at) => {
                const pathOf = (which: string) => `requests/${file}-run${at + 1}-${which}.txt`;
                const write = (which: string, { request, ...rest }: BlockReading) => {
                    mkdirSync(join(out, "requests"), { recursive: true });
                    writeFileSync(
                        join(out, pathOf(which)),
                        `=== system ===\n${request.system}\n=== messages ===\n${request.messages}\n`,
                    );
                    return { ...rest, request: pathOf(which) };
                };
                const kept = (which: "before" | "after") => write(which, reading[which]);
                const cured = reading.cured && {
                    rows: reading.cured.rows,
                    asked: write("cured", reading.cured.asked),
                };
                return {
                    ...reading,
                    before: kept("before"),
                    after: kept("after"),
                    ...(cured ? { cured } : {}),
                };
            });
            const record = {
                sequence: name,
                readings: light,
                verdicts,
                ...(fault ? { fault } : {}),
            };
            writeFileSync(join(out, `${file}.json`), `${JSON.stringify(record, null, 1)}\n`);
        }
    } finally {
        removeFixtureRoot(own);
    }
    return unmet === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(await main());
