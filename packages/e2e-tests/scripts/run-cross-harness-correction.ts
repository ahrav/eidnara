#!/usr/bin/env bun

/**
 * Shows a decision that one harness records, found and corrected by another behind a restart of the daemon, and the
 * correction reaching a host's task and a new session behind the next restart:
 *
 *     bun packages/e2e-tests/scripts/run-cross-harness-correction.ts
 *
 * Three runs, each on a data root and a harness home of its own: a plugin records and Claude Code, which has no
 * integration of this product and calls the tools of the gateway's tool mode alone, corrects; the same with the roles
 * reversed; and the first again in a directory with no repository. Every record is written by a plugin's memory tool or by
 * the tool mode's `memory_write`, and every text is made up. The host's task is the example `resumed_task`, which stands in
 * the place of another system's host; no such host runs here.
 *
 * It needs `TMPDIR`, a directory with a short path and no repository above it, in which it works in a directory of its
 * own; `npm`, which installs the harness of the README's version from the public registry; `opencode` and `node` on
 * `PATH`; and these, built from the repository's root:
 *
 *     bun run inputs:fetch
 *     cargo +1.98 build --locked -p daemon --bin eidnara-host
 *     bun run --cwd packages/shm-native build
 *     bun run payload:dev
 *     cargo +1.98 build --locked -p portable-conformance --example resumed_task
 *     bun run --cwd packages/opencode-plugin build
 *     bun run --cwd packages/e2e-tests ensure:pi-dist
 *
 * `EIDNARA_E2E_PAYLOAD_DIR` names another payload than the built one. The model is scripted and stands on the loopback.
 * Each step prints what its reader was given, and each run one verdict. The status is 0 where the three runs passed.
 */

import { existsSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { dataRootFitsSetupSocket } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { waitFor } from "../src/harness-primitives";
import { createdId } from "../src/memory-tool-results";
import { MockProvider, type MockResponse } from "../src/mock-provider/server";
import { createIsolatedEnv, type IsolatedEnv } from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { isExecutableFile } from "../src/rust-runner/daemon-examples";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    missingPayloadFiles,
    PAYLOAD_DIR_ENV,
    PayloadHost,
    payloadManifestDigest,
} from "../src/rust-runner/payload-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";
import { publishedToolName, runScriptedToolCall } from "../src/scripted-tool-call";
import { isolate } from "./pair-memory";
import { blocks, install, output, readmeCommands, resultOf } from "./run-tool-only-harness";
import { hostTask, makePlace } from "./typed-walk";

const REPO_ROOT = resolve(import.meta.dir, "../../..");

/** The three texts of a run's one record. Each holds the words of `QUERY`, and none is part of another. */
const TEXTS = {
    decision: "The qilvane exporter writes its frames to the queue marrow-one.",
    revision: "The qilvane exporter writes its frames to the queue tindle-two.",
    correction: "The qilvane exporter writes its frames to the queue brack-three.",
};
const QUERY = "qilvane exporter";
/** For how long a daemon that was started or restarted may open its store. */
const STORE_MS = 60_000;
/** One of the names that the plugins' memory tool takes, and one that a session's memory block can hold. */
const CATEGORY = "ARCHITECTURE";

type PluginName = "OpenCode" | "Pi";

interface Plan {
    readonly plugin: PluginName;
    readonly recordedBy: "the plugin" | "the tool-only harness";
    readonly place: "root" | "bare";
}

const PLANS: readonly Plan[] = [
    { plugin: "OpenCode", recordedBy: "the plugin", place: "root" },
    { plugin: "Pi", recordedBy: "the tool-only harness", place: "root" },
    { plugin: "OpenCode", recordedBy: "the plugin", place: "bare" },
];

function nameOf({ plugin, recordedBy, place }: Plan): string {
    const roles =
        recordedBy === "the plugin"
            ? `${plugin} records, the tool-only harness corrects`
            : `the tool-only harness records, ${plugin} corrects`;
    return `${roles}, ${place === "root" ? "in a repository" : "in a directory with no repository"}`;
}

type Json = Record<string, unknown>;

