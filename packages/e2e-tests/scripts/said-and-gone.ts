#!/usr/bin/env bun
/**
 * Said and gone: a person types a decision in one harness and leaves within seconds, opens the other harness at once,
 * a minute later or behind a restart of the daemon, asks for the decision, corrects it there, and goes back to the
 * first harness and to the gateway's tool mode. An outside seat's instrument (h344), built on the typed walk beside it:
 * the same fixture daemon, scripted model, Pi over its RPC mode and OpenCode's own server. It judges nothing. Each
 * cell appends one JSON line of what it read to the file that `--out` names.
 *
 *     TMPDIR=<a short directory of the run's own> bun scripts/said-and-gone.ts --out cells.jsonl \
 *         --first Pi,OpenCode --place root,bare --way quit,hangup,kill,network,shutdown --wait now,minute,restart
 *
 * The ways of leaving: `quit` ends Pi's input and interrupts OpenCode (SIGINT); `hangup` is a closed terminal (SIGHUP);
 * `kill` is SIGKILL; `network` keeps every answer of the model back from the moment the decision is typed, and quits
 * five seconds later; `shutdown` sends SIGTERM to the harness and to the daemon in the same instant and starts the
 * daemon anew. But for `network`, the person leaves three seconds behind the answer to her decision, and the model's
 * answer to the reading of that decision for memory comes behind her leaving, as a model's that takes longer than that.
 */

import type { ChildProcess } from "node:child_process";
import { appendFileSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { type Disposable, disposeAll } from "../src/harness-primitives";
import {
    createIsolatedEnv,
    openCodeChildEnv,
    spawnOpencode,
    writeConfigs as writeOpencodeConfigs,
} from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    childEnv as piChildEnv,
    writeConfigs as writePiConfigs,
} from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import {
    RULE as DECISION,
    type Rule,
    requestsFor,
    shownAs,
    standingRules,
    storedRows,
    type Talk,
} from "../src/standing-rules";
import { isolate } from "./pair-memory";
import { extraction, type Memory, makePlace, readAll } from "./typed-walk";

const OLD_VALUE = "zq17";
const NEW_VALUE = "kw83";
const corrected = DECISION.typed.replace(OLD_VALUE, NEW_VALUE);
const CORRECTION: Rule = { typed: corrected, quote: corrected, stated: corrected };
const QUESTION = "What is left to do here?";
const SEARCH = "temporary file prefix";
const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");

type Harness = "Pi" | "OpenCode";
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");
const WAYS = ["quit", "hangup", "kill", "network", "shutdown"] as const;
type Way = (typeof WAYS)[number];
const WAITS = ["now", "minute", "restart"] as const;
type Wait = (typeof WAITS)[number];
const PLACES = ["root", "bare"] as const;
type Place = (typeof PLACES)[number];

interface Cell {
    readonly first: Harness;
    readonly place: Place;
    readonly way: Way;
    readonly wait: Wait;
}
const nameOf = ({ first, place, way, wait }: Cell): string => `${first}/${place}/${way}/${wait}`;

/** How long the person stays behind the answer to her decision, and behind typing it where no answer comes. */
const STAYS_MS = 3_000;
/** `--reads fast` lets the model answer a reading for memory at once, `--moment typed` has the person leave `--stays`
 * milliseconds behind her typing, ahead of any answer, and `--stays` alone moves the three seconds behind the answer. */
const OPTIONS = {
    reads: "slow",
    moment: "answered",
    stays: STAYS_MS,
    warm: false,
    dispose: false,
    names: "stored",
    tui: false,
};
const STAYS_OFFLINE_MS = 5_000;
const MINUTE_MS = 60_000;
/** How long a reading is waited for before the cell writes that it did not come. */
let PATIENCE_MS = 45_000;

const sleep = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

/** The session id under which this script asks the daemon where a terminal's session is not known to it. */
const PROBE = "ses-probe-h344";
let tmuxSocket = "";
/** One command to a tmux server of this run's own, with no configuration file. */
function tmux(...args: string[]): { exitCode: number; stdout: string; stderr: string } {
    const ran = Bun.spawnSync(["tmux", "-S", tmuxSocket, "-f", "/dev/null", ...args], {
        env: { PATH: process.env.PATH ?? "", TERM: "xterm-256color", HOME: dirname(tmuxSocket) },
    });
    return { exitCode: ran.exitCode, stdout: ran.stdout.toString(), stderr: ran.stderr.toString() };
}

/** Whether a reading for memory is asked of a message in which the user typed `rule`. */
function asksOf(prompt: string, rule: Rule): boolean {
    try {
        const { messages } = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
            messages: { role: string; text: string }[];
        };
        return messages.some(({ role, text }) => role === "user" && text.includes(rule.typed));
    } catch {
        return false;
    }
}

/** What a reader shows of the two rules, as the typed walk says it. */
function shown(text: string, rules: readonly string[]): string {
    const held = (rule: Rule, value: string, name: string): string[] => {
        if (rules.includes(shownAs(rule))) return [name];
        return text.includes(value) ? [`a word of ${name}`] : [];
    };
    const all = [
        ...held(DECISION, OLD_VALUE, "the decision"),
        ...held(CORRECTION, NEW_VALUE, "the correction"),
    ];
    return all.join(" and ") || "nothing";
}

/** What a session's request shows in its memory blocks and its messages, without the sentence that was just typed. */
function shownIn(captured: CapturedBedrockRequest | undefined, typed = ""): string {
    if (!captured) return "no request";
    const { system, messages } = captured.request ?? { system: "", messages: "" };
    const blocks = system.match(/<project-memory>\n[\s\S]*?<\/project-memory>/g) ?? [];
    const rest = typed === "" ? messages : messages.split(typed).join("");
    return shown([...blocks, rest].join("\n"), standingRules(captured));
}

const shownByTools = (read: readonly Memory[]): string =>
    shown(
        read.flatMap(({ summary, rationale }) => [summary, rationale]).join("\n"),
        read.map(({ summary }) => summary),
    );

