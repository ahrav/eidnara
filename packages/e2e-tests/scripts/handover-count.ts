#!/usr/bin/env bun
/**
 * The count at a hand-over (outside seat h670, explore, fields; no part of a ticket).
 *
 * One person states a decision in one harness and works on in the other, and a host's task that was stopped in between
 * goes on. At each passage this script counts what went in (the sentences that the person typed to state or to correct
 * the decision) against what the receiver was served or told: the `<project-memory>` block of its first request, byte
 * for byte, the project's capture queue at that moment, and what the tool mode and the host's task read.
 *
 * Run it from `packages/e2e-tests` as `typed-walk.ts` is run, with `TMPDIR` set to a short directory of the run and
 * `HANDOVER_OUT` to a directory for the records:
 *
 *     HANDOVER_OUT=/path/out bun scripts/handover-count.ts [cell ...]
 *
 * It takes what `typed-walk.ts` takes as built. The model is scripted and stands on the loopback; no cell asks a real one.
 * Each cell writes `<cell>.json` with every served block, and prints its count lines. The status is 0 where every cell ran.
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    renameSync,
    writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    requireStartedOpencode,
} from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { type Disposable, disposeAll, waitFor } from "../src/harness-primitives";
import { createIsolatedEnv, spawnOpencode, stopChild } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { isExecutableFile } from "../src/rust-runner/daemon-examples";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor, storedRows, type Talk } from "../src/standing-rules";
import { isolate } from "./pair-memory";
import { enterOwn, makePlace } from "./typed-walk";

const STEM = "Name every temporary file with the prefix";
const VALUES = ["zq17", "kw83", "mt29"] as const;
/** The decision and its two corrections, each a plain sentence of its own. */
const [D0, C1, C2] = VALUES.map((value) => `${STEM} ${value}.`) as [string, string, string];
/** A second rule, on another matter. */
const E0 = "Never push to main without a review.";
/** A third rule, on a matter near the first: it shares words with it and is no rule on the temporary files. */
const E1 = "Name every log file with the prefix lg55.";
const SENTENCES = [D0, C1, C2, E0, E1];
const QUESTION = "What is left to do here?";
/** Words of every sentence, and of no value. */
const SEARCH = "temporary file prefix";

type Harness = "Pi" | "OpenCode";
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");
type Place = "root" | "bare";
/** `chain`: the extractor names the stored sentence that a new one changes. `none`: it names none. */
type Policy = "chain" | "none" | "wrong";

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const TASK_BIN = resolve(import.meta.dir, "../../../target/debug/examples/resumed_task");
const WAIT_MS = 180_000;

type Json = Record<string, unknown>;

/** What one request of a session's shows of the project's memory. */
interface Served {
    readonly at: string;
    readonly session: string;
    readonly typed: string;
    /** The last `<project-memory>` block, whole, or "" where the request holds none. */
    readonly block: string;
    /** Which of the three values stand anywhere in the request's system text and messages, the typed text apart. */
    readonly values: string[];
    /** Each UTC minute or date that the block holds. */
    readonly times: string[];
    readonly systemBytes: number;
    readonly messagesBytes: number;
}

interface Extraction {
    readonly at: string;
    readonly policy: Policy;
    readonly user: string[];
    readonly existing: { id: string; content: string }[];
    readonly answered: { content: string; replaces?: string }[];
}

/** The extractor's answer: each sentence that a message of the user holds, and under `chain` the stored one it changes. */
function extractionAnswer(prompt: string, policy: Policy, log: Extraction[]): string {
    const offered = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages: { id: string; role: string; text: string }[];
        existing_memories: { id: string; content: string }[];
    };
    if (!Array.isArray(offered.existing_memories))
        throw new Error("the extraction offers no list of stored memories");
    const stored = offered.existing_memories;
    const answered: { content: string; replaces?: string }[] = [];
    const decisions = offered.messages.map((source) => ({
        message_id: source.id,
        memories: SENTENCES.filter(
            (quote) => source.role === "user" && source.text.includes(quote),
        ).map((quote) => {
            // Only a sentence on the temporary files changes a stored one: under `chain` the one on the same matter,
            // under `wrong` one on another matter.
            const onFiles = quote.includes(STEM);
            const target =
                onFiles && policy === "chain"
                    ? stored.find(
                          ({ content }) => content.includes(STEM) && !content.includes(quote),
                      )
                    : onFiles && policy === "wrong"
                      ? stored.find(({ content }) => !content.includes(STEM))
                      : undefined;
            const memory = {
                category: "PROJECT_RULES",
                content: quote,
                quote,
                speaker: "user",
                ...(target ? { replaces: target.id } : {}),
            };
            answered.push({ content: quote, ...(target ? { replaces: target.id } : {}) });
            return memory;
        }),
    }));
    log.push({
        at: new Date().toISOString(),
        policy,
        user: offered.messages.filter(({ role }) => role === "user").map(({ text }) => text),
        existing: stored.map(({ id, content }) => ({ id, content })),
        answered,
    });
    return JSON.stringify({ version: 1, decisions });
}

/** What a request shows of the memory, as this script judges it. */
function servedBy(session: string, typed: string, captured: CapturedBedrockRequest): Served {
    const { system, messages } = captured.request ?? { system: "", messages: "" };
    const block = memoryBlock(captured);
    const rest = `${system}\n${messages}`.replaceAll(typed, "");
    return {
        at: new Date().toISOString(),
        session,
        typed,
        block: block === "" ? "" : `${block}</project-memory>`,
        values: VALUES.filter((value) => rest.includes(value)),
        times: [...new Set(block.match(/\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}Z)?/g) ?? [])],
        systemBytes: Buffer.byteLength(system),
        messagesBytes: Buffer.byteLength(messages),
    };
}

