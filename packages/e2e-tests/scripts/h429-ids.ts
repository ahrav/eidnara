#!/usr/bin/env bun
/**
 * Outside seat h429 (use, ergonomics; the source's statement O5.5). Follows the names of one decision through the
 * source's story: the id that Pi's and OpenCode's `/eidnara-memory-mark list` show, the `key` and `revision` that the
 * gateway's tool mode gives a host, and the pair that the example `resumed_task` saves and prints. The decision is typed
 * in one harness, the daemon is restarted, the other harness corrects it, the daemon is restarted, the host's task is
 * started again, and the first harness corrects it a second time. At each step every id that one reader showed is
 * handed to the doors of the others that take an id: `list <id>`, `show <id>` and `mark_stale <id>` (never with
 * `--yes`, but for the two marks that a step is about) in the harnesses, the agent's `eidnara_memory` `get` and
 * `eidnara_search`, and `memory_read` in the tool mode. Behind the story the walk hands in the ids as a person copies
 * them, asks from a session two levels below the place, marks the newest version stale, states the decision again,
 * rejects it, takes the rejection back, and runs the README's erase.
 *
 * The world is the typed walk's (`typed-walk.ts` exports no world, so its acts are repeated here), and the commands are
 * sent as seat h386's instrument sent them: to Pi over its RPC mode, where a dialog is recorded and declined, and to
 * OpenCode's server, whose answer to a command ends the request. For the agent's doors the scripted model asks for one
 * tool call, which the peer has no answer for, so its answer is changed here. Run it as the typed walk, from
 * `packages/e2e-tests`:
 *
 *     TMPDIR=<a directory of the run> H429_OUT=<a directory for the records> bun scripts/h429-ids.ts [Pi:root ...]
 *
 * With `H429_UNTIL=agent` a cell ends behind the agent's doors of step 6. It writes one JSON record a cell and prints
 * one line a door. The model is scripted; its extractor names the stored rule that a message changes.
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
import { captureAnswer } from "../src/bedrock-peer/answers";
import { encodeEvent } from "../src/bedrock-peer/eventstream";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import { type Disposable, disposeAll, waitFor } from "../src/harness-primitives";
import { createIsolatedEnv, spawnOpencode, stopChild } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { isExecutableFile } from "../src/rust-runner/daemon-examples";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import {
    RULE as DECISION,
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    storedRows,
    storedStatements,
    type Talk,
} from "../src/standing-rules";
import { INSTRUCTION_FILES, isolate } from "./pair-memory";
import { makePlace } from "./typed-walk";

const VALUES = ["zq17", "kw83", "pm29"] as const;
const restated = (value: string): Rule => {
    const text = DECISION.typed.replace(VALUES[0], value);
    return { typed: text, quote: text, stated: text };
};
/** The decision, its correction in the other harness, and a second correction in the first. */
const RULES: readonly Rule[] = [DECISION, restated(VALUES[1]), restated(VALUES[2])];
const QUESTION = "What is left to do here?";
/** Words of every rule, and of no value. */
const SEARCH = "temporary file prefix";

type Harness = "Pi" | "OpenCode";
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");
type Place = "root" | "bare";
interface Cell {
    readonly first: Harness;
    readonly place: Place;
}

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const TASK_BIN = resolve(import.meta.dir, "../../../target/debug/examples/resumed_task");
const WAIT_MS = 180_000;
const DATA_ROOT_BYTES = 82;

/** One answer of one door. */
interface Asked {
    readonly step: string;
    readonly reader: string;
    readonly door: string;
    /** Which of the decision's names was handed in: `none`, `first`, `middle`, `newest`, or the reader that showed it. */
    readonly handed: string;
    readonly id?: string;
    readonly revision?: number;
    readonly answer: string;
}

/** The rows of a list: each id with the line under it. */
function rowsOf(list: string): { id: string; line: string }[] {
    const rows: { id: string; line: string }[] = [];
    const lines = list.split("\n");
    lines.forEach((line, at) => {
        const id = /^- (\S+)\s*$/.exec(line)?.[1];
        if (id) rows.push({ id, line: (lines[at + 1] ?? "").trim() });
    });
    return rows;
}

/** The value of the three that a text holds, each once, in the order of the story. */
const valuesIn = (text: string): string[] => VALUES.filter((value) => text.includes(value));