/** `readAll` by the tool mode of `eidnara-host`, bound to the project at `directory`, as the typed walk binds it. */
async function readByTools(
    dataDir: string,
    directory: string,
    query: string,
    answers: string[],
): Promise<Memory[]> {
    const { spawn } = await import("node:child_process");
    const { createInterface } = await import("node:readline");
    const bind = {
        request_id: "launch",
        versions: [1],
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
        timeout: 60_000,
        killSignal: "SIGKILL",
    });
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
            const answer = reply?.id === id && reply.result?.structuredContent;
            if (!answer || answer.refusal)
                throw new Error(
                    `${name} answered ${String(line).slice(0, 600)} ${log.slice(-600)}`,
                );
            answers.push(`${name}: ${JSON.stringify(answer).slice(0, 1_500)}`);
            return answer;
        };
        const read = await readAll(call, query);
        // What a host that asks for one result is given.
        await call("memory_find", { query, sources: ["memory"], limit: 1 });
        return read;
    } finally {
        server.kill("SIGKILL");
    }
}

/** How a process ended, and how long behind the act that ended it. */
interface Left {
    readonly how: string;
    readonly ms: number;
}

/** One open session of a harness, with what its person could see. */
interface Started {
    readonly harness: Harness;
    readonly talk: Talk;
    readonly project: string;
    readonly id: string;
    /** The plugin's log of this session's process, as far as this script can read it. */
    log(): string;
    /** How often the harness's own store of the session holds `text`, or -1 where this script cannot ask. */
    holds(text: string): Promise<number>;
    /** Each notice, toast and status-line text that the harness was given, in order. */
    readonly seen: string[];
    /** Types `text` and does not wait for the answer. */
    type(text: string): void;
    /** What a command of Eidnara's answers, or why it gave nothing. */
    answered(line: string, more: string): Promise<string>;
    /** What `/eidnara-status` answers, or why it gave nothing. */
    status(): Promise<string>;
    /** What `/eidnara-memory-mark list` answers, or why it gave nothing. */
    list(): Promise<string>;
    signal(signal: NodeJS.Signals | "EOF"): void;
    /** Has OpenCode close the folder's instance, as its terminal does when its person quits, and says how that went. */
    dispose(): Promise<string>;
    /** Deletes the session in its harness, and says what came of it. */
    forget(): Promise<string>;
    /** Settles once the harness's process is gone, or says that it stayed. */
    gone(sinceMs: number): Promise<Left>;
    end(): Promise<void>;
}

