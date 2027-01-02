#!/usr/bin/env bun
/**
 * The correction whose reading for memory fails (outside seat h713, use, usability; no part of a ticket).
 *
 * One person states a decision in a harness, and it is read for memory. In a second session she types its correction
 * while the model that reads messages for memory fails in one way (`fault`, `denied`, `throttled`, `noanswer`, `slow`).
 * She closes the harness. In her next session this script records what the first request holds of the two rules, what
 * a search answers, and every word that a surface says of the waiting, unasked and asked. With `back` the model serves
 * again before that next session opens.
 *
 * Run it from `packages/e2e-tests` as `typed-walk.ts` is run, with `TMPDIR` set to a short directory of the run and
 * `READING_OUT` to a directory for the records:
 *
 *     READING_OUT=/path/out bun scripts/reading-fails.ts Pi:fault:back OpenCode:fault:back ...
 *
 * It takes what `typed-walk.ts` takes as built. The model is scripted and stands on the loopback; no cell asks a real one.
 * Each cell writes `<cell>.json`, and prints its lines. The status is 0 where every cell ran to its end.
 */

import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    requireStartedOpencode,
} from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest, ToolCall } from "../src/bedrock-peer/server";
import { type Disposable, disposeAll } from "../src/harness-primitives";
import {
    createIsolatedEnv,
    openCodeChildEnv,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor, storedStatements } from "../src/standing-rules";
import { isolate } from "./pair-memory";
import { enterOwn, makePlace } from "./typed-walk";

const STEM = "Name every temporary file with the prefix";
const OLD = "zq17";
const NEW = "kw83";
const DECISION = `${STEM} ${OLD}.`;
const CORRECTION = `${STEM} ${NEW}.`;
const QUESTION = "What is left to do here?";
const SEARCH_PROMPT = "Look up the rule on temporary files in memory.";
const SEARCH = "temporary file prefix";
const CLI = resolve(import.meta.dir, "../../cli/dist/index.js");
/** What a terminal draws beside its text: a title, and a move of the cursor or a color. */
const ESC = String.fromCharCode(27);
const BEL = String.fromCharCode(7);
const TITLES = new RegExp(`${ESC}\\][^${BEL}${ESC}]*(${BEL}|${ESC}\\\\)`, "g");
const MOVES = new RegExp(`${ESC}\\[[0-9;?<>=:]*[A-Za-z~]`, "g");

/** `Term` is OpenCode with its own terminal from the second session on. */
type Harness = "Pi" | "OpenCode" | "Term";
type Fault = "fault" | "denied" | "throttled" | "noanswer" | "misquote" | "slow" | "none";
interface Cell {
    readonly harness: Harness;
    readonly fault: Fault;
    /** The model serves again before the next session opens. */
    readonly back: boolean;
    /** The daemon is started anew before the next session opens. */
    readonly restart: boolean;
    /** How many more turns she types in the session of the correction while the reading fails. */
    readonly more: number;
    /** How long she leaves the session of the correction open behind its last turn. */
    readonly observeMs: number;
    /** How long she waits between two turns of that session. */
    readonly gapMs: number;
    /** How many further sessions of one turn each she opens while the reading still fails. */
    readonly rounds: number;
    /** The daemon is started anew ahead of each of them. */
    readonly restartEach: boolean;
    /** With a number above 0, the model serves again that long behind the typing of the correction, while its session is open. */
    readonly healMs: number;
}

const OBSERVE_MS = Number(process.env.READING_OBSERVE_MS ?? 30_000);
const NEXT_MS = Number(process.env.READING_NEXT_MS ?? 40_000);
const SLOW_MS = Number(process.env.READING_SLOW_MS ?? 100_000);