/** The tool mode of `eidnara-host`, bound to the project at `directory`: every answer whole, a refusal too. */
async function toolMode(
    dataDir: string,
    directory: string,
): Promise<{
    call(name: string, args: object): Promise<Record<string, unknown>>;
    close(): Promise<void>;
}> {
    const bind = {
        request_id: "launch",
        versions: [1],
        workspace: "h429",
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
        async call(name, args) {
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
            if (reply?.id !== id)
                throw new Error(`${name} answered ${String(line).slice(0, 2_000)}\n${log}`);
            return reply.result?.structuredContent ?? { error: reply.error ?? reply.result };
        },
        close: () => stopChild(server),
    };
}

interface Ran {
    readonly status: number | string | null;
    readonly stdout: string;
    readonly stderr: string;
}

/** Starts the host's task. `half` stops it at its half-way line, as a kill would; otherwise its input ends at once. */
async function runTask(args: readonly string[], dataDir: string, half: boolean): Promise<Ran> {
    const task = spawn(TASK_BIN, args, {
        env: { XDG_DATA_HOME: dataDir },
        stdio: "pipe",
        timeout: WAIT_MS,
        killSignal: "SIGKILL",
    });
    await once(task, "spawn");
    let stdout = "";
    let stderr = "";
    task.stdout.on("data", (chunk: Buffer) => {
        stdout += chunk;
    });
    const closed = once(task, "close");
    if (!half) task.stdin.end();
    task.stderr.on("data", (chunk: Buffer) => {
        stderr += chunk;
        if (half && /^resumed_task: half way; .*\n/m.test(stderr)) task.kill("SIGKILL");
    });
    const [status, signal] = await closed;
    return { status: signal ?? status, stdout, stderr };
}

/** A session's harness, and the words that its `/eidnara-memory-mark` shows the person. */
interface Started {
    readonly talk: Talk;
    readonly project: string;
    command(words: string, name?: string): Promise<string>;
    end(): Promise<void>;
}