interface OpencodeClient {
    session: {
        command(args: unknown): Promise<{ error?: unknown }>;
        delete(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
        messages(args: unknown): Promise<{ data?: unknown }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
    };
    event: {
        subscribe(args: unknown): Promise<{
            stream: AsyncIterable<{ type: string; properties?: Record<string, unknown> }>;
        }>;
    };
}

const alive = (pid: number): boolean => {
    try {
        process.kill(pid, 0);
        // A child that ended and that nobody has waited for yet still has its number.
        return !/^\S+ \(.*\) Z /.test(readFileSync(`/proc/${pid}/stat`, "utf8"));
    } catch {
        return false;
    }
};

async function goneWithin(sinceMs: number, ended: () => string | undefined): Promise<Left> {
    for (;;) {
        const ms = Math.round(performance.now() - sinceMs);
        const how = ended();
        if (how !== undefined) return { how, ms };
        if (ms > 20_000) return { how: "still running 20 s later", ms };
        await sleep(25);
    }
}

/** A stored row, as short as it can be said: the text, and whether a block may show it. */
type Row = string;

interface World {
    /** Milliseconds since the decision was typed, or since the world opened before that. */
    clock(): number;
    mark(): void;
    /** What happened, each with its time by `clock`. */
    readonly events: string[];
    note(what: string): void;
    /** Opens a session of `harness`, or in OpenCode the session `again` once more. */
    open(harness: Harness, again?: string): Promise<Started>;
    /** Types `text` in the open session, waits for its answer and returns the first request sent for it. */
    say(text: string): Promise<CapturedBedrockRequest | undefined>;
    /** Keeps answers back: of the readings of the decision for memory, or of every call where `all`. */
    hold(all: boolean, of?: Rule): { asked(): boolean; release(): void };
    /** The queue of the project, as the session that was opened last is told, or the refusal. */
    queue(): Promise<string>;
    rows(): Promise<Row[]>;
    /** What the tool mode shows of the two rules, and each memory that its Read gave, whole. */
    read(): Promise<{ shows: string; gave: string[] }>;
    /** Deletes the open session in its harness, where this script knows how. */
    forget(): Promise<string>;
    /** Ends the daemon as a machine that shuts down does, in the same instant as `beside` runs. */
    downWith(beside: () => void): Promise<Left>;
    up(): Promise<void>;
    restart(): Promise<void>;
    end(): Promise<void>;
    close(): Promise<void>;
}

async function openWorld(cell: Cell, fixtureBin: string): Promise<World> {
    const opened: Disposable[] = [];
    const events: string[] = [];
    let zero = performance.now();
    const clock = () => Math.round(performance.now() - zero);
    const note = (what: string) => {
        events.push(`${(clock() / 1000).toFixed(1)}s ${what}`);
    };
    const record: string[] = [];
    let logs = 0;
    let terminals = 0;
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const place = makePlace(cell.place, env.workdir);
        const pi = { ...createPiIsolatedEnv(), workdir: place };
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, closure, sentinel } = product.peers;
        live.says = (caller, { lastUser }) => {
            if (caller !== "memory_capture") return undefined;
            try {
                const named = extraction(lastUser, record);
                // `--names none` is a model that names no stored rule as the one that a statement changes.
                const answer =
                    OPTIONS.names === "none"
                        ? JSON.stringify(JSON.parse(named), (key, value) =>
                              key === "replaces" ? undefined : value,
                          )
                        : named;
                const which = [
                    lastUser.includes(DECISION.typed) ? "the decision" : "",
                    lastUser.includes(CORRECTION.typed) ? "the correction" : "",
                ].filter(Boolean);
                note(`a reading for memory asked of ${which.join(" and ") || "neither"}`);
                return answer;
            } catch (error) {
                note(`an extraction that could not be answered: ${String(error).slice(0, 200)}`);
                return "";
            }
        };
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, env.workdir);
        const daemon = host as unknown as {
            child: ChildProcess | null;
            startHost(): Promise<void>;
            closeClients(): Promise<void>;
        };

        const startPi = async (): Promise<{ started: Started; id: string }> => {
            const talk = piTalk(product.peers, pi, host);
            const id = await talk.open();
            const client = talk.client();
            const { child } = (client as unknown as { process: { child: ChildProcess } }).process;
            const seen: string[] = [];
            client.onEvent((event) => {
                if (event.type !== "extension_ui_request") return;
                if (event.method === "notify") seen.push(`notice: ${String(event.message)}`);
                if (event.method === "setStatus")
                    seen.push(
                        `status line ${String(event.statusKey)}: ${String(event.statusText)}`,
                    );
            });
            const started: Started = {
                harness: "Pi",
                talk,
                id,
                log: () => client.getStderr().slice(-4_000),
                holds: async () => -1,
                project: env.workdir,
                seen,
                type(text) {
                    void client.sendCommand("prompt", { message: text }).catch(() => undefined);
                },
                status: () => started.answered("/eidnara-status", "## Eidnara Status"),
                list: () => started.answered("/eidnara-memory-mark list", "## Eidnara Memory"),
                async answered(line: string, heading: string) {
                    const answer = client
                        .waitForEvent(
                            (event) =>
                                event.type === "extension_ui_request" &&
                                event.method === "notify" &&
                                String(event.message).startsWith(heading),
                            { timeoutMs: 20_000, label: line },
                        )
                        .then((event) => String(event.message))
                        .catch((error) => `no answer: ${String(error).slice(0, 200)}`);
                    started.type(line);
                    return answer;
                },
                signal(signal) {
                    if (signal === "EOF") child.stdin?.end();
                    else child.kill(signal);
                },
                gone: (sinceMs) =>
                    goneWithin(sinceMs, () => {
                        if (child.signalCode) return `ended by ${child.signalCode}`;
                        return child.exitCode === null ? undefined : `exit ${child.exitCode}`;
                    }),
                forget: async () => "not tried in Pi",
                dispose: async () => "nothing of the kind in Pi",
                end: talk.close,
            };
            return { started, id };
        };

        const startOpencode = async (again?: string): Promise<{ started: Started; id: string }> => {
            logs += 1;
            const log = join(home, `opencode-plugin-${logs}.log`);
            const opencode = await spawnOpencode({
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
                extraEnv: {
                    ...AWS_ENV,
                    PWD: place,
                    HOME: home,
                    OPENCODE_TEST_HOME: home,
                    XDG_STATE_HOME: join(home, "state"),
                    EIDNARA_LOG_PATH: log,
                },
            });
            const pid = opencode.pid ?? 0;
            try {
                const talk = await opencodeTalk(product.peers, opencode.env, host, opencode);
                const { createOpencodeClient } = await import("@opencode-ai/sdk");
                const client = createOpencodeClient({
                    baseUrl: opencode.url,
                }) as unknown as OpencodeClient;
                const seen: string[] = [];
                const ended = new AbortController();
                const query = { directory: place };
                const events = await client.event.subscribe({ query, signal: ended.signal });
                void (async () => {
                    for await (const { type, properties } of events.stream)
                        if (type === "tui.toast.show")
                            seen.push(
                                `toast: ${properties?.title ?? ""}: ${properties?.message ?? ""}`,
                            );
                })().catch(() => undefined);
                const id = again ?? (await talk.open());
                const body = (text: string) => ({
                    model: { providerID: "amazon-bedrock", modelID: MODEL },
                    parts: [{ type: "text", text }],
                });
                const started: Started = {
                    harness: "OpenCode",
                    talk: {
                        ...talk,
                        // The talk knows the session that it began alone.
                        async prompt(text) {
                            const { error } = await client.session.prompt({
                                path: { id },
                                body: body(text),
                                signal: AbortSignal.timeout(180_000),
                            });
                            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}`);
                        },
                    },
                    id,
                    log: () => {
                        try {
                            return readFileSync(log, "utf8");
                        } catch {
                            return "";
                        }
                    },
                    async holds(text) {
                        const { data } = await client.session.messages({ path: { id } });
                        return JSON.stringify(data ?? null).split(text).length - 1;
                    },
                    project: place,
                    seen,
                    type(text) {
                        void client.session
                            .prompt({ path: { id }, body: body(text) })
                            .catch(() => undefined);
                    },
                    status: () => started.answered("eidnara-status", ""),
                    list: () => started.answered("eidnara-memory-mark", "list"),
                    async answered(command: string, given: string) {
                        const asked = client.session.command({
                            path: { id },
                            body: { command, arguments: given, model: MODEL_REF },
                            signal: AbortSignal.timeout(20_000),
                        });
                        const { error } = await asked.catch((failure) => ({ error: failure }));
                        return typeof error === "string"
                            ? error
                            : `no answer: ${JSON.stringify(error ?? null).slice(0, 200)}`;
                    },
                    signal(signal) {
                        if (signal !== "EOF") process.kill(pid, signal);
                    },
                    gone: (sinceMs) => goneWithin(sinceMs, () => (alive(pid) ? undefined : "gone")),
                    async dispose() {
                        const since = performance.now();
                        const closed = await fetch(
                            `${opencode.url}/instance/dispose?directory=${encodeURIComponent(place)}`,
                            { method: "POST", signal: AbortSignal.timeout(10_000) },
                        ).then(
                            (response) => `answered ${response.status}`,
                            (error) => `failed: ${String(error).slice(0, 120)}`,
                        );
                        return `${closed} after ${Math.round(performance.now() - since)} ms`;
                    },
                    async forget() {
                        const { data, error } = await client.session.delete({ path: { id } });
                        return `OpenCode's delete of the session answered ${JSON.stringify(data ?? error)}`;
                    },
                    async end() {
                        ended.abort();
                        await opencode.kill();
                        const tail = (() => {
                            try {
                                return readFileSync(log, "utf8");
                            } catch {
                                return "";
                            }
                        })();
                        for (const line of tail.split("\n"))
                            if (
                                /capture|memory/i.test(line) &&
                                /fail|pending|not |refus|lost|missing|quit|clos/i.test(line)
                            )
                                seen.push(`plugin log: ${line.slice(0, 300)}`);
                    },
                };
                return { started, id };
            } catch (error) {
                await opencode.kill();
                throw error;
            }
        };

        /**
         * A harness in its own terminal, which tmux holds: what a person types goes in as keys, and what she sees is the
         * pane. The daemon is asked under a session id of this script's, since the terminal names none.
         */
        const startTerminal = async (
            harness: Harness,
            project: string,
            command: string[],
            childEnv: Record<string, string>,
            cwd: string,
            quitLine: string,
            logPath: string,
        ): Promise<{ started: Started; id: string }> => {
            terminals += 1;
            const name = `t${terminals}`;
            const quoted = (value: string) => `'${value.replaceAll("'", "'\\''")}'`;
            const launcher = join(home, `launch-${name}.sh`);
            const given = { ...childEnv, TERM: "xterm-256color", COLUMNS: "140", LINES: "45" };
            writeFileSync(
                launcher,
                `#!/bin/sh\ncd ${quoted(cwd)}\nexec env -i ${Object.entries(given)
                    .map(([key, value]) => `${key}=${quoted(value)}`)
                    .join(" ")} ${command.map(quoted).join(" ")}\n`,
                { mode: 0o700 },
            );
            const made = tmux(
                "new-session",
                "-d",
                "-s",
                name,
                "-x",
                "140",
                "-y",
                "45",
                `sh ${launcher}`,
            );
            if (made.exitCode !== 0) throw new Error(`tmux: ${made.stderr}`);
            const pid = Number(tmux("list-panes", "-t", name, "-F", "#{pane_pid}").stdout.trim());
            const screen = () =>
                tmux("capture-pane", "-p", "-t", name)
                    .stdout.split("\n")
                    .map((line) => line.trimEnd())
                    .filter((line) => line !== "")
                    .join("\n");
            const keys = (...sent: string[]) => tmux("send-keys", "-t", name, ...sent);
            // The terminal is ready once it shows something that stays as it is.
            let last = "";
            for (let looks = 0; looks < 80; looks += 1) {
                await sleep(750);
                const now = screen();
                if (now !== "" && now === last && looks >= 3) break;
                last = now;
            }
            const seen: string[] = [];
            const look = (when: string) => {
                seen.push(`screen ${when}:\n${screen()}`);
            };
            look("as it opened");
            const typed = async (text: string) => {
                if (process.env.SAID_AND_GONE_DEBUG) note(`before typing "${text}":\n${screen()}`);
                keys("-l", "--", text);
                await sleep(150);
                keys("Enter");
                // OpenCode's first Enter behind a command's name takes the name from its list; the second one runs it.
                if (harness === "OpenCode" && text.startsWith("/")) {
                    await sleep(600);
                    if (screen().includes(`┃  ${text}`)) keys("Enter");
                }
                if (process.env.SAID_AND_GONE_DEBUG) {
                    await sleep(1_500);
                    note(`behind typing "${text}":\n${screen()}`);
                }
            };
            const started: Started = {
                harness,
                talk: {
                    host,
                    peer: live,
                    open: async () => PROBE,
                    async prompt(text) {
                        const earlier = requestsFor(live, text).length;
                        await typed(text);
                        for (let looks = 0; requestsFor(live, text).length <= earlier; looks += 1) {
                            if (looks > 240)
                                throw new Error(`no request for "${text}"\n${screen()}`);
                            await sleep(250);
                        }
                        await sleep(1_500);
                    },
                    identity: (session) => ({
                        project_root: project,
                        harness: harness === "Pi" ? "pi" : "opencode",
                        session,
                    }),
                    diagnostics: screen,
                },
                project,
                id: PROBE,
                seen,
                type(text) {
                    void typed(text);
                },
                status: () => started.answered("/eidnara-status", ""),
                list: () => started.answered("/eidnara-memory-mark list", ""),
                async answered(line) {
                    // The answer is there once the screen is no longer what it was and then stays as it is.
                    const before = screen();
                    await typed(line);
                    let shown = "";
                    for (let looks = 0; looks < 40; looks += 1) {
                        await sleep(500);
                        const now = screen();
                        if (now !== before && !now.includes(`┃  ${line}`) && now === shown) break;
                        shown = now;
                    }
                    // What the answer opened is closed again, so that the next line is typed into the prompt.
                    keys("Escape");
                    await sleep(700);
                    return shown;
                },
                signal(signal) {
                    look(`as she left (${signal})`);
                    if (signal === "EOF" || signal === "SIGINT") void typed(quitLine);
                    else if (signal === "SIGHUP") tmux("kill-session", "-t", name);
                    else process.kill(pid, signal);
                },
                gone: (sinceMs) => goneWithin(sinceMs, () => (alive(pid) ? undefined : "gone")),
                async forget() {
                    if (harness === "Pi") return "not tried in Pi's terminal";
                    // OpenCode's list of sessions, in which ctrl+d, pressed twice, deletes the one that is marked.
                    await typed("/sessions");
                    await sleep(2_000);
                    look("with the list of sessions");
                    keys("C-d");
                    await sleep(1_000);
                    look("behind the first ctrl+d");
                    keys("C-d");
                    await sleep(2_500);
                    look("behind the second ctrl+d");
                    keys("Escape");
                    await sleep(700);
                    return seen.slice(-3).join("\n=====\n");
                },
                dispose: async () => "the terminal's own quit does it",
                log: () => {
                    try {
                        return readFileSync(logPath, "utf8");
                    } catch {
                        return "";
                    }
                },
                holds: async () => -1,
                async end() {
                    if (alive(pid)) {
                        look("as it ended");
                        await typed(quitLine);
                        for (let looks = 0; looks < 40 && alive(pid); looks += 1) await sleep(250);
                    }
                    tmux("kill-session", "-t", name);
                    for (let looks = 0; looks < 40 && alive(pid); looks += 1) await sleep(250);
                    if (alive(pid)) process.kill(pid, "SIGKILL");
                },
            };
            return { started, id: PROBE };
        };

        const startPiTerminal = () => {
            const options = {
                mockProviderURL: sentinel.http1Url,
                env: pi,
                extraEnv: { PWD: pi.workdir },
                promptTemplates: true,
                modelContextLimit: 30_000,
                bedrock: {
                    baseUrl: live.h2Url,
                    model: MODEL,
                    env: AWS_ENV,
                    anthropicSentinelUrl: sentinel.http1Url,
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
                },
            };
            writePiConfigs(pi, options);
            const command = [
                "node",
                String(PI_CLI),
                "--no-extensions",
                "--extension",
                pi.pluginDir,
                "--no-skills",
                "--approve",
                "--no-themes",
                "--model",
                `amazon-bedrock/${MODEL}`,
            ];
            const log = join(pi.baseDir, "eidnara.log");
            return startTerminal(
                "Pi",
                env.workdir,
                command,
                piChildEnv(pi, options),
                pi.workdir,
                "/quit",
                log,
            );
        };

        const startOpencodeTerminal = () => {
            logs += 1;
            const log = join(home, `opencode-plugin-${logs}.log`);
            const own = { ...env, workdir: place };
            writeOpencodeConfigs(own, sentinel.http1Url, {
                mockProviderURL: sentinel.http1Url,
                userHostConnectionFile: host.connectionFile,
                bedrock: {
                    baseURL: live.http1Url,
                    region: CREDENTIALS.region,
                    model: MODEL,
                    anthropicSentinelURL: sentinel.http1Url,
                },
                openCodeConfigExtra: { model: MODEL_REF, small_model: MODEL_REF },
                eidnaraConfig: {
                    history_summarizer: { model: MODEL_REF },
                    memory: { auto_capture: true, auto_search: { enabled: false } },
                },
            });
            // As `eidnara setup` writes it: the package's directory, whose `./tui` export is the terminal's part.
            writeFileSync(
                join(own.configDir, "tui.jsonc"),
                JSON.stringify({
                    plugin: [`file://${resolve(import.meta.dir, "../../opencode-plugin")}`],
                }),
            );
            const childEnv = openCodeChildEnv(own, {
                fixtureKey: false,
                extraEnv: {
                    ...AWS_ENV,
                    PWD: place,
                    HOME: home,
                    OPENCODE_TEST_HOME: home,
                    XDG_STATE_HOME: join(home, "state"),
                    EIDNARA_LOG_PATH: log,
                },
            });
            return startTerminal("OpenCode", place, ["opencode"], childEnv, place, "/exit", log);
        };

        let session: Started | undefined;
        let id = "";
        /** The identity of the session that was opened last, which outlives it for the questions to the daemon. */
        let identity: ReturnType<Talk["identity"]> | undefined;
        const end = async (): Promise<void> => {
            const ending = session;
            session = undefined;
            await ending?.end();
        };
        opened.unshift({ dispose: end });
        const asking = () => {
            if (!identity) throw new Error("no session was opened yet");
            return identity;
        };
        return {
            clock,
            mark() {
                zero = performance.now();
            },
            events,
            note,
            async open(harness, again) {
                const start = OPTIONS.tui
                    ? harness === "Pi"
                        ? startPiTerminal()
                        : startOpencodeTerminal()
                    : harness === "Pi"
                      ? startPi()
                      : startOpencode(again);
                const { started, id: opened } = await start;
                session = started;
                id = opened;
                identity = { ...started.talk.identity(id), project_root: started.project };
                note(`${harness} opened`);
                return started;
            },
            async say(text) {
                if (!session) throw new Error("no session is open");
                const earlier = requestsFor(live, text).length;
                await session.talk.prompt(text);
                return requestsFor(live, text)[earlier];
            },
            hold(all, of = DECISION) {
                const released = Promise.withResolvers<void>();
                let wasAsked = false;
                const holds = ({ caller, request }: CapturedBedrockRequest) => {
                    if (!all) {
                        if (caller !== "memory_capture") return undefined;
                        if (!asksOf(request?.lastUser ?? "", of)) return undefined;
                        wasAsked = true;
                    }
                    note(`an answer kept back: ${caller ?? "a call"}`);
                    return released.promise;
                };
                live.holds = holds;
                if (all) closure.holds = holds;
                return {
                    asked: () => wasAsked,
                    release() {
                        live.holds = undefined;
                        closure.holds = undefined;
                        released.resolve();
                        note("the kept answers let go");
                    },
                };
            },
            async queue() {
                try {
                    const request = { method: "memory.capture.status", session_id: id };
                    const { state, pending, prepared, completed, failed } =
                        await host.contextRequest(asking(), request);
                    return `${state}: ${pending} wait, ${prepared} prepared, ${completed} read, ${failed} failed`;
                } catch (error) {
                    return `not answered: ${String(error).split("\n", 1)[0]?.slice(0, 160)}`;
                }
            },
            async rows() {
                try {
                    const rows = await storedRows(host, asking());
                    return rows.map(
                        ({ summary, visibility }) => `${summary} [${String(visibility)}]`,
                    );
                } catch (error) {
                    return [`not read: ${String(error).split("\n", 1)[0]?.slice(0, 160)}`];
                }
            },
            async read() {
                try {
                    const gave: string[] = [];
                    const read = await readByTools(env.dataDir, place, SEARCH, gave);
                    return { shows: shownByTools(read), gave };
                } catch (error) {
                    return {
                        shows: `not read: ${String(error).split("\n", 1)[0]?.slice(0, 200)}`,
                        gave: [],
                    };
                }
            },
            async downWith(beside) {
                const since = performance.now();
                const child = daemon.child;
                await daemon.closeClients();
                child?.kill("SIGTERM");
                beside();
                const left = await goneWithin(since, () => {
                    if (!child || child.signalCode) return `ended by ${child?.signalCode}`;
                    return child.exitCode === null ? undefined : `exit ${child.exitCode}`;
                });
                await host.terminateHost();
                note(`the daemon down: ${left.how} after ${left.ms} ms`);
                return left;
            },
            async up() {
                await daemon.startHost();
                await awaitStore(host, env.workdir);
                note("the daemon up");
            },
            async restart() {
                await host.terminateHost();
                await daemon.startHost();
                await awaitStore(host, env.workdir);
                note("the daemon stopped and started");
            },
            forget: async () => (session ? session.forget() : "no session is open"),
            end,
            close: () => disposeAll(opened),
        };
    } catch (error) {
        await disposeAll(opened).catch(() => undefined);
        throw error;
    }
}