/** A session of a plugin in a harness process of its own. */
export interface PluginSession {
    /** One prompt in which the model calls `tool` once: the tool's result, and the requests that offered the tool. */
    call(tool: string, input: Json): Promise<{ result: string; sent: Json[] }>;
    end(): Promise<void>;
}

/** What the script starts and says, which its test replaces. */
interface Parts {
    readonly payload: string;
    readonly example: string;
    openPlugin(name: PluginName, env: IsolatedEnv, host: HarnessHost): Promise<PluginSession>;
    print(line: string): void;
    readonly stop?: AbortSignal;
}

/** The pair of a record, as a Find's result and a Read name it. */
interface Pair {
    readonly source: "memory";
    readonly key: string;
    readonly revision: number;
}

/** Fails the step with what was read in the place of `expected`. */
function expectEqual(what: string, read: unknown, expected: unknown): void {
    if (isDeepStrictEqual(read, expected)) return;
    throw new Error(`${what}: read ${JSON.stringify(read)}, expected ${JSON.stringify(expected)}`);
}

/** The pairs that a Find's answer names, and `undefined` where it holds no list, which no list equals. */
function pairsOf(found: Json): Pair[] | undefined {
    if (!Array.isArray(found.results)) return undefined;
    return found.results.map(({ source, key, revision }: Pair) => ({ source, key, revision }));
}

/** The outcome that a Find's answer reports of `memory`. */
const outcomeOf = ({ sources }: Json): unknown =>
    Array.isArray(sources) ? sources.find((it) => it.source === "memory")?.outcome : undefined;

const FIND = { query: QUERY, sources: ["memory"], limit: 8 };
const contentOf = (summary: string) => ({ category: CATEGORY, summary, rationale: "" });

/** The object of the README's launch that maps a project, for the project at `directory`. */
export function readmeBind(
    directory: string,
    readme = readFileSync(join(REPO_ROOT, "README.md"), "utf8"),
) {
    const launches = [...readme.matchAll(/^eidnara-host gateway --tools '(\{.*\})'$/gm)];
    const [bind, ...more] = launches
        .map(([, text = ""]) => JSON.parse(text) as Json)
        .filter(({ existing_project }) => existing_project === true);
    if (bind === undefined || more.length > 0)
        throw new Error("README.md holds no single launch of the tool mode that maps a project");
    return { ...bind, directory };
}

type ToolCall = readonly [name: string, args: object];

/** What `text` holds as JSON, and `undefined` where it is none. */
function parsed(text: string): Json | undefined {
    try {
        return JSON.parse(text);
    } catch {
        return undefined;
    }
}

const ASK = `exec "$1" gateway --tools "$2" < <(printf '%s\\n' "\${@:3}")`;

/** The answers of one tool server to `calls`, one for each. The server is launched with `bind` and ends with its input. */
async function ask(launcher: string, dataRoot: string, bind: object, calls: readonly ToolCall[]) {
    const lines = calls.map(([name, args], id) =>
        JSON.stringify({
            jsonrpc: "2.0",
            id,
            method: "tools/call",
            params: { name, arguments: args },
        }),
    );
    const command = ["bash", "-c", ASK, "ask", launcher, JSON.stringify(bind), ...lines];
    const env = { PATH: process.env.PATH ?? "", XDG_DATA_HOME: dataRoot };
    const replies = (await output(command, dataRoot, env)).trimEnd().split("\n");
    return calls.map((_, at): Json => {
        const reply = JSON.parse(replies[at] ?? "null");
        const text = reply?.id === at ? reply.result?.content?.[0]?.text : undefined;
        const answer = parsed(text);
        if (!answer || answer.refusal) throw new Error(`the tool server replied ${replies[at]}`);
        return answer;
    });
}

/** A call that the scripted model makes, with an input that can go by the answers to the calls ahead of it. */
interface Planned {
    readonly id: string;
    readonly tool: "memory_find" | "memory_read" | "memory_write";
    input(answers: Readonly<Record<string, Json | undefined>>): object | undefined;
}