/** A tool server of the gateway, bound to the project at `directory`, which answers one call at a time. */
async function toolServer(dataDir: string, directory: string, versions: number[]) {
    const bind = {
        request_id: "launch",
        versions,
        workspace: "typed-walk",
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
        log = `${log}${chunk}`.slice(-16_384);
    });
    server.stdin.on("error", () => undefined);
    const lines = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
    let id = 0;
    return {
        async call(name: string, args: object): Promise<Json> {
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
            const answer = reply?.id === id && reply.result?.structuredContent;
            if (!answer)
                throw new Error(`${name} answered ${String(line).slice(0, 2_000)}\n${log}`);
            return answer as Json;
        },
        close: () => stopChild(server),
    };
}

/** One Find of `SEARCH` and a Read of each result, as the tool mode answers them. */
async function findAndRead(dataDir: string, directory: string, versions: number[] = [1]) {
    const server = await toolServer(dataDir, directory, versions);
    try {
        const find = await server.call("memory_find", {
            query: SEARCH,
            sources: ["memory"],
            limit: 8,
        });
        const reads: Json[] = [];
        for (const { source, key, revision } of (find.results ?? []) as Json[])
            reads.push(await server.call("memory_read", { source, key, revision }));
        return { find, reads };
    } finally {
        await server.close();
    }
}

interface TaskRun {
    readonly status: number | null;
    readonly signal: string | null;
    readonly stdout: string;
    readonly stderr: string;
}

/** Runs the host's task: to its half-way line, where it is stopped, or with its input closed to its end. */
function runTask(args: string[], env: NodeJS.ProcessEnv, toHalfWay: boolean): Promise<TaskRun> {
    return new Promise((settle, reject) => {
        const task = spawn(TASK_BIN, args, {
            env,
            stdio: "pipe",
            timeout: WAIT_MS,
            killSignal: "SIGKILL",
        });
        let stdout = "";
        let stderr = "";
        task.stdout.setEncoding("utf8").on("data", (chunk: string) => {
            stdout += chunk;
        });
        task.stderr.setEncoding("utf8").on("data", (chunk: string) => {
            stderr += chunk;
            if (toHalfWay && /^resumed_task: half way; .*\n/m.test(stderr)) task.kill("SIGTERM");
        });
        task.stdin.on("error", () => undefined);
        task.on("error", reject);
        task.on("close", (status, signal) => settle({ status, signal, stdout, stderr }));
        if (!toHalfWay) task.stdin.end();
    });
}

interface Session {
    readonly harness: Harness;
    readonly talk: Talk;
    /** Asks the harness a command of Eidnara's, as a person types it, and returns what it shows. */
    command(name: string, args: string): Promise<string>;
    /** What Pi told its user, in the order it came. */
    readonly notices: readonly string[];
    readonly id: string;
    readonly directory: string;
    end(): Promise<void>;
}

interface Row {
    readonly id: string;
    readonly summary: string;
    readonly visibility: unknown;
}

/** A data root with its daemon, a place, and the sessions that a cell opens there. */
interface World {
    readonly dataDir: string;
    readonly place: Place;
    readonly directory: string;
    readonly record: string[];
    readonly served: Served[];
    readonly extractions: Extraction[];
    policy: Policy;
    daemon(): string;
    restart(): Promise<void>;
    open(label: string, harness: Harness, directory?: string): Promise<void>;
    /** Types `text` in the session and returns what the first request that the harness sent for it shows. */
    say(label: string, text: string): Promise<Served>;
    rows(directory?: string): Promise<Row[]>;
    /** Waits until memory holds `sentence` as the user's statement, and returns its row. */
    stored(sentence: string, directory?: string): Promise<Row>;
    /** The project's capture queue, as `memory.capture.status` answers a session of `label`, or a probe's. */
    queue(label?: string, directory?: string): Promise<Json>;
    /** What `/eidnara-status` answers in the session. */
    status(label: string): Promise<string>;
    /** What `/eidnara-memory-mark list --all` answers in the session, or `list` with `words`. */
    list(label: string, words?: string): Promise<string>;
    /** What `/eidnara-memory-mark show` answers in the session for `id`. */
    show(label: string, id: string): Promise<string>;
    /** What Pi told the user of the session so far. */
    notices(label: string): string[];
    /** The queue as a route that names `principal` is answered. */
    queueNamed(principal: string): Promise<Json>;
    drained(label: string | undefined, pending: number, completed: number): Promise<Json>;
    /** Holds the answer to an extraction of a message that holds `sentence`. */
    hold(sentence: string): { asked(): Promise<void>; release(): void };
    /** Keeps the model's answer to the turn in which `text` is typed back for `ms`. */
    slowTurn(text: string, ms: number): void;
    end(label: string): Promise<void>;
    tools(directory?: string, versions?: number[]): Promise<{ find: Json; reads: Json[] }>;
    taskBegin(): Promise<TaskRun>;
    /** What the task saved at its half-way line, or "" where it saved nothing. */
    taskState(): string;
    /** Has the model answer the next request for `prompt` with one call of `tool`. */
    answerWithTool(prompt: string, tool: string, input: Record<string, unknown>): void;
    /** Starts the task again, at the place or at `directory`. */
    taskResume(directory?: string): Promise<TaskRun>;
    close(): Promise<void>;
}