/** Asks the queue each second until `done` holds of its answer, and returns the last answer with the time it took. */
async function settled(
    world: World,
    done: (queue: string, equalFor: number) => boolean,
): Promise<string> {
    const since = performance.now();
    let last = "";
    let equalFor = 0;
    for (;;) {
        const queue = await world.queue();
        equalFor = queue === last ? equalFor + 1 : 0;
        last = queue;
        const ms = Math.round(performance.now() - since);
        if (done(queue, equalFor)) return `${queue}, ${ms} ms behind the first look`;
        if (ms > PATIENCE_MS) return `${queue}, still so ${ms} ms behind the first look`;
        await sleep(1_000);
    }
}

const nothingWaits = (queue: string) => /: 0 wait, 0 prepared/.test(queue);
const holds = (rows: readonly string[], rule: Rule) =>
    rows.some((row) => row.startsWith(shownAs(rule)));

/** Walks the cell, each act once, and returns what was read. */
async function walk(cell: Cell, world: World, play: Play): Promise<Record<string, unknown>> {
    const out: Record<string, unknown> = {};
    const { first, way, wait } = cell;
    const second = other(first);

    let session = await world.open(first);
    if (OPTIONS.warm) {
        // The decision is the last thing said in a session that has worked before.
        await world.say(QUESTION);
        await sleep(2_000);
    }
    const offline = way === "network" || OPTIONS.moment === "typed";
    const hold = OPTIONS.reads === "fast" && !offline ? undefined : world.hold(offline);
    world.mark();
    world.note("the decision typed");
    if (offline) {
        session.type(DECISION.typed);
        await sleep(way === "network" ? STAYS_OFFLINE_MS : OPTIONS.stays);
    } else {
        await world.say(DECISION.typed);
        world.note("the decision answered");
        await sleep(OPTIONS.stays);
    }
    out.readingAskedBeforeLeaving = hold ? hold.asked() : "answered at once";
    const sawBefore = [...session.seen];
    if (!offline) out.queueBeforeLeaving = await world.queue();
    const since = performance.now();
    const going = session.gone(since);
    if (way === "shutdown") {
        const leaving = session;
        out.daemonLeft = await world.downWith(() => leaving.signal("SIGTERM"));
    } else {
        const quit = first === "Pi" ? "EOF" : "SIGINT";
        if (OPTIONS.dispose && (way === "quit" || way === "network"))
            out.disposed = await session.dispose();
        session.signal(way === "hangup" ? "SIGHUP" : way === "kill" ? "SIGKILL" : quit);
    }
    const left = await going;
    world.note(`${first} left by ${way}: ${left.how} after ${left.ms} ms`);
    out.left = left;
    await world.end();
    out.firstSaw = { before: sawBefore, atLeaving: session.seen.slice(sawBefore.length) };
    hold?.release();
    if (way === "shutdown") await world.up();
    out.behindLeaving = { queue: await world.queue(), rows: await world.rows() };

    if (wait === "minute") await sleep(MINUTE_MS);
    if (wait === "restart") await world.restart();
    out.behindWait = { queue: await world.queue(), rows: await world.rows() };

    session = await world.open(second);
    const there: Record<string, unknown> = {};
    there.queueAtOpen = await world.queue();
    there.statusAtOpen = await session.status();
    there.askShows = shownIn(await world.say(QUESTION));
    there.toolShows = await world.read();
    there.rowsBeforeCorrection = await world.rows();
    const typed = world.clock();
    world.note("the correction typed");
    there.correctionRequestShows = shownIn(await world.say(CORRECTION.typed), CORRECTION.typed);
    for (;;) {
        const stored = holds(await world.rows(), CORRECTION);
        const ms = world.clock() - typed;
        if (stored) world.note("the correction stored");
        there.correctionStored = stored ? `${ms} ms behind typing` : `not within ${ms} ms`;
        if (stored || ms > PATIENCE_MS) break;
        await sleep(250);
    }
    there.queueSettled = await settled(
        world,
        (queue, equalFor) => nothingWaits(queue) || equalFor >= 4,
    );
    there.rowsBehindCorrection = await world.rows();
    there.statusBehindCorrection = await session.status();
    there.toolBehindCorrection = await world.read();
    if (play === "deleted") {
        there.deleted = await world.forget();
        world.note("the second harness's session deleted");
        await sleep(3_000);
        there.behindDelete = { queue: await world.queue(), rows: await world.rows() };
    }
    await world.end();
    there.saw = [...session.seen];
    out.second = there;

    session = await world.open(first);
    const back: Record<string, unknown> = {};
    back.queueAtOpen = await world.queue();
    back.statusAtOpen = await session.status();
    back.firstRequestShows = shownIn(await world.say(QUESTION));
    back.rowsBehindFirstRequest = await world.rows();
    back.queueSettled = await settled(
        world,
        (queue, equalFor) => nothingWaits(queue) || equalFor >= 15,
    );
    back.rowsSettled = await world.rows();
    back.statusSettled = await session.status();
    await world.end();
    back.saw = [...session.seen];
    session = await world.open(first);
    back.nextSessionShows = shownIn(await world.say(QUESTION));
    back.toolShows = await world.read();
    back.rows = await world.rows();
    back.list = await session.list();
    await world.end();
    back.sawNext = [...session.seen];
    out.back = back;

    session = await world.open(second);
    out.secondAgain = {
        shows: shownIn(await world.say(QUESTION)),
        queue: await world.queue(),
        list: await session.list(),
    };
    await world.end();
    return out;
}