const published = (tool: string): string => `mcp__eidnara__${tool}`;
/** The harness holds a server's tools back until this tool of its own has loaded them. */
const LOADER = "ToolSearch";
const USAGE = { input_tokens: 1, output_tokens: 1 };

/** The JSON of a result, and `undefined` for one that is marked as an error or holds none. */
function answerIn(messages: unknown, id: string): Json | undefined {
    const result = resultOf(messages, id);
    return result === undefined || result.error ? undefined : parsed(result.text);
}

/**
 * The model's answer to one request: the first of `calls` that the request holds no result of, behind a call that loads
 * the tools where the request does not offer them, and a text where nothing is left to call or a call has no input to
 * make. A request of the harness's own offers neither tool.
 */
function scriptedModel({ messages, tools }: Json, calls: readonly Planned[]): MockResponse {
    const call = (id: string, name: string, input: object): MockResponse => ({
        content: [{ type: "tool_use", id, name, input }],
        stop_reason: "tool_use",
        usage: USAGE,
    });
    const offered = ((tools ?? []) as { name?: string }[]).map(({ name }) => name);
    const done: MockResponse = { text: "Done.", usage: USAGE };
    const next = calls.find(({ id }) => answerIn(messages, id) === undefined);
    if (next === undefined || resultOf(messages, next.id) !== undefined) return done;
    const input = next.input(
        Object.fromEntries(calls.map(({ id }) => [id, answerIn(messages, id)])),
    );
    if (input === undefined) return done;
    const names = calls.map(({ tool }) => published(tool));
    if (names.every((name) => offered.includes(name)))
        return call(next.id, published(next.tool), input);
    if (offered.includes(LOADER) && resultOf(messages, "load") === undefined)
        return call("load", LOADER, { query: `select:${names.join(",")}` });
    return done;
}

/** The answers to `calls` in a run's event stream, where the harness made each once and in order. */
function answersOf(stream: string, calls: readonly Planned[]): Record<string, Json> {
    const [first, ...events] = stream
        .trim()
        .split("\n")
        .map((line) => JSON.parse(line));
    expectEqual("the harness's servers at its first event", first.mcp_servers, [
        { name: "eidnara", status: "connected", source: "local" },
    ]);
    const messages = events.flatMap(({ message }) => (message ? [message] : []));
    const made = blocks(messages).flatMap(({ type, id, name }) =>
        type === "tool_use" && id !== "load" ? [[id, name]] : [],
    );
    expectEqual(
        "the harness's calls",
        made,
        calls.map(({ id, tool }) => [id, published(tool)]),
    );
    return Object.fromEntries(
        calls.map(({ id }) => {
            const answer = answerIn(messages, id);
            if (answer) return [id, answer];
            throw new Error(`the harness's ${id} got ${resultOf(messages, id)?.text}`);
        }),
    );
}

/** Runs the tool-only harness once, headless and by the README's line, in the directory `project`. */
async function harnessTurn(
    env: Awaited<ReturnType<typeof install>>,
    run: string,
    project: string,
    calls: readonly Planned[],
) {
    const endpoint = new MockProvider();
    endpoint.addMatcher((body) => scriptedModel(body, calls));
    const { baseURL } = await endpoint.start();
    // The first flag leaves out the servers of any `.mcp.json` in a directory above the project.
    const flags = "--setting-sources local --output-format stream-json --verbose";
    const stream = await output(["bash", "-c", `${run} ${flags}`], project, {
        ...env,
        // The README's value: a headless run's first turn waits this long for the tool server, and not about 2 seconds.
        CLAUDE_CODE_MCP_STARTUP_WAIT_MS: "20000",
        ANTHROPIC_BASE_URL: baseURL,
        ANTHROPIC_API_KEY: `placeholder-${crypto.randomUUID()}`,
    }).finally(() => endpoint.stop());
    return answersOf(stream, calls);
}

const MEMORY = "eidnara_memory";