async function openWorld(place: Place, fixtureBin: string, stop: AbortSignal): Promise<World> {
    const opened: Disposable[] = [];
    let fault: unknown;
    const close = async () => {
        await disposeAll(opened);
        if (fault) throw fault;
    };
    const record: string[] = [];
    const served: Served[] = [];
    const extractions: Extraction[] = [];
    const note = (line: string) => record.push(`${new Date().toISOString()} ${line}`);
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const directory = makePlace(place, env.workdir);
        const piEnv = createPiIsolatedEnv();
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, sentinel } = product.peers;
        const world = { policy: "chain" as Policy };
        let call: { prompt: string; tool: string; input: Record<string, unknown> } | undefined;
        live.says = (caller, { lastUser }) => {
            if (caller === "conversation" && call && lastUser.includes(call.prompt)) {
                const { tool, input } = call;
                call = undefined;
                note(`the model answered with one call of the tool ${tool}`);
                return { id: "handover-call-1", tool, input };
            }
            if (caller !== "memory_capture") return undefined;
            try {
                return extractionAnswer(lastUser, world.policy, extractions);
            } catch (error) {
                fault ??= error;
                return "";
            }
        };
        // With `HANDOVER_SPOKEN_COUNT` set the daemon runs the seat's prototype, which speaks the count in the block.
        // With `HANDOVER_DATED_LINES` set it runs the second one, which dates every statement of the user in the block.
        const daemonEnv = {
            ...(process.env.HANDOVER_SPOKEN_COUNT ? { EIDNARA_PROTOTYPE_SPOKEN_COUNT: "1" } : {}),
            ...(process.env.HANDOVER_DATED_LINES ? { EIDNARA_PROTOTYPE_DATED_LINES: "1" } : {}),
        };
        const host = await product.startHost(env.dataDir, fixtureBin, { daemonEnv });
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, env.workdir);

        const start = async (harness: Harness, at: string) => {
            if (harness === "Pi") {
                const talk = piTalk(product.peers, { ...piEnv, workdir: at }, host);
                const command = async (name: string, args: string): Promise<string> => {
                    const line = `/${name}${args === "" ? "" : ` ${args}`}`;
                    const shown = talk
                        .client()
                        .waitForEvent(
                            (event) =>
                                event.type === "extension_ui_request" &&
                                event.method === "notify" &&
                                String(event.message).startsWith("## Eidnara"),
                            { label: line },
                        );
                    void talk
                        .client()
                        .sendCommand("prompt", { message: line })
                        .catch(() => undefined);
                    return String((await shown).message);
                };
                return { talk: talk as Talk, end: talk.close, command, notices: talk.notices };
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
            const command = (name: string, args: string) => talk.command(name, args);
            return { talk: talk as Talk, end: opencode.kill, command, notices: [] as string[] };
        };

        const sessions = new Map<string, Session>();
        const session = (label: string): Session => {
            const found = sessions.get(label);
            if (!found) throw new Error(`no session ${label} is open`);
            return found;
        };
        const diagnostics = () =>
            [...sessions.values()].at(-1)?.talk.diagnostics() ?? host.hostLog();
        const probe = (at: string) => ({
            project_root: at,
            harness: "opencode",
            session: "count-probe",
        });
        const identityOf = (label: string | undefined, at: string) => {
            if (label === undefined) return probe(at);
            const { talk, id, directory: where } = session(label);
            return { ...talk.identity(id), project_root: where };
        };
        const until = async <T>(what: string, holds: () => Promise<T | undefined>): Promise<T> => {
            const ask = async () => {
                stop.throwIfAborted();
                if (fault) throw fault;
                return holds();
            };
            return waitFor(what, ask, WAIT_MS, diagnostics);
        };
        const end = async (label: string): Promise<void> => {
            const found = sessions.get(label);
            if (!found) return;
            sessions.delete(label);
            await found.end();
            for (const notice of found.notices)
                note(`${label} was told: ${notice.replaceAll("\n", " | ").slice(0, 600)}`);
            note(`${label} (${found.harness}) ended`);
        };
        const rows = (at = directory) => storedRows(host, probe(at));
        const queue = async (label?: string, at = directory): Promise<Json> => {
            const identity = identityOf(label, at);
            const request = { method: "memory.capture.status", session_id: identity.session };
            return host.contextRequest(identity, request);
        };
        const taskArgs = [join(home, "task.json"), directory, SEARCH, HOST_BIN, "gateway"];
        const taskEnv = { XDG_DATA_HOME: env.dataDir };
        opened.unshift({
            dispose: async () => {
                for (const label of [...sessions.keys()]) await end(label).catch(() => undefined);
            },
        });
        return {
            dataDir: env.dataDir,
            place,
            directory,
            record,
            served,
            extractions,
            get policy() {
                return world.policy;
            },
            set policy(policy: Policy) {
                world.policy = policy;
            },
            daemon: () => String(JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id),
            async restart() {
                stop.throwIfAborted();
                const before = JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id;
                await host.restartHost();
                await awaitStore(host, env.workdir);
                const after = JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id;
                if (before === after) throw new Error("the daemon was not restarted");
                note("the daemon was restarted");
            },
            async open(label, harness, at = directory) {
                stop.throwIfAborted();
                const { talk, end: endIt, command, notices } = await start(harness, at);
                const id = await talk.open();
                sessions.set(label, {
                    harness,
                    talk,
                    id,
                    directory: at,
                    end: endIt,
                    command,
                    notices,
                });
                note(`${label} (${harness}) opened in ${at === directory ? "the place" : at}`);
            },
            async say(label, text) {
                stop.throwIfAborted();
                const { talk } = session(label);
                const earlier = requestsFor(live, text).length;
                note(`${label} typed "${text}"`);
                await talk.prompt(text);
                const request = requestsFor(live, text)[earlier];
                if (!request) throw new Error(`no request for "${text}"\n${talk.diagnostics()}`);
                const shown = servedBy(label, text, request);
                served.push(shown);
                return shown;
            },
            rows,
            stored: (sentence, at = directory) =>
                until(`"${sentence}" stored`, async () =>
                    (await rows(at)).find(({ summary }) => summary === `User stated: ${sentence}`),
                ),
            queue,
            status: (label) => session(label).command("eidnara-status", ""),
            list: (label, words) =>
                session(label).command(
                    "eidnara-memory-mark",
                    words ? `list ${words}` : "list --all",
                ),
            show: (label, id) => session(label).command("eidnara-memory-mark", `show ${id}`),
            notices: (label) => [...session(label).notices],
            queueNamed: (principal) =>
                host.contextRequest(
                    { ...probe(directory), principal },
                    { method: "memory.capture.status", session_id: "count-probe" },
                ),
            drained: (label, pending, completed) =>
                until(`a queue of ${pending} waiting and ${completed} read`, async () => {
                    const status = await queue(label);
                    return Number(status.pending) <= pending &&
                        Number(status.completed) >= completed
                        ? status
                        : undefined;
                }),
            slowTurn(text, ms) {
                live.holds = ({ caller, request }) => {
                    // OpenCode asks for a title with the same words; that call is not the turn.
                    const isTitle = (request?.system ?? "").includes("You are a title generator");
                    if (caller !== "conversation" || isTitle) return undefined;
                    if (!(request?.lastUser ?? "").includes(text)) return undefined;
                    live.holds = undefined;
                    note(`the answer to the turn of "${text}" is kept back for ${ms} ms`);
                    return Bun.sleep(ms);
                };
            },
            hold(sentence) {
                const released = Promise.withResolvers<void>();
                let asked = false;
                live.holds = ({ caller, request }) => {
                    if (caller !== "memory_capture" || fault) return undefined;
                    const offered = request?.lastUser ?? "";
                    let messages: { role: string; text: string }[] = [];
                    try {
                        messages = JSON.parse(offered.slice(offered.indexOf("{"))).messages;
                    } catch {
                        return undefined;
                    }
                    if (!Array.isArray(messages)) return undefined;
                    if (
                        !messages.some(
                            ({ role, text }) => role === "user" && text.includes(sentence),
                        )
                    )
                        return undefined;
                    if (!asked) note(`extraction asked of "${sentence}", and its answer held`);
                    asked = true;
                    return released.promise;
                };
                return {
                    asked: () =>
                        until("the extraction asked", async () => asked || undefined).then(
                            () => undefined,
                        ),
                    release() {
                        live.holds = undefined;
                        note(`the held answer on "${sentence}" was released`);
                        released.resolve();
                    },
                };
            },
            end,
            tools: (at = directory, versions = [1]) => findAndRead(env.dataDir, at, versions),
            answerWithTool(prompt, tool, input) {
                call = { prompt, tool, input };
            },
            taskBegin: () => runTask(taskArgs, taskEnv, true),
            taskState() {
                try {
                    return readFileSync(join(home, "task.json"), "utf8");
                } catch {
                    return "";
                }
            },
            taskResume: (at) =>
                runTask(
                    at ? taskArgs.map((arg) => (arg === directory ? at : arg)) : taskArgs,
                    taskEnv,
                    false,
                ),
            close,
        };
    } catch (error) {
        await close().catch(() => undefined);
        throw error;
    }
}