/** The cell's daemon, the scripted model, and one session at a time, as the typed walk opens them. */
async function openWorld(cell: Cell, fixtureBin: string, record: Record<string, unknown>) {
    const opened: Disposable[] = [];
    let fault: unknown;
    const close = async () => {
        await disposeAll(opened);
        if (fault) throw fault;
    };
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const place = makePlace(cell.place, env.workdir);
        const pi = { ...createPiIsolatedEnv(), workdir: place };
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, sentinel } = product.peers;
        /** What each extraction was offered as stored, and what it named as replaced. */
        const extractions: unknown[] = [];
        record.extractions = extractions;
        live.says = (caller, { lastUser }) => {
            if (caller !== "memory_capture") return undefined;
            try {
                const answer = JSON.parse(captureAnswer(lastUser, scriptedCaptures(RULES)));
                const prompt = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
                const stored: { id: string; content: string }[] = prompt.existing_memories ?? [];
                for (const memory of answer.decisions.flatMap(
                    ({ memories }: { memories: { quote: string; replaces?: string }[] }) =>
                        memories,
                )) {
                    const others = RULES.filter(({ quote }) => quote !== memory.quote);
                    memory.replaces = stored.find(({ content }) =>
                        others.some(({ quote }) => content.includes(quote)),
                    )?.id;
                    extractions.push({
                        offered: stored,
                        quote: memory.quote,
                        replaces: memory.replaces,
                    });
                }
                return JSON.stringify(answer);
            } catch (error) {
                fault ??= error;
                return "";
            }
        };
        /**
         * One call of an agent's tool: the scripted model asks for it where the harness sends the typed line that holds
         * `marker` with that tool among its tools, and what the harness then sends back as the tool's result is kept.
         * The peer has no such answer of its own, so the answer of its `handle` is changed here.
         */
        let asksTool:
            | {
                  marker: string;
                  name: string;
                  input: object;
                  id: string;
                  result?: string;
                  tools?: string[];
              }
            | undefined;
        const peer = live as unknown as {
            handle(
                transport: string,
                received: { body: Buffer },
            ): { reply: { body: Buffer }; capture: { toolNames: string[] } };
        };
        const handle = peer.handle.bind(live);
        peer.handle = (transport, received) => {
            const answered = handle(transport, received);
            const asks = asksTool;
            if (!asks || !answered.capture.toolNames.includes(asks.name)) return answered;
            try {
                const messages: {
                    role?: string;
                    content?: Record<string, { toolUseId?: string; content?: unknown }>[];
                }[] = JSON.parse(received.body.toString("utf8")).messages ?? [];
                const blocks = messages.flatMap(({ content }) => content ?? []);
                const result = blocks.find(({ toolResult }) => toolResult?.toolUseId === asks.id);
                if (result) {
                    asks.result = JSON.stringify(result.toolResult?.content);
                    return answered;
                }
                const typed = JSON.stringify(
                    messages.filter(({ role }) => role === "user").at(-1) ?? "",
                );
                if (!typed.includes(asks.marker)) return answered;
                asks.tools = answered.capture.toolNames;
                const usage = { inputTokens: 10, outputTokens: 10, totalTokens: 20 };
                answered.reply.body = Buffer.concat([
                    encodeEvent("messageStart", { role: "assistant" }),
                    encodeEvent("contentBlockStart", {
                        contentBlockIndex: 0,
                        start: { toolUse: { toolUseId: asks.id, name: asks.name } },
                    }),
                    encodeEvent("contentBlockDelta", {
                        contentBlockIndex: 0,
                        delta: { toolUse: { input: JSON.stringify(asks.input) } },
                    }),
                    encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                    encodeEvent("messageStop", { stopReason: "tool_use" }),
                    encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
                ]);
            } catch {
                // The script's own answer stands.
            }
            return answered;
        };
        let toolCalls = 0;
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, env.workdir);
        record.place = place;
        record.data_root = env.dataDir;

        const start = async (harness: Harness, at = place): Promise<Started> => {
            if (harness === "Pi") {
                const talk = piTalk(product.peers, { ...pi, workdir: at }, host);
                const told: string[] = [];
                const command = async (
                    words: string,
                    name = "eidnara-memory-mark",
                ): Promise<string> => {
                    const seen = told.length;
                    const client = talk.client();
                    const stop = client.onEvent((event) => {
                        if (event.type !== "extension_ui_request") return;
                        const { id, method, title, message } = event as Record<string, string>;
                        if (
                            method === "setStatus" ||
                            method === "setWidget" ||
                            method === "setTitle"
                        )
                            return;
                        told.push(`${method}: ${title ? `${title}: ` : ""}${message ?? ""}`);
                        if (method === "notify") return;
                        // A dialog: it is declined, so that nothing is written.
                        const answer =
                            method === "confirm" ? { confirmed: false } : { cancelled: true };
                        const line = JSON.stringify({
                            type: "extension_ui_response",
                            id,
                            ...answer,
                        });
                        (
                            client as unknown as {
                                process: { child: { stdin: NodeJS.WritableStream } };
                            }
                        ).process.child.stdin.write(`${line}\n`);
                    });
                    /** The answers that Pi keeps as entries of the session, which its RPC mode sends no event for. */
                    const entries = async (): Promise<string[]> => {
                        const { data } = await client.sendCommand<{
                            entries?: {
                                type?: string;
                                customType?: string;
                                data?: { title?: string; text?: string };
                            }[];
                        }>("get_entries");
                        return (data?.entries ?? [])
                            .filter(({ customType }) => customType === "eidnara-status")
                            .map(({ data }) => `entry: ${data?.text ?? ""}`);
                    };
                    let taken = (await entries()).length;
                    const take = async () => {
                        const all = await entries();
                        told.push(...all.slice(taken));
                        taken = all.length;
                    };
                    void client
                        .sendCommand("prompt", { message: `/${name} ${words}`.trim() })
                        .catch(() => undefined);
                    for (let waited = 0; waited < 15_000 && told.length === seen; waited += 250) {
                        await Bun.sleep(250);
                        if (told.length === seen) await take();
                    }
                    // A dialog is followed by the answer behind it.
                    for (let quiet = 0, last = told.length; quiet < 8; quiet += 1) {
                        await Bun.sleep(100);
                        if (told.length !== last) {
                            last = told.length;
                            quiet = 0;
                        }
                    }
                    await take();
                    stop();
                    return told.slice(seen).join("\n---\n") || "(nothing was shown within 15 s)";
                };
                return { talk, project: env.workdir, command, end: talk.close };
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
            const { createOpencodeClient } = await import("@opencode-ai/sdk");
            const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as {
                session: {
                    command(
                        args: object,
                    ): Promise<{ error?: unknown; response?: { status?: number } }>;
                };
            };
            const command = async (
                words: string,
                name = "eidnara-memory-mark",
            ): Promise<string> => {
                const { error, response } = await client.session.command({
                    path: { id: world.sessionId },
                    body: {
                        command: name,
                        arguments: words,
                        model: `amazon-bedrock/${MODEL}`,
                    },
                });
                const text = typeof error === "string" ? error : JSON.stringify(error);
                return response?.status === 400 ? text : `(status ${response?.status}) ${text}`;
            };
            return { talk, project: at, command, end: opencode.kill };
        };

        let session: Started | undefined;
        const running = (): Started => {
            if (!session) throw new Error("no session is open");
            return session;
        };
        const identity = () => ({
            ...running().talk.identity(world.sessionId),
            project_root: running().project,
        });
        const queue = async () => {
            const request = { method: "memory.capture.status", session_id: world.sessionId };
            const { state, ...counts } = await host.contextRequest(identity(), request);
            const [pending, completed] = [counts.pending, counts.completed].map(Number);
            if (state !== "available")
                throw new Error(`the queue: ${JSON.stringify({ state, ...counts })}`);
            return { pending, completed };
        };
        const until = async (
            what: string,
            holds: () => boolean | Promise<boolean>,
            ms = WAIT_MS,
        ) => {
            const probe = async () => {
                if (fault) throw fault;
                return (await holds()) || undefined;
            };
            await waitFor(what, probe, ms, running().talk.diagnostics);
        };
        const end = async (): Promise<void> => {
            await session?.end();
            session = undefined;
        };
        opened.unshift({ dispose: end });
        const world = {
            sessionId: "",
            place,
            dataDir: env.dataDir,
            stateFile: join(home, "task.json"),
            daemon: () => String(JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id),
            async restart() {
                const before = world.daemon();
                await host.restartHost();
                await awaitStore(host, env.workdir);
                if (world.daemon() === before) throw new Error("the daemon was not restarted");
            },
            async open(harness: Harness, at?: string) {
                session = await start(harness, at);
                world.sessionId = await session.talk.open();
            },
            /** Types `text` and returns the system text and the messages of the first request that the harness sent for it. */
            async say(text: string): Promise<string> {
                const { talk } = running();
                const earlier = requestsFor(live, text).length;
                await talk.prompt(text);
                const request = requestsFor(live, text)[earlier];
                if (!request) throw new Error(`no request for "${text}"\n${talk.diagnostics()}`);
                const { system, messages } = request.request ?? { system: "", messages: "" };
                return `${system}\n${messages}`;
            },
            /** Types a rule and waits until it is stored and the two turns' messages have been read. */
            async state(rule: Rule, ms = WAIT_MS): Promise<void> {
                const { pending, completed } = await queue();
                await world.say(rule.typed);
                await until(
                    `"${rule.quote}" stored`,
                    async () => (await storedStatements(host, identity())).has(shownAs(rule)),
                    ms,
                );
                await until(
                    "the queue read",
                    async () => {
                        const now = await queue();
                        return now.pending <= pending && now.completed >= completed + 2;
                    },
                    ms,
                );
            },
            command: (words: string, name?: string) => running().command(words, name),
            /** Has the agent of the open session call `name` with `input`, and returns the result that the harness sent back. */
            async tool(name: string, input: object): Promise<string> {
                toolCalls += 1;
                const asks = {
                    marker: `h429 lookup ${toolCalls}`,
                    name,
                    input,
                    id: `tooluse_h429_${toolCalls}`,
                    result: undefined as string | undefined,
                    tools: undefined as string[] | undefined,
                };
                asksTool = asks;
                try {
                    await running().talk.prompt(`Please look this up (${asks.marker}).`);
                } catch (error) {
                    return `(the turn failed: ${String(error).split("\n", 1)[0]})`;
                } finally {
                    asksTool = undefined;
                }
                const published = asks.tools
                    ? asks.tools.join(", ")
                    : "the line reached no request with the tool";
                return asks.result ?? `(no result of the tool came back; ${published})`;
            },
            rows: async () => storedRows(host, identity()),
            end,
            close,
        };
        return world;
    } catch (error) {
        await close().catch(() => undefined);
        throw error;
    }
}