/** The one row of a plugin's search, which has to hold `text` and read as model inference; its id and the requests. */
async function findByPlugin(session: PluginSession, text: string) {
    const query = { query: QUERY, sources: ["memory"] };
    const { result, sent } = await session.call("eidnara_search", query);
    const rows = [
        ...result.matchAll(/^\[\d+\] \[memory\] .* id=(mem_[0-9a-f]{32}) .*\n {2}(.*)$/gm),
    ];
    expectEqual(
        "the texts of the plugin's search",
        rows.map(([, , body]) => body),
        [text],
    );
    const [row = "", id = ""] = rows[0] ?? [];
    if (!row.includes(" trust=[labeled] ") || row.includes("inferred"))
        throw new Error(`the plugin's row has another label: ${row}`);
    return { id, sent };
}

/** A plugin's agent finds the record that says `from` and gives it the text `to` by the memory tool. */
async function reviseByPlugin(session: PluginSession, from: string, to: string): Promise<void> {
    const { id } = await findByPlugin(session, from);
    const input = { action: "revise", objectId: id, category: CATEGORY, content: to };
    createdId((await session.call(MEMORY, input)).result);
}

const putCall = (text: string): Planned => ({
    id: "put",
    tool: "memory_write",
    input: () => ({
        source: "memory",
        write_id: "made-up-first-write",
        put: { content: contentOf(text) },
    }),
});

/** A Find, a Read of its first result, and the correction of that result, each by the pair that the Find names. */
const correctCalls = (text: string): Planned[] => {
    const found = ({ find = {} }: Readonly<Record<string, Json | undefined>>) =>
        outcomeOf(find) === "complete" ? pairsOf(find)?.[0] : undefined;
    return [
        { id: "find", tool: "memory_find", input: () => FIND },
        { id: "read", tool: "memory_read", input: found },
        {
            id: "correct",
            tool: "memory_write",
            input(answers) {
                const pair = found(answers);
                if (!pair) return undefined;
                const { key, revision } = pair;
                const correct = { key, revision, content: contentOf(text) };
                return { source: "memory", write_id: "made-up-correction", correct };
            },
        },
    ];
};

function expectWritten(answer: Json | undefined, { key, revision }: Pair): void {
    const { outcome, refusal, key: written, revision: at } = answer ?? {};
    expectEqual(
        "the write's answer",
        [outcome ?? refusal, written, at],
        ["written", key, revision],
    );
}

const daemonOf = ({ connectionFile }: PayloadHost): unknown =>
    JSON.parse(readFileSync(connectionFile, "utf8")).daemon_id;

/** What a step does, and what it prints of what its reader was given. */
type Step = (what: string, act: () => Promise<string>) => Promise<void>;