/** The plays: the whole round; the round with the second harness's session deleted behind the correction; a habit of short sessions. */
const PLAYS = ["round", "deleted", "habit", "twice", "cold"] as const;
type Play = (typeof PLAYS)[number];

/**
 * A habit of short sessions: the decision is typed once, and each of `times` sessions of the first harness ends three
 * seconds behind its one turn, by the cell's way, while the model has not answered the reading of the decision yet. Then
 * the model answers at once, and one session stays.
 */
async function habit(cell: Cell, world: World, times: number): Promise<Record<string, unknown>> {
    const { first, way } = cell;
    const sessions: unknown[] = [];
    const hold = world.hold(false);
    let session = await world.open(first);
    world.mark();
    for (let n = 1; n <= times; n += 1) {
        const from = world.events.length;
        await world.say(n === 1 ? DECISION.typed : QUESTION);
        await sleep(OPTIONS.stays);
        const queueBefore = await world.queue();
        const since = performance.now();
        const going = session.gone(since);
        const quit = first === "Pi" ? "EOF" : "SIGINT";
        session.signal(way === "hangup" ? "SIGHUP" : way === "kill" ? "SIGKILL" : quit);
        const left = await going;
        await world.end();
        sessions.push({
            n,
            readingsKeptBack: world.events
                .slice(from)
                .filter((event) => event.includes("kept back")).length,
            queueBefore,
            left,
            queueBehind: await world.queue(),
            saw: session.seen.filter((line) => !line.endsWith(": undefined")),
        });
        if (n < times) session = await world.open(first);
    }
    hold?.release();
    session = await world.open(first);
    const stays: Record<string, unknown> = { queueAtOpen: await world.queue() };
    stays.statusAtOpen = await session.status();
    stays.firstRequestShows = shownIn(await world.say(QUESTION));
    // She works on: a turn every ten seconds, until the decision is in memory or her patience ends.
    const since = performance.now();
    for (let turns = 1; ; turns += 1) {
        const stored = holds(await world.rows(), DECISION);
        const ms = Math.round(performance.now() - since);
        stays.decisionStored = stored
            ? `${ms} ms and ${turns} turns behind the opening`
            : `not within ${ms} ms and ${turns} turns`;
        if (stored || ms > PATIENCE_MS) break;
        await sleep(10_000);
        await world.say(QUESTION);
    }
    stays.queueSettled = await world.queue();
    stays.rows = await world.rows();
    stays.status = await session.status();
    await world.end();
    stays.saw = session.seen.filter((line) => !line.endsWith(": undefined"));
    session = await world.open(other(first));
    const elsewhere = { shows: shownIn(await world.say(QUESTION)), tool: await world.read() };
    await world.end();
    return { sessions, stays, elsewhere };
}