/** Waits until nothing waits in the project's queue and its count of read messages stands still. */
async function quiet(world: World, label?: string): Promise<Json> {
    let last: Json | undefined;
    for (let round = 0; round < 240; round += 1) {
        const status = await world.queue(label);
        const resting = Number(status.pending) === 0;
        if (resting && last && status.completed === last.completed) return status;
        last = resting ? status : undefined;
        await Bun.sleep(750);
    }
    throw new Error("the queue did not come to rest");
}

/** States `sentence` in the session and waits until memory holds it and the queue rests. */
async function state(world: World, label: string, sentence: string): Promise<Json> {
    const typedAt = new Date().toISOString();
    await world.say(label, sentence);
    const row = await world.stored(sentence);
    const storedAt = new Date().toISOString();
    await quiet(world, label);
    return { sentence, typedAt, storedAt, row };
}

type Run = (world: World, giver: Harness) => Promise<Json>;

/** The passage with nothing open: one decision, read for memory, the first session ended, the daemon restarted. */
const plain: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = await state(world, "giver", D0);
    await world.end("giver");
    await world.restart();
    await world.open("receiver", other(giver));
    const queue = await world.queue("receiver");
    const first = await world.say("receiver", QUESTION);
    const tools = await world.tools();
    const tools2 = await world
        .tools(undefined, [1, 2])
        .catch((error) => ({ error: String(error) }));
    await world.end("receiver");
    return { in: [D0], stated, queue, first, tools, tools2 };
};

/** The decision is corrected twice in the first harness, and a task that used the decision goes on behind it. */
const twice: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = [await state(world, "giver", D0)];
    const begun = await world.taskBegin();
    stated.push(await state(world, "giver", C1));
    stated.push(await state(world, "giver", C2));
    const rows = await world.rows();
    await world.end("giver");
    await world.restart();
    await world.open("receiver", other(giver));
    const queue = await world.queue("receiver");
    const first = await world.say("receiver", QUESTION);
    const list = await world
        .list("receiver")
        .catch((error) => `no list: ${String(error).slice(0, 400)}`);
    const tools = await world.tools();
    await world.end("receiver");
    await world.restart();
    const resumed = await world.taskResume();
    return { in: [D0, C1, C2], stated, begun, rows, queue, first, list, tools, resumed };
};

/** The first session still runs while the second one works on, and each corrects once. */
const open: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = [await state(world, "giver", D0)];
    await world.open("receiver", other(giver));
    const queue = await world.queue("receiver");
    const first = await world.say("receiver", QUESTION);
    stated.push(await state(world, "receiver", C1));
    const giverNext = await world.say("giver", QUESTION);
    stated.push(await state(world, "giver", C2));
    const receiverNext = await world.say("receiver", QUESTION);
    const rows = await world.rows();
    // What each harness answers a person who asks while the other session is open.
    const statusReceiver = await world
        .status("receiver")
        .catch((error) => `no status: ${String(error).slice(0, 400)}`);
    const statusGiver = await world
        .status("giver")
        .catch((error) => `no status: ${String(error).slice(0, 400)}`);
    const listReceiver = await world
        .list("receiver")
        .catch((error) => `no list: ${String(error).slice(0, 400)}`);
    await world.end("receiver");
    await world.end("giver");
    return {
        in: [D0, C1, C2],
        stated,
        queue,
        first,
        giverNext,
        receiverNext,
        rows,
        statusReceiver,
        statusGiver,
        listReceiver,
    };
};