/** The seven steps of one run, each of which throws where its reader is given anything else than it has to be. */
async function walk(plan: Plan, parts: Parts, env: IsolatedEnv, step: Step): Promise<void> {
    const { dataDir } = env;
    const home = dirname(dataDir);
    const project = makePlace(plan.place, env.workdir);
    const launcher = join(parts.payload, "payload/bin/eidnara-host");
    const bind = readmeBind(project);
    const commands = readmeCommands({
        "data root": dataDir,
        "eidnara-host": launcher,
        bind: JSON.stringify(bind),
    });
    const harness = await install(join(home, "harness"), commands.version);
    const task = hostTask(
        parts.example,
        [join(home, "task.json"), project, QUERY, launcher, "gateway"],
        { PATH: process.env.PATH, XDG_DATA_HOME: dataDir },
        { stop: parts.stop },
    );
    // From here on the data root is kept, by name, where no stop of its daemon is confirmed.
    noteFixtureRoot(dataDir, true);
    const host = PayloadHost.start(dataDir, parts.payload);
    /** The current pair of the run's one record. */
    let pair: Pair = { source: "memory", key: "", revision: 1 };

    const inPlugin = async <T>(act: (session: PluginSession) => Promise<T>): Promise<T> => {
        const session = await parts.openPlugin(plan.plugin, env, host);
        try {
            return await act(session);
        } finally {
            await session.end();
        }
    };
    const inHarness = async (calls: Planned[]) => {
        await output(["bash", "-c", commands.register], project, harness);
        return harnessTurn(harness, commands.run, project, calls);
    };
    /** Waits for a Find that is whole, since the store opens behind the daemon's start, and holds it to `pairs`. */
    const expectStored = async (pairs: Pair[]): Promise<void> => {
        const found = async () => {
            const [answer = {}] = await ask(launcher, dataDir, bind, [["memory_find", FIND]]);
            const outcome = outcomeOf(answer);
            // No store that is still to open answers so, and no later Find would cure it.
            if (outcome === undefined)
                throw new Error(`a Find reports no memory: ${JSON.stringify(answer)}`);
            return outcome === "complete" ? answer : undefined;
        };
        const answer = await waitFor("a whole Find", found, STORE_MS, () => host.hostLog());
        expectEqual("the records that stand", pairsOf(answer), pairs);
    };
    const restart = async (): Promise<string> => {
        const before = daemonOf(host);
        host.restart();
        if (isDeepStrictEqual(daemonOf(host), before))
            throw new Error("the daemon was not restarted");
        await expectStored([pair]);
        return `one record stands, at revision ${pair.revision}`;
    };

    const recordByPlugin = async () => {
        const input = { action: "create", category: CATEGORY, content: TEXTS.decision };
        const { result } = await inPlugin((session) => session.call(MEMORY, input));
        pair = { ...pair, key: createdId(result) };
        return `${plan.plugin}'s memory tool wrote "${TEXTS.decision}"`;
    };
    const recordByHarness = async () => {
        const { put } = await inHarness([putCall(TEXTS.decision)]);
        pair = { ...pair, key: String(put?.key) };
        expectWritten(put, pair);
        return `the harness's memory_write wrote "${TEXTS.decision}"`;
    };
    // The plugin's agent revises the record first, so the pair that the harness corrects is one that only its Find gives.
    const correctByHarness = async () => {
        const { decision, revision, correction } = TEXTS;
        await inPlugin((session) => reviseByPlugin(session, decision, revision));
        pair = { ...pair, revision: 2 };
        const { find = {}, read, correct } = await inHarness(correctCalls(correction));
        // The harness's stream is apart from the request by which the scripted model went on.
        const seen = [outcomeOf(find), pairsOf(find)];
        expectEqual("the outcome and the pairs of the harness's Find", seen, ["complete", [pair]]);
        // A build that raises the revision and keeps the text fails here.
        expectEqual(
            "the harness's Read at revision 2",
            [read?.outcome, read?.content],
            ["content", contentOf(revision)],
        );
        pair = { ...pair, revision: 3 };
        expectWritten(correct, pair);
        return `${plan.plugin} revised to "${revision}"; the harness found the record at revision 2, read that text and corrected it`;
    };
    const correctByPlugin = async () => {
        await inPlugin((session) => reviseByPlugin(session, TEXTS.decision, TEXTS.correction));
        pair = { ...pair, revision: 2 };
        return `${plan.plugin} found "${TEXTS.decision}" by its search and corrected it`;
    };
    const resumeTask = async () => {
        const used: Json = { ...(await task.resume()) };
        const { told, source, key, revision, content } = used;
        const read = { told, source, key, revision, content };
        const expected = { told: "changed", ...pair, content: contentOf(TEXTS.correction) };
        expectEqual("the task's line", read, expected);
        return `told \`changed\` of the first pair, it printed "${TEXTS.correction}"`;
    };
    const findInNewSession = async () => {
        const { sent } = await inPlugin((session) => findByPlugin(session, TEXTS.correction));
        // The daemon's head of a session's first request is where its memory block stands, ahead of any result.
        const messages = JSON.stringify(sent[0]?.messages);
        if (!messages?.includes("<session-history>"))
            throw new Error("the session's first request has no head from the daemon");
        const opened = JSON.stringify(sent[0]);
        const held = Object.values(TEXTS).filter((text) => opened.includes(text));
        expectEqual("the record's texts in the session's first request", held, []);
        return `its search gave "${TEXTS.correction}" as trust=[labeled], and its first request held no text of the record`;
    };

    // A mapped Bind of the same directory is the same project, whatever its workspace is called, and finds the record. So
    // the second workspace's Bind names the directory without `existing_project`, and opens a root of its own.
    const askSecondWorkspace = async () => {
        const other = { ...bind, workspace: "another-workspace", existing_project: undefined };
        const calls: ToolCall[] = [
            ["memory_find", FIND],
            ["memory_read", pair],
            ["memory_read", { ...pair, revision: 1 }],
        ];
        const readBy = async (asked: object) => {
            const [found = {}, ...reads] = await ask(launcher, dataDir, asked, calls);
            return [outcomeOf(found), pairsOf(found), ...reads.map(({ outcome }) => outcome)];
        };
        // The first workspace's answers show that the same calls find what the second is not told of.
        const own = await readBy(bind);
        expectEqual("the first workspace's answers", own, [
            "complete",
            [pair],
            "content",
            "changed",
        ]);
        const others = await readBy(other);
        expectEqual("the second workspace's answers", others, [
            "complete",
            [],
            "missing",
            "missing",
        ]);
        return "its Find named no result, and both pairs read `missing`";
    };

    const byPlugin = plan.recordedBy === "the plugin";
    try {
        await expectStored([]);
        await step(`${plan.recordedBy} records`, byPlugin ? recordByPlugin : recordByHarness);
        await step("the first restart", restart);
        await step(`${byPlugin ? "the tool-only harness" : "the plugin"} corrects`, async () => {
            // The task takes the first pair and is stopped half way, ahead of the correction.
            await task.begin();
            return byPlugin ? correctByHarness() : correctByPlugin();
        });
        await step("the second restart", restart);
        await step("the reference example goes on", resumeTask);
        await step("a new session of the plugin", findInNewSession);
        await step("a second workspace", askSecondWorkspace);
    } finally {
        await host.stop();
    }
}