type World = Awaited<ReturnType<typeof openWorld>>;

/** Walks the cell, and puts every answer into `asked` as it comes. */
async function walk(cell: Cell, world: World, asked: Asked[], record: Record<string, unknown>) {
    /** The decision's names as the harnesses' lists showed them, and the key and revisions that a Find gave. */
    const ids: Record<string, string> = {};
    const revisions: number[] = [];
    let key: string | undefined;
    record.ids = ids;
    record.revisions = revisions;
    const note = (entry: Asked) => {
        asked.push(entry);
        const named = Object.entries(ids)
            .filter(([, id]) => entry.answer.includes(id))
            .map(([name]) => name);
        const of = entry.revision === undefined ? "" : ` revision ${entry.revision}`;
        console.log(
            `${entry.step} | ${entry.reader} | ${entry.door} | handed ${entry.handed}${of} | values ${valuesIn(entry.answer).join("+") || "none"} | names ${named.join("+") || "no id"}`,
        );
    };
    const list = async (step: string, reader: Harness) => {
        const answer = await world.command("list");
        note({ step, reader, door: "list", handed: "none", answer });
        return rowsOf(answer);
    };
    const doors = async (
        step: string,
        reader: Harness,
        handed: Record<string, string | undefined>,
        through: readonly string[] = ["list", "show", "mark_stale"],
    ) => {
        for (const [name, id] of Object.entries(handed)) {
            if (!id) continue;
            for (const door of through)
                note({
                    step,
                    reader,
                    door,
                    handed: name,
                    id,
                    answer: await world.command(`${door} ${id}`),
                });
        }
    };
    /** One Find, and a Read of the key and of every id that a harness showed, under each revision known and under 0 and 1. */
    const gateway = async (step: string, at = world.place) => {
        const tools = await toolMode(world.dataDir, at);
        try {
            const found = await tools.call("memory_find", {
                query: SEARCH,
                sources: ["memory"],
                limit: 8,
            });
            note({
                step,
                reader: "tool mode",
                door: "memory_find",
                handed: "none",
                answer: JSON.stringify(found),
            });
            const results = (found.results ?? []) as { key: string; revision: number }[];
            for (const result of results) {
                key ??= result.key;
                if (!revisions.includes(result.revision)) revisions.push(result.revision);
            }
            const names: Record<string, string | undefined> = { "the Find's key": key, ...ids };
            const read = new Set<string>();
            for (const [name, id] of Object.entries(names)) {
                if (!id || read.has(id)) continue;
                read.add(id);
                for (const revision of new Set([...revisions, 0, 1])) {
                    const args = { source: "memory", key: id, revision };
                    const answer = JSON.stringify(await tools.call("memory_read", args));
                    note({
                        step,
                        reader: "tool mode",
                        door: "memory_read",
                        handed: name,
                        id,
                        revision,
                        answer,
                    });
                }
            }
        } catch (error) {
            note({
                step,
                reader: "tool mode",
                door: "launch",
                handed: "none",
                answer: String(error),
            });
        } finally {
            await tools.close();
        }
    };
    const task = async (step: string, half: boolean) => {
        const args = [world.stateFile, world.place, SEARCH, HOST_BIN, "gateway"];
        const ran = await runTask(args, world.dataDir, half);
        const state = existsSync(world.stateFile)
            ? readFileSync(world.stateFile, "utf8")
            : "(no state file)";
        const door = half ? "first start" : "second start";
        note({
            step,
            reader: "host's task",
            door,
            handed: "none",
            answer: JSON.stringify({ ...ran, state }),
        });
        return ran;
    };
    const idOf = (rows: { id: string; line: string }[], value: string) =>
        rows.find(({ line }) => line.includes(value))?.id;
    const second = other(cell.first);

    let step = "1 the decision typed and stored";
    await world.open(cell.first);
    await world.state(RULES[0] as Rule);
    ids.first = idOf(await list(step, cell.first), VALUES[0]) ?? "";
    record.rows_1 = await world.rows();
    await doors(step, cell.first, { first: ids.first });
    await world.end();
    await gateway(step);
    await task(step, true);

    step = "2 behind the restart, in the other harness";
    await world.restart();
    await world.open(second);
    record.other_lists = idOf(await list(step, second), VALUES[0]);
    await doors(step, second, {
        first: ids.first,
        "the Find's key": key === ids.first ? undefined : key,
    });
    record.before = valuesIn(await world.say(QUESTION));

    step = "3 corrected in the other harness";
    await world.state(RULES[1] as Rule);
    ids.newest = idOf(await list(step, second), VALUES[1]) ?? "";
    record.rows_3 = await world.rows();
    await doors(step, second, { first: ids.first, newest: ids.newest });
    await world.end();
    await gateway(step);

    step = "4 behind the second restart, in the first harness";
    await world.restart();
    await world.open(cell.first);
    record.after = valuesIn(await world.say(QUESTION));
    await list(step, cell.first);
    await doors(step, cell.first, { first: ids.first, newest: ids.newest });
    const resumed = await task(step, false);
    const printed = (() => {
        try {
            return JSON.parse(resumed.stdout) as { key?: string; revision?: number };
        } catch {
            return {};
        }
    })();
    record.task_printed = printed;
    if (printed.key && !Object.values(ids).includes(printed.key))
        await doors(step, cell.first, { "the task's key": printed.key });
    await gateway(step);

    step = "5 corrected a second time, in the first harness";
    await world.state(RULES[2] as Rule);
    ids.middle = ids.newest;
    ids.newest = idOf(await list(step, cell.first), VALUES[2]) ?? "";
    record.rows_5 = await world.rows();
    await doors(step, cell.first, { first: ids.first, middle: ids.middle, newest: ids.newest });
    await world.end();
    await gateway(step);
    await task(step, false);

    step = "6 behind a third restart, in the other harness";
    await world.restart();
    await world.open(second);
    record.last = valuesIn(await world.say(QUESTION));
    await list(step, second);
    await doors(step, second, { first: ids.first, middle: ids.middle, newest: ids.newest });

    // The agent's doors, in both harnesses: the memory tool's `get` and a search for the id, under each id of the
    // decision and under two copies of one.
    const agent = async (at: string, reader: Harness) => {
        const handed: Record<string, string> = {
            first: ids.first as string,
            middle: ids.middle as string,
            newest: ids.newest as string,
            "the key in the quotes of the task's line": `"${ids.first}"`,
            "the newest id with the period of the sentence that names it": `${ids.newest}.`,
        };
        for (const [name, id] of Object.entries(handed)) {
            const got = await world.tool("eidnara_memory", { action: "get", objectIds: [id] });
            note({ step: at, reader, door: "eidnara_memory get", handed: name, id, answer: got });
            const found = await world.tool("eidnara_search", { query: id });
            note({ step: at, reader, door: "eidnara_search", handed: name, id, answer: found });
        }
        if (reader !== cell.first) return;
        // The memory tool's writes under an earlier id, which the README says are refused or change nothing. They are
        // asked once a cell, in the first harness, so that a write that got through would show in the steps behind.
        const standing = `User stated: ${(RULES[2] as Rule).stated}`;
        const writes: [string, string, object][] = [
            [
                "revise, to what the newest version reads",
                "first",
                { content: standing, category: "PROJECT_RULES" },
            ],
            [
                "revise, to another text",
                "first",
                { content: "Name no temporary file at all.", category: "PROJECT_RULES" },
            ],
            ["archive", "middle", {}],
        ];
        for (const [door, name, more] of writes) {
            const action = door.split(",", 1)[0];
            const args = { action, objectId: ids[name], ...more };
            const answer = await world.tool("eidnara_memory", {
                ...args,
                reason: "asked under an earlier id",
            });
            note({
                step: at,
                reader,
                door: `eidnara_memory ${door}`,
                handed: name,
                id: ids[name],
                answer,
            });
        }
    };
    await agent("6 the agent's doors", second);
    if (process.env.H429_UNTIL === "agent") {
        // A short walk: the agent's doors of both harnesses, and nothing behind them.
        await world.end();
        await world.open(cell.first);
        await agent("6 the agent's doors", cell.first);
        await world.end();
        return;
    }

    step = "7 ids as a person copies them";
    const shown =
        asked.filter(({ door, handed }) => door === "show" && handed === "newest").at(-1)?.answer ??
        "";
    const [first, newest] = [ids.first as string, ids.newest as string];
    // Each form stands in a line that the product or the host's task prints, or is a part of an id that a person retypes.
    const copied: Record<string, string | undefined> = {
        "the key in the quotes of the task's line": `"${first}"`,
        "the key with the comma of the task's line": `${first},`,
        "the newest id with the period of the sentence that names it": `${newest}.`,
        "the newest id with the semicolon of the sentence that names it": `${newest};`,
        "the key in backquotes": `\`${first}\``,
        "the key in capitals": first.toUpperCase(),
        "the newest id in capitals": newest.toUpperCase(),
        "the first twelve characters of the key": first.slice(0, 12),
        "the first twelve characters of the newest id": newest.slice(0, 12),
        "the key without mem_": first.slice(4),
        "the key and its revision": `${first} ${revisions.at(-1)}`,
        "an id that no memory has": `mem_${"0".repeat(32)}`,
        "the session that show named": /session: (\S+)/.exec(shown)?.[1],
        "the message that show named": /message: (\S+)/.exec(shown)?.[1],
    };
    await doors(step, second, copied);
    await world.end();
    await world.open(cell.first);
    await doors(step, cell.first, copied);
    await agent("6 the agent's doors", cell.first);
    await world.end();
    // The third reader: what the tool mode answers a host that was handed an id by a person, and no revision.
    {
        const tools = await toolMode(world.dataDir, world.place);
        const ask = async (door: string, handed: string, name: string, args: object) => {
            const answer = await tools.call(name, args).then(JSON.stringify, String);
            note({ step, reader: "tool mode", door, handed, answer });
        };
        const read = (key: unknown, revision?: unknown) => ({ source: "memory", key, revision });
        try {
            const find = { sources: ["memory"], limit: 8 };
            await ask("memory_find, the id as its query", "newest", "memory_find", {
                ...find,
                query: newest,
            });
            await ask("memory_find, the id as its query", "first", "memory_find", {
                ...find,
                query: first,
            });
            await ask("memory_read, no revision", "newest", "memory_read", read(newest));
            await ask("memory_read, revision 0", "newest", "memory_read", read(newest, 0));
            await ask(
                "memory_read, the revision as a string",
                "first",
                "memory_read",
                read(first, "3"),
            );
            await ask(
                "memory_read, the key in quotes",
                "first",
                "memory_read",
                read(`"${first}"`, 0),
            );
            await ask(
                "memory_read, the key with a period",
                "newest",
                "memory_read",
                read(`${newest}.`, 0),
            );
            await ask(
                "memory_read, the key in capitals",
                "first",
                "memory_read",
                read(first.toUpperCase(), 0),
            );
        } finally {
            await tools.close();
        }
    }

    step = "8 from a session two levels below the place";
    const below = join(world.place, "docs", "plans");
    mkdirSync(below, { recursive: true });
    for (const reader of [cell.first, second]) {
        try {
            await world.open(reader, below);
            await list(step, reader);
            note({
                step,
                reader,
                door: "eidnara-status",
                handed: "none",
                answer: await world.command("", "eidnara-status"),
            });
            await doors(step, reader, { first: ids.first, newest: ids.newest });
            await world.end();
        } catch (error) {
            note({
                step,
                reader,
                door: "session",
                handed: "none",
                answer: String(error).slice(0, 2_000),
            });
            await world.end().catch(() => undefined);
        }
    }
    await gateway(step, below);
    // What the operator's command says of the data root's projects, read where the cell holds both folders.
    const cli = Bun.spawnSync(
        ["bun", resolve(import.meta.dir, "../../cli/src/index.ts"), "projects"],
        {
            env: {
                PATH: process.env.PATH,
                XDG_DATA_HOME: world.dataDir,
                HOME: dirname(world.dataDir),
            },
        },
    );
    note({
        step,
        reader: "operator",
        door: "eidnara projects",
        handed: "none",
        answer: JSON.stringify({
            status: cli.exitCode,
            stdout: cli.stdout.toString(),
            stderr: cli.stderr.toString(),
        }),
    });

    // The marks are typed in OpenCode, whose answer to a command with `--yes` ends its request. Behind each one the
    // daemon is restarted, both harnesses are asked with no mark, and then the gateway and the host's task.
    const mark = async (
        at: string,
        event: string,
        handed: string,
        reader: Harness = "OpenCode",
    ) => {
        const id = ids[handed] as string;
        const answer = await world.command(`${event} ${id} --yes`);
        note({ step: at, reader, door: `${event} --yes`, handed, id, answer });
    };
    const readers = async (at: string, handed: Record<string, string | undefined>) => {
        await world.restart();
        for (const reader of ["OpenCode", "Pi"] as const) {
            await world.open(reader);
            await list(at, reader);
            await doors(at, reader, handed, ["list", "show"]);
            await world.end();
        }
        await gateway(at);
        await task(at, false);
    };

    step = "9 the newest version marked stale";
    await world.open("OpenCode");
    await mark(step, "mark_stale", "newest");
    await world.end();
    await readers(step, { first: ids.first, middle: ids.middle, newest: ids.newest });

    step = "10 the decision stated again";
    await world.open("OpenCode");
    record.restated = await world.state(RULES[0] as Rule, 60_000).then(
        () => "stored",
        (error) => `not stored within 60 s: ${String(error).split("\n", 1)[0]}`,
    );
    ids.restated = idOf(await list(step, "OpenCode"), VALUES[0]) ?? "";
    record.rows_10 = await world.rows();
    await world.end();
    await readers(step, { ...ids });

    step = "11 the restated decision rejected";
    const rejected = ids.restated ? "restated" : "newest";
    await world.open("OpenCode");
    await mark(step, "explicit_reject", rejected);
    await world.end();
    await readers(step, { ...ids });

    step = "12 the way back from the rejection, from Pi";
    await world.open("Pi");
    for (const handed of ["first", rejected])
        note({
            step,
            reader: "Pi",
            door: "mark_stale",
            handed,
            id: ids[handed],
            answer: await world.command(`mark_stale ${ids[handed]}`),
        });
    await list(step, "Pi");
    await world.end();

    step = "13 the operator's erase, by the README's block, under three words";
    const erase = (key: string) =>
        Bun.spawnSync(
            [
                HOST_BIN,
                "workspace",
                "erase-record",
                "--workspace",
                "any",
                "--directory",
                world.place,
                "--key",
                key,
                "--operator",
                "h429",
            ],
            { env: { XDG_DATA_HOME: world.dataDir, HOME: dirname(world.dataDir) } },
        );
    const words: Record<string, string> = {
        "the key in the quotes of the task's line": `"${first}"`,
        "the first twelve characters of the key": first.slice(0, 12),
        middle: ids.middle as string,
    };
    for (const [handed, id] of Object.entries(words)) {
        const ran = erase(id);
        const answer = JSON.stringify({
            status: ran.exitCode,
            stdout: ran.stdout.toString(),
            stderr: ran.stderr.toString(),
        });
        note({ step, reader: "operator", door: "erase-record --key", handed, id, answer });
    }
    await world.open("Pi");
    await list(step, "Pi");
    await world.end();
    await gateway(step);
}