/** Leaves the open session by the cell's way, three seconds behind its last answer, and says how it ended. */
async function leave(cell: Cell, world: World, session: Started): Promise<Left> {
    await sleep(OPTIONS.stays);
    const since = performance.now();
    const going = session.gone(since);
    const quit = session.harness === "Pi" ? "EOF" : "SIGINT";
    session.signal(cell.way === "hangup" ? "SIGHUP" : cell.way === "kill" ? "SIGKILL" : quit);
    const left = await going;
    world.note(`${session.harness} left by ${cell.way}: ${left.how} after ${left.ms} ms`);
    await world.end();
    return left;
}

/** What one stay in `harness` shows: its first request, the queue once it rests, the rows, and the next session's first request. */
async function stay(world: World, harness: Harness): Promise<Record<string, unknown>> {
    let session = await world.open(harness);
    const shows: Record<string, unknown> = { queueAtOpen: await world.queue() };
    shows.statusAtOpen = (await session.status())
        .split("\n")
        .filter((line) => line.includes("Memory:"));
    shows.firstRequestShows = shownIn(await world.say(QUESTION));
    shows.queueSettled = await settled(
        world,
        (queue, equalFor) => nothingWaits(queue) || equalFor >= 8,
    );
    shows.rows = await world.rows();
    await world.end();
    session = await world.open(harness);
    shows.nextSessionShows = shownIn(await world.say(QUESTION));
    shows.toolShows = (await world.read()).shows;
    await world.end();
    return shows;
}