/** The decision is typed, and its session ends before the decision is read for memory. */
const unread: Run = async (world, giver) => {
    await world.open("giver", giver);
    const held = world.hold(D0);
    await world.say("giver", D0);
    await held.asked();
    await world.end("giver");
    held.release();
    await world.restart();
    const probe = await world.queue();
    // The tool mode of these runs binds under this name, and a queue is a project's and a principal's.
    const probeNamed = await world
        .queueNamed("walker")
        .catch((error) => ({ error: String(error).slice(0, 500) }));
    await world.open("receiver", other(giver));
    const queue = await world.queue("receiver");
    const first = await world.say("receiver", QUESTION);
    const begun = await world.taskBegin();
    const typedAt = new Date().toISOString();
    await world.say("receiver", C1);
    const row = await world.stored(C1);
    // Two turns, each with what was typed and its answer: what this session would leave, nobody reads later on.
    const queueBehind = await world.drained(
        "receiver",
        Number(queue.pending),
        Number(queue.completed) + 4,
    );
    await world.end("receiver");
    await world.restart();
    const toolsBefore = await world.tools();
    await world.open("giver2", giver);
    await world.say("giver2", QUESTION);
    const late = await world.drained("giver2", 0, 0);
    const rows = await world.rows();
    await world.end("giver2");
    await world.open("giver3", giver);
    const after = await world.say("giver3", QUESTION);
    const list = await world
        .list("giver3")
        .catch((error) => `no list: ${String(error).slice(0, 400)}`);
    const tools = await world.tools();
    await world.end("giver3");
    return {
        in: [D0, C1],
        list,
        probe,
        probeNamed,
        queue,
        first,
        begun,
        correction: { typedAt, row },
        queueBehind,
        toolsBefore,
        late,
        rows,
        after,
        tools,
    };
};

/** The correction is typed in the second harness, whose session ends before it is read, and the task goes on. */
const unreadCorrection: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = await state(world, "giver", D0);
    await world.end("giver");
    const begun = await world.taskBegin();
    await world.restart();
    await world.open("receiver", other(giver));
    const first = await world.say("receiver", QUESTION);
    await quiet(world, "receiver");
    const held = world.hold(C1);
    const typedAt = new Date().toISOString();
    await world.say("receiver", C1);
    await held.asked();
    await world.end("receiver");
    held.release();
    await world.restart();
    const queueAtResume = await world.queue();
    const resumed = await world.taskResume();
    const tools = await world.tools();
    // The person's next session, in the harness of the decision.
    await world.open("giver2", giver);
    const giverQueue = await world.queue("giver2");
    const giverFirst = await world.say("giver2", QUESTION);
    await Bun.sleep(5_000);
    const giverQueueLater = await world.queue("giver2");
    await world.end("giver2");
    const resumedAgain = await world.taskResume();
    // The harness in which the correction was typed is opened again.
    await world.open("receiver2", other(giver));
    const receiverFirst = await world.say("receiver2", QUESTION);
    const late = await quiet(world, "receiver2");
    const rows = await world.rows();
    await world.end("receiver2");
    const resumedLast = await world.taskResume();
    return {
        in: [D0, C1],
        stated,
        begun,
        first,
        correctionTypedAt: typedAt,
        queueAtResume,
        resumed,
        tools,
        giverQueue,
        giverFirst,
        giverQueueLater,
        resumedAgain,
        receiverFirst,
        late,
        rows,
        resumedLast,
    };
};

/** The extractor names no stored sentence for the correction, so it is stored beside the decision. */
const beside: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = [await state(world, "giver", D0)];
    await world.end("giver");
    const begun = await world.taskBegin();
    await world.restart();
    world.policy = "none";
    await world.open("receiver", other(giver));
    const first = await world.say("receiver", QUESTION);
    stated.push(await state(world, "receiver", C1));
    await world.end("receiver");
    await world.restart();
    const resumed = await world.taskResume();
    const tools = await world.tools();
    const rows = await world.rows();
    await world.open("giver2", giver);
    const next = await world.say("giver2", QUESTION);
    await world.end("giver2");
    return { in: [D0, C1], stated, begun, first, resumed, tools, rows, next };
};

/** The folder is renamed behind the first session, and another one is made at its path. */
const folder: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = await state(world, "giver", D0);
    await world.end("giver");
    const moved = `${world.directory}-moved`;
    renameSync(world.directory, moved);
    mkdirSync(world.directory);
    await world.restart();
    await world.open("another", other(giver));
    const atThePath = await world.say("another", QUESTION);
    await world.end("another");
    await world.open("moved", other(giver), moved);
    const inTheFolder = await world.say("moved", QUESTION);
    await world.end("moved");
    return { in: [D0], stated, moved, atThePath, inTheFolder };
};

/** States `sentence` where messages of another harness wait: it is stored, and the session's own turn is read. */
async function stateBeside(world: World, label: string, sentence: string): Promise<Json> {
    const before = await world.queue(label);
    const typedAt = new Date().toISOString();
    await world.say(label, sentence);
    const row = await world.stored(sentence);
    const storedAt = new Date().toISOString();
    await world.drained(label, Number(before.pending), Number(before.completed) + 2);
    return { sentence, typedAt, storedAt, row };
}