interface Reply {
    status: number;
    headers: Record<string, string>;
    body: Buffer;
}
const errorReply = (status: number, type: string, message: string): Reply => ({
    status,
    headers: { "content-type": "application/json", "x-amzn-errortype": type },
    body: Buffer.from(JSON.stringify({ message })),
});
/** What the provider answers a reading for memory under each fault, in Bedrock's own words. */
const FAULTS: Record<string, Reply> = {
    fault: errorReply(
        500,
        "InternalServerException",
        "The system encountered an unexpected error during processing. Try your request again.",
    ),
    denied: errorReply(
        403,
        "AccessDeniedException",
        "You don't have access to the model with the specified model ID.",
    ),
    throttled: errorReply(
        429,
        "ThrottlingException",
        "Too many requests, please wait before trying again.",
    ),
};

/** The extractor's answer: each of the two sentences that a message of the user holds, in place of the other one stored. */
function extraction(prompt: string, misquotes = false): string {
    const offered = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages: { id: string; role: string; text: string }[];
        existing_memories: { id: string; content: string }[];
    };
    return JSON.stringify({
        version: 1,
        decisions: offered.messages.map((source) => ({
            message_id: source.id,
            memories: [DECISION, CORRECTION]
                .filter((quote) => source.role === "user" && source.text.includes(quote))
                .map((quote) => {
                    const target = offered.existing_memories.find(
                        ({ content }) => content.includes(STEM) && !content.includes(quote),
                    );
                    return {
                        category: "PROJECT_RULES",
                        content: quote,
                        // A model that misquotes gives the correction with one word of its own in the place of hers.
                        quote:
                            misquotes && quote === CORRECTION
                                ? quote.replace("temporary", "temp")
                                : quote,
                        speaker: "user",
                        ...(target ? { replaces: target.id } : {}),
                    };
                }),
        })),
    });
}

/** Which of the two sentences the messages of an extraction's prompt hold, whatever it lists as stored. */
function typedIn(prompt: string): string {
    try {
        const { messages } = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
            messages: { text: string }[];
        };
        const text = messages.map((message) => message.text).join("\n");
        return [
            ...(text.includes(DECISION) ? ["decision"] : []),
            ...(text.includes(CORRECTION) ? ["correction"] : []),
            `${messages.length} messages`,
        ].join("+");
    } catch {
        return "unreadable prompt";
    }
}

/** One thing that a surface showed or that the provider was asked, with the seconds since the correction was typed. */
interface Seen {
    /** The moment it was seen; the record gives the seconds from the typing of the correction, which are below 0 ahead of it. */
    readonly ms: number;
    readonly where: string;
    readonly what: string;
}

/** The part of OpenCode's client that gives its server's events. */
interface ToastEvents {
    readonly event: {
        subscribe(args: unknown): Promise<{
            readonly stream: AsyncIterable<{
                readonly type?: string;
                readonly properties?: { readonly title?: string; readonly message?: string };
            }>;
        }>;
    };
}

/** The harness of the open session. */
interface Started {
    readonly identity: (id: string) => object;
    prompt(text: string): Promise<void>;
    open(): Promise<string>;
    /** Runs one of Eidnara's commands in the session and returns what the person is shown for it. */
    command(name: string, args: string): Promise<string>;
    diagnostics(): string;
    end(): Promise<void>;
}

const block = (request: CapturedBedrockRequest | undefined): string =>
    request ? memoryBlock(request) : "(no request)";

/** Which of the two values a text holds. */
const values = (text: string): string =>
    [OLD, NEW].filter((value) => text.includes(value)).join("+") || "neither";