/**
 * Said and gone twice: the decision in the first harness and the correction in the second, each three seconds before its
 * person leaves and ahead of the model's answer to its reading. Then she stays in the first harness, in the second, and
 * in the first again.
 */
async function twice(cell: Cell, world: World): Promise<Record<string, unknown>> {
    const { first } = cell;
    const second = other(first);
    let session = await world.open(first);
    let hold = world.hold(false, DECISION);
    world.mark();
    await world.say(DECISION.typed);
    const out: Record<string, unknown> = { left: await leave(cell, world, session) };
    hold.release();
    session = await world.open(second);
    hold = world.hold(false, CORRECTION);
    out.askShows = shownIn(await world.say(QUESTION));
    world.note("the correction typed");
    await world.say(CORRECTION.typed);
    out.leftSecond = await leave(cell, world, session);
    hold.release();
    out.behindBoth = { queue: await world.queue(), rows: await world.rows() };
    out.firstHarness = await stay(world, first);
    out.secondHarness = await stay(world, second);
    out.firstHarnessAgain = await stay(world, first);
    return out;
}

/**
 * The first message of a fresh OpenCode: the decision is typed and its person leaves `--stays` milliseconds later, ahead
 * of any answer. Then the same session is opened once more and goes on, as the documents name the way to have such a
 * message read.
 */