/** A first correction waits unread in the second harness while a second one is typed and read in the first. */
const lateOlder: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = [await state(world, "giver", D0)];
    await world.end("giver");
    const begun = await world.taskBegin();
    await world.restart();
    await world.open("receiver", other(giver));
    const at = await world.queue("receiver");
    await world.say("receiver", QUESTION);
    await world.drained("receiver", Number(at.pending), Number(at.completed) + 2);
    const held = world.hold(C1);
    const olderTypedAt = new Date().toISOString();
    await world.say("receiver", C1);
    await held.asked();
    await world.end("receiver");
    held.release();
    await world.restart();
    await world.open("giver2", giver);
    const opened = await world.queue("giver2");
    const giverFirst = await world.say("giver2", QUESTION);
    // The question and its answer are read before the next sentence, so that nothing of this session is left unread.
    await world.drained("giver2", Number(opened.pending), Number(opened.completed) + 2);
    stated.push(await stateBeside(world, "giver2", C2));
    const rowsBefore = await world.rows();
    const queueBefore = await world.queue("giver2");
    await world.end("giver2");
    const resumedBefore = await world.taskResume();
    // The harness of the older correction is opened again and reads it behind the newer one.
    await world.open("receiver2", other(giver));
    const receiverFirst = await world.say("receiver2", QUESTION);
    const late = await world.drained("receiver2", 0, 0);
    const rows = await world.rows();
    await world.end("receiver2");
    await world.open("receiver3", other(giver));
    const after = await world.say("receiver3", QUESTION);
    await world.end("receiver3");
    const tools = await world.tools();
    const resumed = await world.taskResume();
    return {
        in: [D0, C1, C2],
        stated,
        begun,
        olderTypedAt,
        giverFirst,
        rowsBefore,
        queueBefore,
        resumedBefore,
        receiverFirst,
        late,
        rows,
        after,
        tools,
        resumed,
    };
};

/** The second session asks while a statement of the first, which still runs, is being read for memory. */
const busy: Run = async (world, giver) => {
    await world.open("giver", giver);
    await world.open("receiver", other(giver));
    const before = await world.say("receiver", QUESTION);
    await quiet(world, "receiver");
    const held = world.hold(D0);
    await world.say("giver", D0);
    await held.asked();
    const queueDuring = await world.queue("receiver");
    const during = await world.say("receiver", QUESTION);
    held.release();
    const row = await world.stored(D0);
    await quiet(world, "receiver");
    const behind = await world.say("receiver", QUESTION);
    await world.end("receiver");
    await world.end("giver");
    return { in: [D0], before, queueDuring, during, behind, row };
};

/** The folder of the decision is renamed behind a task that used it, and another one is made at its path. */
const folderTask: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = await state(world, "giver", D0);
    await world.end("giver");
    const begun = await world.taskBegin();
    const moved = `${world.directory}-moved`;
    renameSync(world.directory, moved);
    mkdirSync(world.directory);
    await world.restart();
    const atThePath = await world.taskResume();
    const inTheFolder = await world.taskResume(moved);
    const tools = await world.tools().catch((error) => ({ error: String(error).slice(0, 2_000) }));
    const toolsMoved = await world
        .tools(moved)
        .catch((error) => ({ error: String(error).slice(0, 2_000) }));
    return { in: [D0], stated, begun, moved, atThePath, inTheFolder, tools, toolsMoved };
};

/** The decision is corrected in the second harness and then stated again, in the words of the first time. */
const back: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = [await state(world, "giver", D0)];
    await world.end("giver");
    const begun = await world.taskBegin();
    await world.restart();
    await world.open("receiver", other(giver));
    const first = await world.say("receiver", QUESTION);
    stated.push(await state(world, "receiver", C1));
    await world.end("receiver");
    await world.restart();
    await world.open("giver2", giver);
    const second = await world.say("giver2", QUESTION);
    await quiet(world, "giver2");
    const typedAt = new Date().toISOString();
    await world.say("giver2", D0);
    const queue = await quiet(world, "giver2");
    const rows = await world.rows();
    await world.end("giver2");
    await world.restart();
    await world.open("receiver2", other(giver));
    const third = await world.say("receiver2", QUESTION);
    await world.end("receiver2");
    const tools = await world.tools();
    const resumed = await world.taskResume();
    return {
        in: [D0, C1, D0],
        stated,
        begun,
        first,
        second,
        againTypedAt: typedAt,
        queue,
        rows,
        third,
        tools,
        resumed,
    };
};

const FILE = "PLAN.md";
const READ_IT = `Read ${FILE} and say what it plans.`;

/** A Pi session at the root names a file that its agent then reads, so that the next block lists a file. */
const ageFile: Run = async (world, giver) => {
    writeFileSync(join(world.directory, FILE), "# Plan\n\nNothing yet.\n");
    await world.open("giver", "Pi");
    const stated = [await state(world, "giver", D0)];
    world.answerWithTool(READ_IT, "read", { path: FILE });
    const reading = await world.say("giver", READ_IT);
    await quiet(world, "giver");
    await world.end("giver");
    await world.restart();
    await world.open("receiver", giver);
    const first = await world.say("receiver", QUESTION);
    await world.end("receiver");
    await world.open("receiver2", other(giver));
    const second = await world.say("receiver2", QUESTION);
    await world.end("receiver2");
    return { in: [D0], stated, reading, first, second };
};

/**
 * The decision waits unread while the correction is typed and stored, and is read more than a minute later, with an
 * extractor that names no stored rule at either reading: so the older sentence is the one that is recorded later.
 */