/** Walks one cell on a data root and a home of its own, and returns its record. */
async function walk(cell: Cell, fixtureBin: string, name: string): Promise<object> {
    const opened: Disposable[] = [];
    const seen: Seen[] = [];
    let t0 = Date.now();
    const note = (where: string, what: string) => {
        seen.push({ ms: Date.now(), where, what });
        if (process.env.READING_TRACE) console.error(`${where}: ${what.slice(0, 160)}`);
    };
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const place = makePlace("root", env.workdir);
        const pi = { ...createPiIsolatedEnv(), workdir: place };
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, closure, sentinel } = product.peers;
        let fault: Fault = "none";
        let searches = 0;
        live.says = (caller, { lastUser }): string | ToolCall | undefined => {
            if (caller === "conversation" && lastUser.includes(SEARCH_PROMPT)) {
                searches += 1;
                return {
                    id: `search-${searches}`,
                    tool: "eidnara_search",
                    input: { query: SEARCH },
                };
            }
            if (caller !== "memory_capture") return undefined;
            if (fault === "noanswer") return "I can't help with that.";
            return extraction(lastUser, fault === "misquote");
        };
        // Every reading for memory that reaches a peer is noted with its time, and under a fault it is answered by it.
        for (const [peerName, peer] of [
            ["live", live],
            ["closure", closure],
        ] as const) {
            const inner = peer as unknown as {
                handle(
                    transport: string,
                    received: unknown,
                ): { reply: Reply; capture: CapturedBedrockRequest };
            };
            const handle = inner.handle.bind(peer);
            inner.handle = (transport, received) => {
                const out = handle(transport, received);
                if (out.capture.caller !== "memory_capture") {
                    if (out.capture.caller !== "conversation")
                        note(
                            `provider (${peerName})`,
                            `${out.capture.caller} -> ${out.reply.status}`,
                        );
                    return out;
                }
                const failing = FAULTS[fault];
                if (failing) {
                    out.capture.status = failing.status;
                    out.reply = failing;
                }
                const asksOf = typedIn(out.capture.request?.lastUser ?? "");
                note(
                    `provider (${peerName})`,
                    `reading for memory of [${asksOf}] -> ${out.reply.status}${fault === "noanswer" ? " (no answer)" : ""}${fault === "misquote" && asksOf.includes("correction") ? " (the correction misquoted)" : ""}${fault === "slow" ? " (held)" : ""}`,
                );
                return out;
            };
        }
        live.holds = ({ caller }) =>
            caller === "memory_capture" && fault === "slow" ? Bun.sleep(SLOW_MS) : undefined;
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, env.workdir);

        /** The session that is open, by a word for the record. */
        let stage = "session 1";
        // Pi in its RPC mode sends what its terminal would show: each notice, and each change of its status line.
        const startPi = PiRpcClient.prototype.start;
        PiRpcClient.prototype.start = function (this: PiRpcClient) {
            this.onEvent((event) => {
                if (event.type !== "extension_ui_request") return;
                const { method, message, statusKey, statusText } = event as Record<string, unknown>;
                if (method === "notify") note(`Pi notice (${stage})`, String(message));
                else if (method === "setStatus")
                    note(`Pi status line ${String(statusKey)} (${stage})`, String(statusText));
                else
                    note(`Pi ui ${String(method)} (${stage})`, JSON.stringify(event).slice(0, 400));
            });
            return startPi.call(this);
        };
        opened.unshift({
            dispose: async () => {
                PiRpcClient.prototype.start = startPi;
            },
        });

        const start = async (harness: Harness): Promise<Started> => {
            if (harness === "Pi") {
                const talk = piTalk(product.peers, pi, host);
                return {
                    identity: talk.identity,
                    prompt: talk.prompt,
                    open: talk.open,
                    diagnostics: talk.diagnostics,
                    end: talk.close,
                    async command(commandName, args) {
                        const before = talk.notices.length;
                        void talk
                            .client()
                            .sendCommand("prompt", { message: `/${commandName} ${args}`.trim() })
                            .catch(() => undefined);
                        const end = Date.now() + 30_000;
                        while (Date.now() < end && talk.notices.length === before)
                            await Bun.sleep(200);
                        await Bun.sleep(1_000);
                        return (
                            talk.notices.slice(before).join("\n---\n") ||
                            "(Pi showed no notice within 30 s)"
                        );
                    },
                };
            }
            const extraEnv = {
                ...AWS_ENV,
                PWD: place,
                HOME: home,
                OPENCODE_TEST_HOME: home,
                XDG_STATE_HOME: join(home, "state"),
            };
            // OpenCode's own terminal at a pseudo terminal, with the files that the cell's first session wrote. Its server
            // listens on a port of the loopback, through which this walk types and hears the toasts, as the terminal does.
            const terminal = async (): Promise<SpawnedOpencode> => {
                const listener = Bun.listen({
                    hostname: "127.0.0.1",
                    port: 0,
                    socket: { data: () => undefined },
                });
                const port = listener.port;
                listener.stop(true);
                const decoder = new TextDecoder();
                let drawn = "";
                const child = Bun.spawn(
                    ["opencode", place, "--port", String(port), "--model", MODEL_REF],
                    {
                        cwd: place,
                        env: {
                            ...openCodeChildEnv(
                                { ...env, workdir: place },
                                { fixtureKey: false, extraEnv },
                            ),
                            TERM: "xterm-256color",
                        },
                        terminal: {
                            cols: 160,
                            rows: 50,
                            data(_terminal, bytes) {
                                drawn = `${drawn}${decoder.decode(bytes, { stream: true })}`.slice(
                                    -400_000,
                                );
                            },
                        },
                    },
                );
                const url = `http://127.0.0.1:${port}`;
                const until = Date.now() + 120_000;
                for (;;) {
                    // A request that came ahead of the server can stay without an answer.
                    const ready = await fetch(`${url}/session`, {
                        signal: AbortSignal.timeout(2_000),
                    }).then(
                        (answer) => answer.ok,
                        () => false,
                    );
                    if (ready) break;
                    if (Date.now() > until || child.exitCode !== null)
                        throw new Error(`OpenCode's terminal did not serve at ${url}`);
                    await Bun.sleep(250);
                }
                /** The lines that the terminal drew and that name Eidnara, each once. */
                const shown = (): string => {
                    const lines = drawn
                        .replace(TITLES, "")
                        .replace(MOVES, "\n")
                        .split(/[\r\n]+/)
                        .map((line) => line.trim())
                        .filter((line) => /Eidnara|memory capture|for memory/i.test(line));
                    return [...new Set(lines)].join("\n");
                };
                return {
                    url,
                    port,
                    env: { ...env, workdir: place },
                    pid: child.pid,
                    stdout: shown,
                    stderr: shown,
                    async kill() {
                        note(`OpenCode terminal, lines that name Eidnara (${stage})`, shown());
                        child.kill();
                        await child.exited;
                        child.terminal?.close();
                    },
                };
            };
            const opencode =
                harness === "Term" && stage !== "session 1"
                    ? await terminal()
                    : await spawnOpencode({
                          mockProviderURL: sentinel.http1Url,
                          existingEnv: { ...env, workdir: place },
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
                          extraEnv,
                      });
            const talk = await opencodeTalk(product.peers, opencode.env, host, opencode).catch(
                async (error) => {
                    await opencode.kill();
                    throw error;
                },
            );
            note("rig", `OpenCode answers at ${opencode.url}`);
            const { createOpencodeClient } = await import("@opencode-ai/sdk");
            const ended = new AbortController();
            // What OpenCode's terminal would show its user unasked: the toasts of its server.
            const sdk: unknown = createOpencodeClient({ baseUrl: opencode.url });
            const events = await (sdk as ToastEvents).event.subscribe({
                query: { directory: place },
                signal: ended.signal,
            });
            note("rig", "hears OpenCode's events");
            const at = stage;
            void (async () => {
                for await (const { type, properties } of events.stream)
                    if (type === "tui.toast.show")
                        note(
                            `OpenCode toast (${at})`,
                            `${properties?.title ?? ""}: ${properties?.message ?? ""}`,
                        );
            })().catch(() => undefined);
            return {
                identity: talk.identity,
                prompt: talk.prompt,
                open: talk.open,
                diagnostics: talk.diagnostics,
                async end() {
                    ended.abort();
                    await opencode.kill();
                },
                command: (commandName, args) => talk.command(commandName, args),
            };
        };

        let session: Started | undefined;
        let id = "";
        /** The identity of the last session that was open, under which the daemon is asked also behind its end. */
        let last: object = {};
        const running = (): Started => {
            if (!session) throw new Error("no session is open");
            return session;
        };
        const open = async (label: string): Promise<void> => {
            stage = label;
            session = await start(cell.harness);
            id = await session.open();
            last = { ...session.identity(id), project_root: env.workdir };
            note("she", `opens ${label} in ${cell.harness}`);
        };
        const end = async (): Promise<void> => {
            if (!session) return;
            await session.end();
            session = undefined;
            note("she", `closes ${stage}`);
        };
        opened.unshift({ dispose: end });
        /** Types `text` and returns the first request that the harness sent for it. */
        const say = async (text: string): Promise<CapturedBedrockRequest | undefined> => {
            const earlier = requestsFor(live, text).length;
            note("she", `types "${text}"`);
            await running().prompt(text);
            return requestsFor(live, text)[earlier];
        };
        const queue = async (): Promise<Record<string, unknown>> => {
            const request = { method: "memory.capture.status", session_id: id };
            return (await host.contextRequest(last as never, request)) as Record<string, unknown>;
        };
        const stored = async (): Promise<string[]> =>
            [...(await storedStatements(host, last as never)).keys()].filter((row) =>
                row.includes(STEM),
            );
        const queues: object[] = [];
        /** The rows of the capture queue as the store's file holds them, read with `sqlite3` and changed by nothing. */
        const jobs = (): string[] => {
            const file = join(env.dataDir, "eidnara/context/store.db");
            const now = Date.now();
            const ahead = (column: string): string =>
                `CASE WHEN ${column} = 0 THEN '-' ELSE CAST((${column}-${now})/1000 AS TEXT) || ' s' END`;
            const state =
                "CASE WHEN commit_seq IS NOT NULL THEN 'read' WHEN abandoned_at_ms IS NOT NULL THEN 'given up' WHEN prepared_json IS NOT NULL THEN 'read, not saved' ELSE 'waits' END";
            const sql = `SELECT role || '|' || replace(substr(text,1,${STEM.length + 6}),char(10),' ') || '|attempts ' || attempts || '|failures ' || failures || '|retry in ' || ${ahead("retry_at_ms")} || '|paused for ' || ${ahead("paused_until_ms")} || '|' || COALESCE(last_error,'no error') || '|' || ${state} FROM memory_capture_jobs ORDER BY rowid`;
            const read = Bun.spawnSync(["sqlite3", "-readonly", file, sql]);
            if (read.exitCode !== 0) return [`(sqlite3: ${read.stderr.toString().trim()})`];
            return read.stdout.toString().trim().split("\n");
        };
        /** Notes the queue and the stored rules every three seconds for `ms`, and ends early once `done` holds. */
        const watch = async (ms: number, done?: (rows: string[]) => boolean): Promise<void> => {
            const until = Date.now() + ms;
            for (;;) {
                const rows = await stored().catch((error) => [`(read failed: ${error})`]);
                const counts = await queue().catch((error) => ({ error: String(error) }));
                queues.push({
                    s: Math.round((Date.now() - t0) / 100) / 10,
                    stage,
                    ...counts,
                    stored: rows,
                    jobs: jobs(),
                });
                if (done?.(rows) || Date.now() >= until) return;
                await Bun.sleep(3_000);
            }
        };
        const ask = async (what: string): Promise<string> => {
            // A terminal that shows the answer in a dialog can keep the command until a person closes that.
            const said = await Promise.race([
                running().command("eidnara-status", ""),
                Bun.sleep(20_000).then(() => "(the command had not ended in 20 s)"),
            ]);
            note(`/eidnara-status (${what})`, said);
            return said;
        };
        /** What the last search of the session was answered. */
        const searchResult = (): string =>
            live.requests
                .flatMap(({ toolResults }) => toolResults.map(({ text }) => text))
                .at(-1) ?? "(no tool result reached the provider)";
        const hasCorrection = (rows: string[]) => rows.some((row) => row.includes(NEW));
        /** What a command of `eidnara` prints at a shell with this data root and home, by the command line that the checkout built. */
        const shell = (what: string, ...args: string[]): string => {
            const ran = Bun.spawnSync(["node", CLI, ...args], {
                // The harness's own configuration, and the data root of the daemon that serves it.
                env:
                    cell.harness === "Pi"
                        ? {
                              PATH: process.env.PATH,
                              HOME: pi.baseDir,
                              XDG_CONFIG_HOME: pi.configDir,
                              PI_CODING_AGENT_DIR: pi.agentDir,
                              XDG_DATA_HOME: env.dataDir,
                          }
                        : {
                              PATH: process.env.PATH,
                              HOME: home,
                              XDG_CONFIG_HOME: env.configDir,
                              XDG_DATA_HOME: env.dataDir,
                          },
                cwd: place,
                timeout: 60_000,
            });
            const said = `${ran.stdout.toString()}${ran.stderr.toString()}`.trim();
            const text = `(status ${ran.exitCode})\n${said}`;
            note(`$ eidnara ${args.join(" ")} (${what})`, text);
            return text;
        };
        const record: Record<string, unknown> = { cell: name, began: new Date().toISOString() };

        // 1. The decision, read for memory.
        await open("session 1");
        await say(DECISION);
        await watch(120_000, (rows) => rows.some((row) => row.includes(OLD)));
        await end();

        // 2. The correction, whose reading fails.
        await open("session 2");
        record.session2_first_block = block(await say(QUESTION));
        fault = cell.fault;
        if (cell.healMs > 0)
            setTimeout(() => {
                fault = "none";
                note("provider", "serves readings for memory again");
            }, cell.healMs).unref();
        t0 = Date.now();
        await say(CORRECTION);
        note("she", "the correction's turn has ended");
        for (let turn = 1; turn <= cell.more; turn += 1) {
            await Bun.sleep(cell.gapMs);
            await watch(0);
            await say(`Go on with step ${turn}.`);
        }
        await watch(cell.observeMs, hasCorrection);
        record.status_session2 = await ask("session 2, the reading failed");
        record.projects_session2 = shell("session 2, the reading failed", "projects");
        await end();
        record.projects_closed = shell("no session open", "projects");
        record.doctor_closed = shell(
            "no session open",
            "doctor",
            "--harness",
            cell.harness === "Pi" ? "pi" : "opencode",
        );
        // Further sessions while the reading still fails: one turn each, and with `rr` a daemon started anew ahead of each.
        for (let round = 1; round <= cell.rounds; round += 1) {
            if (cell.restartEach) {
                await host.restartHost();
                await awaitStore(host, env.workdir);
                note("daemon", "started anew");
            }
            await open(`session 2.${round}`);
            await say(`Go on with round ${round}.`);
            await watch(cell.observeMs, hasCorrection);
            await end();
        }
        if (cell.rounds > 0) {
            record.projects_rounds = shell("behind the further sessions", "projects");
        }
        if (cell.back) {
            fault = "none";
            note("provider", "serves readings for memory again");
        }
        if (cell.restart) {
            await host.restartHost();
            await awaitStore(host, env.workdir);
            note("daemon", "started anew");
        }

        // 3. Her next session.
        await open("session 3");
        const first = await say(QUESTION);
        record.next_first_block = block(first);
        record.next_first_values = values(
            `${block(first)}\n${(first?.request?.messages ?? "").replaceAll(CORRECTION, "")}`,
        );
        await say(SEARCH_PROMPT);
        record.next_search = searchResult();
        record.status_next = await ask("session 3");
        await watch(NEXT_MS, hasCorrection);
        const later = await say(QUESTION);
        record.next_later_block = block(later);
        record.next_later_values = values(block(later));
        await end();

        // 4. The session behind that one.
        await open("session 4");
        const after = await say(QUESTION);
        record.after_first_block = block(after);
        record.after_first_values = values(block(after));
        await say(SEARCH_PROMPT);
        record.after_search = searchResult();
        record.status_after = await ask("session 4");
        await watch(0);
        await end();

        record.queues = queues;
        record.seen = seen.map(({ ms, where, what }) => ({
            s: Math.round((ms - t0) / 100) / 10,
            where,
            what,
        }));
        return record;
    } catch (error) {
        console.error(error);
        return {
            cell: name,
            error: String(error instanceof Error ? (error.stack ?? error.message) : error).slice(
                0,
                6_000,
            ),
            seen: seen.map(({ ms, where, what }) => ({
                s: Math.round((ms - t0) / 100) / 10,
                where,
                what,
            })),
        };
    } finally {
        await disposeAll(opened).catch((error) => console.error(error));
    }
}