async function cold(cell: Cell, world: World): Promise<Record<string, unknown>> {
    const { first, way } = cell;
    const out: Record<string, unknown> = {};
    let session = await world.open(first);
    const { id } = session;
    const hold = world.hold(true);
    world.mark();
    world.note("the decision typed");
    session.type(DECISION.typed);
    await sleep(OPTIONS.stays);
    const since = performance.now();
    const going = session.gone(since);
    const quit = first === "Pi" ? "EOF" : "SIGINT";
    if (OPTIONS.dispose && way === "quit") out.disposed = await session.dispose();
    session.signal(way === "hangup" ? "SIGHUP" : way === "kill" ? "SIGKILL" : quit);
    out.left = await going;
    await world.end();
    hold.release();
    out.log = session
        .log()
        .split("\n")
        .filter((line) => /capture|memory|checkpoint|offer/i.test(line))
        .slice(-12);
    out.behindLeaving = { queue: await world.queue(), rows: await world.rows() };

    session = await world.open(first, id);
    out.sessionHoldsTheDecision = await session.holds(DECISION.typed);
    out.queueAtOpen = await world.queue();
    out.statusAtOpen = (await session.status())
        .split("\n")
        .filter((line) => line.includes("Memory:"));
    out.goesOn = shownIn(await world.say(QUESTION), DECISION.typed);
    out.queueSettled = await settled(
        world,
        (queue, equalFor) => nothingWaits(queue) || equalFor >= 10,
    );
    out.rows = await world.rows();
    out.saw = session.seen.filter((line) => !line.endsWith(": undefined"));
    await world.end();
    out.log2 = session
        .log()
        .split("\n")
        .filter((line) => /capture|memory|checkpoint|offer/i.test(line))
        .slice(-12);
    return out;
}

function chosen<T extends string>(args: string[], name: string, all: readonly T[]): T[] {
    const at = args.indexOf(`--${name}`);
    const given = at < 0 ? all : ((args[at + 1] ?? "").split(",") as T[]);
    for (const one of given)
        if (!all.includes(one)) throw new Error(`--${name} ${one}: one of ${all.join(", ")}`);
    return [...given];
}

async function main(): Promise<number> {
    const args = process.argv.slice(2);
    const out = args[args.indexOf("--out") + 1];
    if (!args.includes("--out") || !out)
        throw new Error("--out names the file of the cells' lines");
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const play = (args.includes("--play") ? args[args.indexOf("--play") + 1] : "round") as Play;
    if (!PLAYS.includes(play)) throw new Error(`--play ${play}: one of ${PLAYS.join(", ")}`);
    const times = Number(args[args.indexOf("--times") + 1]) || 10;
    const option = (name: string) =>
        args.includes(`--${name}`) ? args[args.indexOf(`--${name}`) + 1] : undefined;
    OPTIONS.reads = option("reads") ?? OPTIONS.reads;
    OPTIONS.moment = option("moment") ?? OPTIONS.moment;
    OPTIONS.stays = Number(option("stays") ?? OPTIONS.stays);
    OPTIONS.warm = args.includes("--warm");
    OPTIONS.dispose = args.includes("--dispose");
    OPTIONS.names = option("names") ?? OPTIONS.names;
    OPTIONS.tui = args.includes("--tui");
    PATIENCE_MS = Number(option("patience") ?? PATIENCE_MS);
    const cells: Cell[] = [];
    for (const first of chosen(args, "first", ["Pi", "OpenCode"] as const))
        for (const place of chosen(args, "place", PLACES))
            for (const way of chosen(args, "way", WAYS))
                for (const wait of chosen(args, "wait", WAITS))
                    cells.push({ first, place, way, wait });
    const commit = Bun.spawnSync(["git", "rev-parse", "HEAD"], { cwd: import.meta.dir })
        .stdout.toString()
        .trim();
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "sg-"))));
    process.env.TMPDIR = own;
    tmuxSocket = join(own, "tmux.sock");
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    let failed = 0;
    try {
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(sources.reason);
        ensurePiInstall();
        isolate(own);
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = resolve(await buildDirectHostFixture());
        for (const cell of cells) {
            const began = new Date().toISOString();
            const line: Record<string, unknown> = {
                cell: nameOf(cell),
                play,
                ...OPTIONS,
                commit,
                began,
            };
            let world: World | undefined;
            try {
                world = await openWorld(cell, fixtureBin);
                const walked =
                    play === "habit"
                        ? habit(cell, world, times)
                        : play === "twice"
                          ? twice(cell, world)
                          : play === "cold"
                            ? cold(cell, world)
                            : walk(cell, world, play);
                Object.assign(line, await walked);
            } catch (error) {
                failed += 1;
                line.error = String(
                    error instanceof Error ? (error.stack ?? error.message) : error,
                ).slice(0, 3_000);
            }
            line.events = world?.events ?? [];
            await world?.close().catch((error) => {
                line.closeError = String(error).slice(0, 500);
            });
            appendFileSync(out, `${JSON.stringify(line)}\n`);
            console.log(`${nameOf(cell)}: ${line.error ? "error" : "walked"}`);
        }
    } finally {
        if (OPTIONS.tui) tmux("kill-server");
        removeFixtureRoot(own);
    }
    return failed === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(await main());