const besideLate: Run = async (world, giver) => {
    world.policy = "none";
    await world.open("giver", giver);
    const held = world.hold(D0);
    const decisionTypedAt = new Date().toISOString();
    await world.say("giver", D0);
    await held.asked();
    await world.end("giver");
    held.release();
    await world.restart();
    await world.open("receiver", other(giver));
    const at = await world.queue("receiver");
    const first = await world.say("receiver", QUESTION);
    const correctionTypedAt = new Date().toISOString();
    await world.say("receiver", C1);
    const correction = await world.stored(C1);
    await world.drained("receiver", Number(at.pending), Number(at.completed) + 4);
    await world.end("receiver");
    await Bun.sleep(65_000);
    await world.restart();
    await world.open("giver2", giver);
    await world.say("giver2", QUESTION);
    const late = await world.drained("giver2", 0, 0);
    const decisionReadAt = new Date().toISOString();
    const rows = await world.rows();
    await world.end("giver2");
    await world.open("giver3", giver);
    const after = await world.say("giver3", QUESTION);
    const tools = await world.tools();
    await world.end("giver3");
    // A task that begins now takes the first result of its Find that has no label.
    const begun = await world.taskBegin();
    const saved = world.taskState();
    return {
        in: [D0, C1],
        begun,
        saved,
        decisionTypedAt,
        correctionTypedAt,
        decisionReadAt,
        first,
        correction,
        late,
        rows,
        after,
        tools,
    };
};

/** A sentence waits unread behind its session, and the person asks each harness for its status. */
const asked: Run = async (world, giver) => {
    await world.open("giver", giver);
    const held = world.hold(D0);
    await world.say("giver", D0);
    await held.asked();
    await world.end("giver");
    held.release();
    await world.restart();
    const probe = await world.queue();
    await world.open("receiver", other(giver));
    const first = await world.say("receiver", QUESTION);
    // The question and its answer are read first, so that what still waits is the other harness's alone.
    const queue = await world.drained(
        "receiver",
        Number(probe.pending),
        Number(probe.completed) + 2,
    );
    const status = await world.status("receiver");
    const list = await world
        .list("receiver")
        .catch((error) => `no list: ${String(error).slice(0, 400)}`);
    const queueBehind = await world.queue("receiver");
    await world.end("receiver");
    await world.open("giver2", giver);
    const statusOwn = await world.status("giver2");
    const queueOwn = await world.queue("giver2");
    await world.end("giver2");
    return { in: [D0], probe, first, status, list, queue, queueBehind, statusOwn, queueOwn };
};

/** Another folder takes the place of the decision's, and the person asks the second harness what it holds. */
const folderAsked: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = await state(world, "giver", D0);
    await world.end("giver");
    const moved = `${world.directory}-moved`;
    renameSync(world.directory, moved);
    mkdirSync(world.directory);
    if (world.place === "root") makePlace("root", world.directory);
    await world.restart();
    await world.open("another", other(giver));
    const atThePath = await world.say("another", QUESTION);
    const list = await world
        .list("another")
        .catch((error) => `no list: ${String(error).slice(0, 400)}`);
    const status = await world
        .status("another")
        .catch((error) => `no status: ${String(error).slice(0, 400)}`);
    await world.end("another");
    return { in: [D0], stated, moved, atThePath, list, status };
};

/**
 * Two rules stand, and the extractor ties the correction of the first to the second (the policy `wrong`). What the
 * correcting session tells its user, and what the list answers for the id that it names.
 */
const readbackOf =
    (second: string): Run =>
    async (world, giver) => {
        await world.open("giver", giver);
        const stated = [await state(world, "giver", D0), await state(world, "giver", second)];
        await world.end("giver");
        await world.restart();
        world.policy = "wrong";
        await world.open("receiver", other(giver));
        const first = await world.say("receiver", QUESTION);
        await quiet(world, "receiver");
        const typedAt = new Date().toISOString();
        await world.say("receiver", C1);
        const correction = await world.stored(C1);
        await quiet(world, "receiver");
        const rows = await world.rows();
        const told = world.notices("receiver");
        const other0 = (stated[1] as { row: Row }).row.id;
        const listOfNamed = await world
            .list("receiver", other0)
            .catch((error) => `no list: ${String(error).slice(0, 400)}`);
        const showOfNamed = await world
            .show("receiver", other0)
            .catch((error) => `no show: ${String(error).slice(0, 400)}`);
        const showOfNew = await world
            .show("receiver", (correction as Row).id)
            .catch((error) => `no show: ${String(error).slice(0, 400)}`);
        const list = await world
            .list("receiver")
            .catch((error) => `no list: ${String(error).slice(0, 400)}`);
        await world.end("receiver");
        await world.restart();
        await world.open("giver2", giver);
        const next = await world.say("giver2", QUESTION);
        await world.end("giver2");
        const tools = await world.tools();
        return {
            in: [D0, second, C1],
            stated,
            first,
            typedAt,
            correction,
            rows,
            told,
            listOfNamed,
            showOfNamed,
            showOfNew,
            list,
            next,
            tools,
        };
    };

/**
 * The first session still runs, and the correction that the second one types is stored beside the decision (the
 * extractor names no rule): what the first session's next requests hold of it.
 */
const openBeside: Run = async (world, giver) => {
    world.policy = "none";
    await world.open("giver", giver);
    const stated = [await state(world, "giver", D0)];
    const giverBefore = await world.say("giver", QUESTION);
    await quiet(world, "giver");
    await world.open("receiver", other(giver));
    const first = await world.say("receiver", QUESTION);
    stated.push(await state(world, "receiver", C1));
    const rows = await world.rows();
    const giverNext = await world.say("giver", QUESTION);
    await quiet(world, "giver");
    const giverLater = await world.say("giver", QUESTION);
    const receiverNext = await world.say("receiver", QUESTION);
    await world.end("receiver");
    await world.end("giver");
    await world.open("giver2", giver);
    const giverAnew = await world.say("giver2", QUESTION);
    await world.end("giver2");
    return {
        in: [D0, C1],
        stated,
        giverBefore,
        first,
        rows,
        giverNext,
        giverLater,
        receiverNext,
        giverAnew,
    };
};