/** Makes the three runs one behind another, prints their steps and verdicts, and returns the exit status. */
export async function runAll(parts: Parts): Promise<number> {
    const { print, stop } = parts;
    print(
        "The host's task is the example `resumed_task`; it stands in the place of another system's host.",
    );
    print(
        "Two principals of one workspace read each other's memory, also where they map one repository. A record kept for one principal alone (#1932, #1857) is the exception, and these runs write none.",
    );
    let passed = 0;
    for (const plan of PLANS) {
        if (stop?.aborted) break;
        const name = nameOf(plan);
        const env = createIsolatedEnv();
        const home = noteFixtureRoot(dirname(env.dataDir));
        let at = "the setup";
        let steps = 0;
        let failure: { at: string; error: unknown } | undefined;
        const step: Step = async (what, act) => {
            stop?.throwIfAborted();
            steps += 1;
            at = `step ${steps}, ${what}`;
            try {
                print(`  ${at}: ${await act()}`);
            } catch (error) {
                failure = { at, error };
                throw error;
            }
            at = `behind ${at}`;
        };
        print(`${name}:`);
        await walk(plan, parts, env, step).catch((error) => {
            failure ??= { at, error };
        });
        removeFixtureRoot(home);
        if (failure) {
            console.error(failure.error);
            const { message } = failure.error as Error;
            print(`FAILED at ${failure.at}: ${message.split("\n", 1)[0]} (${name})`);
            continue;
        }
        passed += 1;
        print(`passed: ${name}`);
    }
    return passed === PLANS.length ? 0 : 1;
}