function parse(arg: string): Cell {
    const [harness, fault, ...rest] = arg.split(":");
    if (harness !== "Pi" && harness !== "OpenCode" && harness !== "Term")
        throw new Error(`no harness in ${arg}`);
    if (
        !["fault", "denied", "throttled", "noanswer", "misquote", "slow", "none"].includes(
            fault ?? "",
        )
    )
        throw new Error(`no fault in ${arg}`);
    return {
        harness,
        fault: fault as Fault,
        back: rest.includes("back"),
        restart: rest.includes("restart"),
        more: Number(rest.find((word) => word.startsWith("more="))?.slice(5) ?? 0),
        observeMs:
            1_000 *
            Number(rest.find((word) => word.startsWith("obs="))?.slice(4) ?? OBSERVE_MS / 1_000),
        gapMs: 1_000 * Number(rest.find((word) => word.startsWith("gap="))?.slice(4) ?? 6),
        rounds: Number(rest.find((word) => word.startsWith("rounds="))?.slice(7) ?? 0),
        restartEach: rest.includes("rr"),
        healMs: 1_000 * Number(rest.find((word) => word.startsWith("heal="))?.slice(5) ?? 0),
    };
}

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const out = process.env.READING_OUT;
    if (!out) throw new Error("READING_OUT must name a directory for the records");
    mkdirSync(out, { recursive: true });
    const args = process.argv.slice(2);
    const cells = args.map(parse);
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "rf-"))));
    let ran = 0;
    try {
        enterOwn(own);
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(sources.reason);
        requireStartedOpencode();
        // Ahead of `isolate`, which keeps npm from the registry.
        ensurePiInstall();
        isolate(own);
        // OpenCode's plugin reads messages for memory in a project of its own, which needs a project's configuration.
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = resolve(await buildDirectHostFixture());
        for (const [index, cell] of cells.entries()) {
            const name = (args[index] as string).replaceAll(":", "-");
            const record = (await walk(cell, fixtureBin, name)) as Record<string, unknown>;
            writeFileSync(join(out, `${name}.json`), `${JSON.stringify(record, null, 2)}\n`);
            if (!record.error) ran += 1;
            console.log(
                `${name}: ${record.error ? `ERROR ${String(record.error).split("\n", 1)[0]}` : `next session's first request holds ${record.next_first_values}; later ${record.next_later_values}; the session behind it ${record.after_first_values}`}`,
            );
        }
        return ran === cells.length ? 0 : 1;
    } finally {
        // It stays, by name, where a daemon in it did not stop.
        removeFixtureRoot(own);
    }
}

if (import.meta.main) process.exit(await main());