/** Throws where the cells could not stand below `own`, as the typed walk does. */
function refuseUnfit(own: string): void {
    const bytes = Buffer.byteLength(createIsolatedEnv().dataDir);
    if (bytes > DATA_ROOT_BYTES)
        throw new Error(
            `a data root below TMPDIR has ${bytes} bytes, and the fixture takes ${DATA_ROOT_BYTES}`,
        );
    requireTrustedAncestors(own);
    const names = [".git", ".opencode", "opencode.json", "opencode.jsonc", "CONTEXT.md"];
    const above = [own];
    while (above[0] !== "/") above.unshift(dirname(above[0] as string));
    for (const dir of above)
        for (const name of [...names, ...INSTRUCTION_FILES])
            if (existsSync(join(dir, name)))
                throw new Error(`TMPDIR lies below ${join(dir, name)}, which the cells would meet`);
}

async function main(): Promise<number> {
    const out = process.env.H429_OUT;
    if (!process.env.TMPDIR || !out)
        throw new Error("TMPDIR and H429_OUT must each name a directory");
    mkdirSync(out, { recursive: true });
    const wanted = process.argv.slice(2);
    const cells: Cell[] = (["Pi", "OpenCode"] as const)
        .flatMap((first) => (["root", "bare"] as const).map((place) => ({ first, place })))
        .filter(({ first, place }) => wanted.length === 0 || wanted.includes(`${first}:${place}`));
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "tw-"))));
    process.env.TMPDIR = own;
    for (const name of Object.keys(process.env))
        if (name.startsWith("GIT_")) delete process.env[name];
    let failed = 0;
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
        for (const cell of cells) {
            const name = `${cell.first}-${cell.place}`;
            console.log(`== ${cell.first} first, ${cell.place}`);
            const asked: Asked[] = [];
            const record: Record<string, unknown> = { cell: name, asked };
            let world: World | undefined;
            try {
                world = await openWorld(cell, fixtureBin, record);
                await walk(cell, world, asked, record);
            } catch (error) {
                failed += 1;
                const said = String(
                    error instanceof Error ? (error.stack ?? error.message) : error,
                );
                record.error = said;
                console.log(`${name}: ${said.split("\n", 1)[0]}`);
            }
            await world?.close().catch((error) => {
                record.close_error = String(error);
            });
            writeFileSync(join(out, `${name}.json`), `${JSON.stringify(record, null, 1)}\n`);
        }
        return failed === 0 ? 0 : 1;
    } finally {
        removeFixtureRoot(own);
    }
}

if (import.meta.main) process.exit(await main());