/** Opens OpenCode or Pi with its built plugin on the daemon of `host`, which the session leaves running. */
async function openPlugin(
    name: PluginName,
    env: IsolatedEnv,
    host: HarnessHost,
): Promise<PluginSession> {
    const { connectionFile } = host;
    // No summarizer is named, so the head that the run looks at is sent only where it holds something, as a document.
    writeFileSync(join(env.workdir, "ARCHITECTURE.md"), "One parser.\n");
    // No prompt of a run states a rule, and none is to be read for one or to be given a hint of the record unasked.
    const memory = { enabled: true, auto_capture: false, auto_search: { enabled: false } };
    const offering = (requests: { body: Json }[], tool: string) =>
        requests.map(({ body }) => body).filter((body) => publishedToolName(body, tool) !== null);
    if (name === "Pi") {
        const pi = await PiTestHarness.create({
            env: { ...createPiIsolatedEnv(), workdir: env.workdir },
            eidnaraConfig: { host: { connection_file: connectionFile }, memory },
        });
        return {
            async call(tool, input) {
                const result = await runScriptedPiToolCall(pi, tool, input);
                return { result, sent: offering(pi.mock.requests(), tool) };
            },
            end: () => pi.dispose(),
        };
    }
    const kept: HarnessHost = {
        connectionFile,
        hostLog: () => host.hostLog(),
        stop: async () => undefined,
    };
    // A home and a state directory of the run's own, so that no session touches those of whoever runs this. The harness
    // starts OpenCode with this process's variables, so the three stand here while it starts. It asks `cargo` about the
    // workspace first, which finds its two homes by `HOME` and is told them.
    const home = dirname(env.dataDir);
    const own = { HOME: home, OPENCODE_TEST_HOME: home, XDG_STATE_HOME: join(home, "state") };
    const outside = { ...process.env };
    const { CARGO_HOME = join(homedir(), ".cargo"), RUSTUP_HOME = join(homedir(), ".rustup") } =
        outside;
    Object.assign(process.env, { CARGO_HOME, RUSTUP_HOME }, own);
    const opencode = await RustTestHarness.createWithHost(
        { env, eidnaraConfig: { memory } },
        async () => kept,
    ).finally(() => {
        for (const name of Object.keys(own))
            if (outside[name] === undefined) delete process.env[name];
            else process.env[name] = outside[name];
    });
    let session: string;
    try {
        // What the process was started with, as the kernel holds it.
        const given = readFileSync(`/proc/${opencode.opencode.pid}/environ`, "utf8").split("\0");
        const unset = Object.entries(own).filter((entry) => !given.includes(entry.join("=")));
        if (unset.length > 0)
            throw new Error(
                `OpenCode was started without the run's own ${unset.map(([name]) => name)}`,
            );
        session = await opencode.createSession();
    } catch (error) {
        await opencode.dispose();
        throw error;
    }
    return {
        async call(tool, input) {
            const prompt = `Run ${tool}.`;
            const { resultText } = await runScriptedToolCall(opencode, session, {
                tool,
                input,
                prompt,
            });
            return { result: resultText, sent: offering(opencode.requests(), tool) };
        },
        end: () => opencode.dispose(),
    };
}

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory for the run");
    const payload = resolve(
        process.env[PAYLOAD_DIR_ENV] ?? join(REPO_ROOT, "packages/host-linux-x64-gnu"),
    );
    const example = join(REPO_ROOT, "target/debug/examples/resumed_task");
    const missing = missingPayloadFiles(payload).map((file) => join(payload, file));
    if (!isExecutableFile(example)) missing.push(example);
    if (missing.length > 0) throw new Error(`build these first: ${missing.join(", ")}`);
    for (const { ok, skipReason } of [RustTestHarness.detectPrereqs(), detectPiPrereqs()])
        if (!ok) throw new Error(skipReason);
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "xh-"))));
    try {
        for (let dir = own; dir !== "/"; dir = dirname(dir))
            if (existsSync(join(dir, ".git")))
                throw new Error(`TMPDIR lies in the repository ${dir}`);
        isolate(own);
        const { dataDir } = createIsolatedEnv();
        if (!dataRootFitsSetupSocket(dataDir))
            throw new Error(`${dataDir} is too long for a data root: set a shorter TMPDIR`);
        // The daemon outlives a signal to this process, so a signal ends the run at its next step, which stops it.
        const stop = new AbortController();
        for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"])
            process.on(signal, () => stop.abort(new Error(`stopped by ${signal}`)));
        const digest = payloadManifestDigest(payload);
        console.log(`build: payload-manifest digest ${digest}`);
        const print = (line: string) => console.log(line);
        const status = await runAll({ payload, example, openPlugin, print, stop: stop.signal });
        if (payloadManifestDigest(payload) !== digest)
            throw new Error("the payload was built anew during the runs");
        return status;
    } finally {
        removeFixtureRoot(own);
    }
}

if (import.meta.main) process.exit(await main());