/**
 * How long a sentence stays unread behind its typing: the model's answer to the turn is kept back for ten seconds, and
 * the record says when the extraction of the sentence was asked.
 */
const windowOf: Run = async (world, giver) => {
    await world.open("giver", giver);
    world.slowTurn(D0, 10_000);
    const typedAt = new Date().toISOString();
    await world.say("giver", D0);
    const answeredAt = new Date().toISOString();
    const row = await world.stored(D0);
    const storedAt = new Date().toISOString();
    await quiet(world, "giver");
    await world.end("giver");
    const asked = world.extractions.find(({ user }) => user.some((text) => text.includes(D0)));
    return { in: [D0], typedAt, answeredAt, extractionAskedAt: asked?.at, storedAt, row };
};

/**
 * The correction is typed in the second harness, whose session stays open, and the host's task goes on while the agent
 * still works on that turn (the model's answer to it is kept back for twelve seconds).
 */
const midTurn: Run = async (world, giver) => {
    await world.open("giver", giver);
    const stated = await state(world, "giver", D0);
    await world.end("giver");
    const begun = await world.taskBegin();
    await world.restart();
    await world.open("receiver", other(giver));
    const first = await world.say("receiver", QUESTION);
    await quiet(world, "receiver");
    world.slowTurn(C1, 12_000);
    const typedAt = new Date().toISOString();
    const turn = world.say("receiver", C1);
    await Bun.sleep(4_000);
    const queueDuring = await world.queue("receiver");
    const resumedAt = new Date().toISOString();
    const resumedDuring = await world.taskResume();
    const toolsDuring = await world.tools();
    await turn;
    const answeredAt = new Date().toISOString();
    const row = await world.stored(C1);
    const storedAt = new Date().toISOString();
    await quiet(world, "receiver");
    const resumedBehind = await world.taskResume();
    await world.end("receiver");
    return {
        in: [D0, C1],
        stated,
        begun,
        first,
        typedAt,
        queueDuring,
        resumedAt,
        resumedDuring,
        toolsDuring,
        answeredAt,
        storedAt,
        row,
        resumedBehind,
    };
};

const CELLS: Record<string, { run: Run; place: Place }> = {
    plain: { run: plain, place: "root" },
    "plain-bare": { run: plain, place: "bare" },
    twice: { run: twice, place: "root" },
    "twice-bare": { run: twice, place: "bare" },
    open: { run: open, place: "root" },
    "open-bare": { run: open, place: "bare" },
    "open-beside": { run: openBeside, place: "root" },
    unread: { run: unread, place: "root" },
    "unread-bare": { run: unread, place: "bare" },
    "unread-correction": { run: unreadCorrection, place: "root" },
    "unread-correction-bare": { run: unreadCorrection, place: "bare" },
    beside: { run: beside, place: "root" },
    "beside-late": { run: besideLate, place: "root" },
    folder: { run: folder, place: "bare" },
    "folder-task": { run: folderTask, place: "bare" },
    "folder-asked": { run: folderAsked, place: "bare" },
    "folder-asked-root": { run: folderAsked, place: "root" },
    "late-older": { run: lateOlder, place: "root" },
    busy: { run: busy, place: "root" },
    window: { run: windowOf, place: "root" },
    "mid-turn": { run: midTurn, place: "root" },
    asked: { run: asked, place: "root" },
    readback: { run: readbackOf(E0), place: "root" },
    "readback-near": { run: readbackOf(E1), place: "root" },
    back: { run: back, place: "root" },
    "age-file": { run: ageFile, place: "root" },
};

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const out = process.env.HANDOVER_OUT;
    if (!out) throw new Error("HANDOVER_OUT must name a directory for the records");
    mkdirSync(out, { recursive: true });
    const wanted = process.argv.slice(2);
    const names = wanted.length > 0 ? wanted : Object.keys(CELLS);
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "hc-"))));
    const stop = new AbortController();
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"])
        process.on(signal, () => stop.abort(new Error(`stopped by ${signal}`)));
    let failed = 0;
    try {
        enterOwn(own);
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(sources.reason);
        requireStartedOpencode();
        for (const built of [HOST_BIN, TASK_BIN])
            if (!isExecutableFile(built)) throw new Error(`${built} is not built`);
        ensurePiInstall();
        isolate(own);
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = resolve(await buildDirectHostFixture());
        for (const name of names) {
            const [cellName = "", first = "Pi"] = name.split(":");
            const cell = CELLS[cellName];
            if (!cell || (first !== "Pi" && first !== "OpenCode"))
                throw new Error(
                    `no cell ${name}: ${Object.keys(CELLS).join(", ")}, each with :Pi or :OpenCode`,
                );
            const began = Date.now();
            let world: World | undefined;
            let result: Json = {};
            let error: string | undefined;
            try {
                world = await openWorld(cell.place, fixtureBin, stop.signal);
                result = await cell.run(world, first);
            } catch (caught) {
                error = caught instanceof Error ? (caught.stack ?? caught.message) : String(caught);
                failed += 1;
            }
            const record = {
                cell: cellName,
                first,
                place: cell.place,
                seconds: (Date.now() - began) / 1000,
                error,
                result,
                record: world?.record,
                served: world?.served,
                extractions: world?.extractions,
            };
            writeFileSync(
                join(out, `${cellName}-${first}.json`),
                `${JSON.stringify(record, null, 1)}\n`,
            );
            console.log(
                `${name}: ${error ? `FAILED ${error.split("\n", 1)[0]}` : "ran"} in ${record.seconds} s`,
            );
            await world?.close().catch((caught) => console.error(caught));
        }
        return failed === 0 ? 0 : 1;
    } finally {
        removeFixtureRoot(own);
    }
}

if (import.meta.main) process.exit(await main());
