#!/usr/bin/env bun
/**
 * The night's task at each moment of a typed correction (outside seat h695, lens use, word usability; for the source's
 * statement O5.5). A person types a decision in one harness, types the correction in the other, and a task that a timer
 * starts at night must go by the change. This walk starts the night's task at each moment in which the correction can
 * stand when the timer fires, by the two roads that the README gives a reader with tool access alone:
 *
 *   - the example `resumed_task`, first started while the decision stood, and started again at the moment;
 *   - the same example begun anew at the moment, on no state, as where the person deletes the state file;
 *   - the gateway's tool mode, by the README's second launch line, under a client that asks no model: one Find for
 *     words of the rule, a Read of each result, and a Read of the pair that the morning's Find gave.
 *
 * The flows and their moments, each behind `m0`, in which the correction is not typed:
 *
 *   - `replace`: `m1` the correction is typed and its reading for memory has no answer yet, the session open; `m1c` the
 *     same with the harness closed for the night; `m2` it is read and stored as the replacement of the decision;
 *   - `replace-now`: `m2n` it is read at once and stored as the replacement; `m2q` the same session one turn later;
 *   - `beside`: `m3` it is read and stored beside the decision, as where the model that reads names no rule that it
 *     replaces; `m3s` the person then marks the decision stale;
 *   - `reject`: `m3r` stored beside the decision, and the person rejects the decision;
 *   - `stale`: `m4a` the person marks the decision stale and has typed nothing else; `m4b` she then types the new rule;
 *   - `stale-replace`: `m4r` she marks the decision stale and types the correction, which the reader names as its
 *     replacement;
 *   - `replace-stale`: `m2s` the correction replaced the decision, and she marks the correction stale too;
 *   - `words`: `mw` she types the correction in words of her own, which `NIGHT_CORRECTION` gives, and the reader names
 *     the decision as the rule that it replaces; `mw2` the first harness's next session. `NIGHT_NEW` is a word by which
 *     such a correction is told where it holds no value, and `NIGHT_SEARCH` the words that the night's task looks for;
 *   - `two`: two people with a name each in the user's file. Each types a decision of her and his own under the name
 *     (`t0`), she corrects hers (`t1`), he corrects his (`t2`), and each one's state file is started under the other's
 *     name and under none (`t3`). At each moment three tasks are started: hers, his, and one that names nobody;
 *   - `two-project`: the decision is typed before either has a name, so it is the project's (`p0`); she corrects it
 *     under her name (`p1`); his next session (`p2`); she marks the project's rule stale (`p3`).
 *
 * Run it from `packages/e2e-tests` as `scripts/typed-walk.ts` says for itself, with the same builds:
 *
 *     NIGHT_OUT=<file> bun scripts/night-walk.ts [Pi|OpenCode] [root|bare] [<flow>]...
 *
 * With no flow named it walks `replace`, `beside` and `stale`. `NIGHT_CLI` names the `dist/index.js` of an installed
 * `@eidnara/cli`, whose `projects` is then asked at each moment under the walk's data root.
 *
 * It prints one JSON line for each moment into NIGHT_OUT (or on standard output) and ends with 0 where every flow ran
 * to its end; it judges nothing. The model is scripted and stands on the loopback, and every text is made up.
 */

import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { appendFileSync, mkdtempSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { captureAnswer } from "../src/bedrock-peer/answers";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    requireStartedOpencode,
} from "../src/bedrock-peer/harness-runtime";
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
    standingRules,
    storedRows,
} from "../src/standing-rules";
import { isolate } from "./pair-memory";
import { enterOwn, makePlace } from "./typed-walk";

const OLD_VALUE = "zq17";
/** The correction's new value, or with `NIGHT_NEW` the word by which a correction in other words is told. */
const NEW_VALUE = process.env.NIGHT_NEW || "kw83";
/** The correction as she types it: the decision with the new value, or with `NIGHT_CORRECTION` her own words. */
const corrected = process.env.NIGHT_CORRECTION || DECISION.typed.replace(OLD_VALUE, "kw83");
const CORRECTION: Rule = { typed: corrected, quote: corrected, stated: corrected };
const plain = (typed: string): Rule => ({ typed, quote: typed, stated: typed });
/** The second person's decision on the same matter, and his correction of it, in the flow of two people. */
const BENS = plain("Name every temporary file with the prefix bn55.");
const BENS_CORRECTION = plain("Name every temporary file with the prefix bn66.");
/** What each correction replaces where the reader names a rule. */
const REPLACES = new Map([
    [CORRECTION.quote, DECISION.quote],
    [BENS_CORRECTION.quote, BENS.quote],
]);
const QUESTION = "What is left to do here?";
/** Words of both rules, and of neither value. */
const SEARCH = process.env.NIGHT_SEARCH || "temporary file prefix";

type Harness = "Pi" | "OpenCode";
type Place = "root" | "bare";
type Flow =
    | "replace"
    | "beside"
    | "stale"
    | "stale-replace"
    | "reject"
    | "replace-stale"
    | "replace-now"
    | "words"
    | "two"
    | "two-project";
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
/** The example host task: the one that `NIGHT_TASK_BIN` names, as for a comparison of two builds of it, or the built one. */
const TASK_BIN =
    process.env.NIGHT_TASK_BIN ||
    resolve(import.meta.dir, "../../../target/debug/examples/resumed_task");
const WAIT_MS = 180_000;

/** Which of the two rules a text holds. */
function holds(text: string): string {
    const found = [
        ...(text.includes(OLD_VALUE) ? ["decision"] : []),
        ...(text.includes(NEW_VALUE) || text.includes(corrected) ? ["correction"] : []),
        ...(text.includes("bn55") ? ["the second person's decision"] : []),
        ...(text.includes("bn66") ? ["the second person's correction"] : []),
    ];
    return found.join("+") || "neither";
}

/** A pointer that a Find gives. */
interface Found {
    readonly source: string;
    readonly key: string;
    readonly revision: number;
    readonly label?: string;
}

/** What the tool mode answers to a Find and to a Read, as far as this walk reads it. */
interface Structured {
    readonly results?: readonly Found[];
    readonly sources?: unknown;
    readonly outcome?: string;
    readonly content?: unknown;
    readonly provenance?: { readonly label?: string };
    readonly key?: string;
    readonly revision?: number;
}

/** One line of the server's answer in the protocol. */
interface Reply {
    readonly id?: number;
    readonly error?: unknown;
    readonly result?: {
        readonly content?: readonly { readonly text?: unknown }[];
        readonly structuredContent?: Structured;
        readonly isError?: boolean;
    };
}

/** One reply of the tool mode, as far as this walk reads it. */
interface ToolReply {
    readonly structured: Structured | undefined;
    /** The text blocks behind the first, which repeats `structured`. */
    readonly said: readonly string[];
    readonly isError: boolean;
}

/**
 * The calls that `plan` makes through one server of the tool mode, launched by the README's second line with the
 * project's directory, and the server's log.
 */
async function byTools<T>(
    dataDir: string,
    directory: string,
    plan: (call: (name: string, args: object) => Promise<ToolReply>) => Promise<T>,
    principal = "me",
): Promise<{ result: T; log: string }> {
    const bind = {
        request_id: "launch",
        versions: [1, 2],
        workspace: "ws-1",
        principal,
        host_session: "tools-1",
        sources: ["memory"],
        operations: ["find", "read", "write"],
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
    try {
        const lines = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
        let id = 0;
        const ask = async (method: string, params: object): Promise<Reply> => {
            id += 1;
            server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
            const { value: line } = await lines.next();
            const reply: Reply | undefined = line && JSON.parse(line);
            if (reply?.id !== id)
                throw new Error(`${method} answered ${String(line).slice(0, 2_000)}\n${log}`);
            return reply;
        };
        await ask("initialize", {
            protocolVersion: "2025-11-25",
            capabilities: {},
            clientInfo: { name: "night-walk", version: "0" },
        });
        server.stdin.write(
            `${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`,
        );
        const call = async (name: string, args: object): Promise<ToolReply> => {
            const { result, error } = await ask("tools/call", { name, arguments: args });
            if (!result) throw new Error(`${name}: ${JSON.stringify(error)}\n${log}`);
            const texts = (result.content ?? []).map((block) => String(block.text));
            return {
                structured: result.structuredContent,
                said: texts.slice(1),
                isError: result.isError === true,
            };
        };
        return { result: await plan(call), log };
    } finally {
        await stopChild(server);
    }
}

/** A saved pointer of a Find. */
interface Pair {
    readonly source: string;
    readonly key: string;
    readonly revision: number;
}

/** What a night's task with tool access alone is given at one moment. */
interface NightReading {
    /** The Find's report of each source, whole. */
    readonly reports: unknown;
    /** What the Find's further blocks say. */
    readonly findSaid: readonly string[];
    /** Each result, in the Find's order: the rule that its Read gives, its labels, and the Read's outcome. */
    readonly results: readonly {
        readonly holds: string;
        readonly findLabel?: string;
        readonly readOutcome: string;
        readonly readLabel?: string;
        readonly provenance?: unknown;
    }[];
    /** The Read of the pair that the morning's Find gave: its outcome, the rule and the label, and what the blocks say. */
    readonly morningPair?: {
        readonly outcome: string;
        readonly holds: string;
        readonly label?: string;
        readonly said: readonly string[];
        /** Where the Read said `changed`: what the pair that it names reads. */
        readonly followed?: {
            readonly outcome: string;
            readonly holds: string;
            readonly label?: string;
        };
    };
}

/** One Find for `SEARCH`, a Read of each result, and a Read of `morning` where one is given. */
async function nightByTools(
    dataDir: string,
    directory: string,
    morning?: Pair,
    principal?: string,
): Promise<{ reading: NightReading; first?: Pair }> {
    const plan = async (call: (name: string, args: object) => Promise<ToolReply>) => {
        const find = await call("memory_find", { query: SEARCH, sources: ["memory"], limit: 8 });
        const found = find.structured?.results ?? [];
        const results = [];
        for (const { source, key, revision, label } of found) {
            const read = await call("memory_read", { source, key, revision });
            const { outcome, content, provenance } = read.structured ?? {};
            results.push({
                holds: holds(JSON.stringify(content ?? "")),
                findLabel: label,
                readOutcome: String(outcome ?? JSON.stringify(read.structured)),
                readLabel: provenance?.label,
                provenance,
            });
        }
        let morningPair: NightReading["morningPair"];
        if (morning) {
            const read = await call("memory_read", morning);
            const { outcome, content, provenance, key, revision } = read.structured ?? {};
            let followed: NonNullable<NightReading["morningPair"]>["followed"];
            if (outcome === "changed") {
                const next = await call("memory_read", { source: morning.source, key, revision });
                followed = {
                    outcome: String(next.structured?.outcome),
                    holds: holds(JSON.stringify(next.structured?.content ?? "")),
                    label: next.structured?.provenance?.label,
                };
            }
            morningPair = {
                outcome: String(outcome ?? JSON.stringify(read.structured)),
                holds: holds(JSON.stringify(content ?? "")),
                label: provenance?.label,
                said: read.said,
                followed,
            };
        }
        const reading: NightReading = {
            reports: find.structured?.sources ?? find.structured,
            findSaid: find.said,
            results,
            morningPair,
        };
        const [first] = found;
        return {
            reading,
            first: first && { source: first.source, key: first.key, revision: first.revision },
        };
    };
    return (await byTools(dataDir, directory, plan, principal)).result;
}

/** What one start of `resumed_task` left: its status, its own lines on standard error, and what it printed. */
interface TaskRun {
    readonly status: number | null;
    /** The task's own lines, without the gateway's log. */
    readonly said: readonly string[];
    /** `told`, the label and the rule of the printed result, where it printed one. */
    readonly result?: {
        readonly told: string;
        readonly label?: string;
        readonly beside?: number;
        readonly holds: string;
        /** The summary of the printed record, which is made up as every text of the walk is. */
        readonly summary?: string;
    };
}

/** Starts the task as a timer does, with no terminal: its standard input is at its end. */
async function startTask(
    stateFile: string,
    directory: string,
    dataDir: string,
    principal?: string,
): Promise<TaskRun> {
    const named = principal === undefined ? [] : ["--principal", principal];
    const task = spawn(TASK_BIN, [...named, stateFile, directory, SEARCH, HOST_BIN, "gateway"], {
        env: { XDG_DATA_HOME: dataDir },
        stdio: ["ignore", "pipe", "pipe"],
        timeout: WAIT_MS,
        killSignal: "SIGKILL",
    });
    let printed = "";
    let said = "";
    task.stdout.on("data", (chunk: Buffer) => {
        printed += chunk;
    });
    task.stderr.on("data", (chunk: Buffer) => {
        said += chunk;
    });
    const [status] = (await once(task, "close")) as [number | null];
    const own = said.split("\n").filter((line) => line.startsWith("resumed_task:"));
    let result: TaskRun["result"];
    try {
        const { told, label, content, beside } = JSON.parse(printed);
        result = {
            told,
            label,
            beside,
            holds: holds(JSON.stringify(content)),
            summary: content?.summary,
        };
    } catch {}
    return {
        status,
        said: own.map((line) => line.replaceAll(dirname(stateFile), "<home>")),
        result,
    };
}

/** One line of the walk's record. */
interface Line {
    readonly first: Harness;
    readonly place: Place;
    readonly flow: Flow;
    readonly moment: string;
    /** What the open session's own surfaces say, where one is open and was asked. */
    readonly session?: Record<string, string>;
    readonly queue?: unknown;
    readonly rows?: unknown;
    readonly task?: TaskRun;
    readonly tools?: NightReading;
    /** A fresh start of the task on no state, where the moment takes one. */
    readonly freshTask?: TaskRun;
    /** What `eidnara projects` of an installed build says under the same data root, where NIGHT_CLI names its program. */
    readonly projects?: string;
    readonly note?: string;
    /** In the flow of two people: what each of them, and a reader that names nobody, is given at the moment. */
    readonly people?: Record<string, unknown>;
}

const out = process.env.NIGHT_OUT;
function write(line: Line): void {
    const text = `${JSON.stringify(line)}\n`;
    if (out) appendFileSync(out, text);
    else process.stdout.write(text);
    const { first, place, flow, moment, task, tools, freshTask } = line;
    const spelled = (run?: TaskRun): string =>
        run?.result
            ? `${run.result.holds} (told ${run.result.told}${run.result.label ? `, ${run.result.label}` : ""})`
            : (run?.said.at(-1) ?? "-");
    const found = tools?.results
        .map((one) => `${one.holds}${one.readLabel ? `[${one.readLabel}]` : ""}`)
        .join(", ");
    const pair = tools?.morningPair;
    const read = pair
        ? `${pair.outcome} ${pair.followed?.holds ?? pair.holds}${pair.label ? `[${pair.label}]` : ""}`
        : "-";
    console.error(
        `${first} first, ${place}, ${flow}, ${moment}: resumed_task -> ${spelled(task)}; Find -> ${found ?? "-"}; morning pair -> ${read}; begun anew -> ${spelled(freshTask)}`,
    );
}

/** The scripted reader of messages: it gives each of the two rules that a message states, and the correction in the place of the decision where `replaces`. */
function extraction(prompt: string, replaces: boolean): string {
    const rules = [DECISION, CORRECTION, BENS, BENS_CORRECTION];
    const captures = scriptedCaptures(rules).map((capture) =>
        replaces && REPLACES.has(capture.quote)
            ? { ...capture, replaces: REPLACES.get(capture.quote) }
            : capture,
    );
    return captureAnswer(prompt, captures);
}

/** Whether an extraction is asked of a message in which the user typed `rule`. */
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
    /** What the harness told its user unasked since it opened, where this walk can read it. */
    told(): string[];
    diagnostics(): string;
    end(): Promise<void>;
}

/** Walks one flow for one order and one place, on a data root and a home of its own. */
async function walk(
    first: Harness,
    placeName: Place,
    flow: Flow,
    fixtureBin: string,
): Promise<void> {
    const opened: Disposable[] = [];
    let fault: unknown;
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const place = makePlace(placeName, env.workdir);
        const pi = { ...createPiIsolatedEnv(), workdir: place };
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, sentinel } = product.peers;
        const replaces = flow !== "beside" && flow !== "stale" && flow !== "reject";
        /** What the reader of the correction was shown of the stored memories, and what it answered, each time it was asked. */
        const readings: string[] = [];
        live.says = (caller, { lastUser }) => {
            if (caller !== "memory_capture") return undefined;
            try {
                const answer = extraction(lastUser, replaces);
                if (asksOf(lastUser, CORRECTION) || asksOf(lastUser, BENS_CORRECTION)) {
                    const { existing_memories } = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
                    readings.push(
                        `existing_memories: ${JSON.stringify(existing_memories)}; answered: ${answer}`,
                    );
                }
                return answer;
            } catch (error) {
                fault ??= error;
                return "";
            }
        };
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, env.workdir);

        const start = async (harness: Harness, principal?: string): Promise<Started> => {
            if (harness === "Pi") {
                const talk = piTalk(product.peers, pi, host, principal ? { principal } : {});
                return {
                    identity: talk.identity,
                    prompt: talk.prompt,
                    open: talk.open,
                    told: () => [...talk.notices],
                    diagnostics: talk.diagnostics,
                    end: talk.close,
                    async command(name, args) {
                        const before = talk.notices.length;
                        void talk
                            .client()
                            .sendCommand("prompt", { message: `/${name} ${args}`.trim() })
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
                    ...(principal ? { principal } : {}),
                    history_summarizer: { model: MODEL_REF },
                    memory: { auto_capture: true, auto_search: { enabled: false } },
                },
                extraEnv: {
                    ...AWS_ENV,
                    PWD: place,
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
            const ended = new AbortController();
            const toasts: string[] = [];
            // What OpenCode's terminal would show its user unasked: the toasts of its server.
            const sdk: unknown = createOpencodeClient({ baseUrl: opencode.url });
            const events = await (sdk as ToastEvents).event.subscribe({
                query: { directory: place },
                signal: ended.signal,
            });
            void (async () => {
                for await (const { type, properties } of events.stream)
                    if (type === "tui.toast.show")
                        toasts.push(`${properties?.title ?? ""}: ${properties?.message ?? ""}`);
            })().catch(() => undefined);
            return {
                identity: talk.identity,
                prompt: talk.prompt,
                open: talk.open,
                told: () => [...toasts],
                diagnostics: talk.diagnostics,
                async end() {
                    ended.abort();
                    await opencode.kill();
                },
                command: (name, args) => talk.command(name, args),
            };
        };

        let session: Started | undefined;
        let id = "";
        /** The identity of the last session that was open, which the daemon is asked under also behind its end. */
        let last: object = {};
        const running = (): Started => {
            if (!session) throw new Error("no session is open");
            return session;
        };
        const open = async (harness: Harness, principal?: string): Promise<void> => {
            session = await start(harness, principal);
            id = await session.open();
            last = {
                ...session.identity(id),
                project_root: env.workdir,
                ...(principal ? { principal } : {}),
            };
        };
        const end = async (): Promise<void> => {
            await session?.end();
            session = undefined;
        };
        opened.unshift({ dispose: end });
        const until = async (what: string, isSo: () => boolean | Promise<boolean>) => {
            const probe = async () => {
                if (fault) throw fault;
                return (await isSo()) || undefined;
            };
            await waitFor(what, probe, WAIT_MS, () => session?.diagnostics() ?? "");
        };
        const say = async (text: string) => {
            const earlier = requestsFor(live, text).length;
            await running().prompt(text);
            const request = requestsFor(live, text)[earlier];
            if (!request) throw new Error(`no request for "${text}"\n${running().diagnostics()}`);
            return request;
        };
        const rows = async () =>
            (await storedRows(host, last as never)).map(({ id: row, summary, visibility }) => ({
                id: row,
                holds: holds(summary),
                summary,
                visibility,
            }));
        const stored = (rule: Rule) =>
            until(`"${rule.quote}" stored`, async () =>
                (await storedRows(host, last as never)).some(
                    ({ summary }) => summary === shownAs(rule),
                ),
            );
        const queue = async () => {
            const request = { method: "memory.capture.status", session_id: id };
            return host.contextRequest(last as never, request);
        };
        const restart = async () => {
            await host.restartHost();
            await awaitStore(host, env.workdir);
        };

        const stateFile = join(home, "task.json");
        let morning: Pair | undefined;
        let fresh = 0;
        /** Starts the night's task by both roads and writes the moment's line. */
        const night = async (
            moment: string,
            asks: { session?: boolean; fresh?: boolean; note?: string } = {},
        ): Promise<void> => {
            const shown: Record<string, string> = {};
            if (asks.session && session) {
                shown.told = session.told().join("\n---\n");
                shown.status = await session.command("eidnara-status", "");
                shown.list = await session.command("eidnara-memory-mark", "list");
            }
            const task = await startTask(stateFile, place, env.dataDir);
            const cli = process.env.NIGHT_CLI;
            const ask = (...args: string[]) => {
                if (!cli) return undefined;
                const asked = spawnSync("node", [cli, "projects", ...args], {
                    encoding: "utf8",
                    timeout: 60_000,
                    env: { PATH: process.env.PATH ?? "", HOME: home, XDG_DATA_HOME: env.dataDir },
                });
                return `exit ${asked.status}: ${asked.stdout}${asked.stderr}`.replaceAll(
                    home,
                    "<home>",
                );
            };
            // The list as a person reads it and as a script does.
            const projects = cli && `${ask()}${ask("--json")}`;
            const { reading } = await nightByTools(env.dataDir, place, morning);
            fresh += 1;
            // A task that is begun anew at this moment, as where the person deletes the state file: its first start
            // and then its second, whose line is the one kept.
            const freshFile = join(home, `fresh-${fresh}.json`);
            if (asks.fresh) await startTask(freshFile, place, env.dataDir);
            const freshTask = asks.fresh
                ? await startTask(freshFile, place, env.dataDir)
                : undefined;
            write({
                first,
                place: placeName,
                flow,
                moment,
                session: asks.session ? shown : undefined,
                queue: await queue().catch((error) => String(error).slice(0, 200)),
                rows: await rows().catch((error) => String(error).slice(0, 200)),
                task,
                tools: reading,
                freshTask,
                projects,
                note: asks.note,
            });
        };
        /** The person sets `mark` on a rule in the open session, by the id that the store has for it. */
        const markStale = async (
            rule: "decision" | "correction" = "decision",
            mark = "mark_stale",
        ): Promise<string> => {
            const row = (await rows()).find((one) => one.holds === rule);
            if (!row) throw new Error(`no row of the ${rule} to mark`);
            const answer = await running().command(
                "eidnara-memory-mark",
                `${mark} ${row.id} --yes`,
            );
            await until(`the ${rule} marked`, async () =>
                (await rows()).every((one) => one.holds !== rule || one.visibility !== "visible"),
            );
            return answer;
        };
        /** Waits up to a minute for a row with the correction's words, and says whether one came. */
        const correctionCame = async (): Promise<boolean> => {
            for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(500))
                if ((await rows()).some((one) => one.holds.includes("correction"))) return true;
            return false;
        };

        // The flow of two people: one machine, one data root, one project, and a name each in the user's file.
        if (flow === "two" || flow === "two-project") {
            const states = {
                ada: join(home, "task-ada.json"),
                ben: join(home, "task-ben.json"),
                nobody: join(home, "task-nobody.json"),
            };
            const names = { ada: "ada", ben: "ben", nobody: undefined };
            type Who = keyof typeof states;
            const pairs: Partial<Record<Who, Pair>> = {};
            /** Starts each person's task, and one that names nobody, by both roads, and writes the moment's line. */
            const look = async (moment: string, note?: string): Promise<void> => {
                const people: Record<string, unknown> = {};
                for (const who of ["ada", "ben", "nobody"] as const) {
                    const task = await startTask(states[who], place, env.dataDir, names[who]);
                    const tools = await nightByTools(
                        env.dataDir,
                        place,
                        pairs[who],
                        names[who] ?? "me",
                    );
                    pairs[who] ??= tools.first;
                    people[who] = { task, tools: tools.reading };
                }
                const listed = session
                    ? await rows().catch((error) => String(error).slice(0, 200))
                    : undefined;
                write({ first, place: placeName, flow, moment, people, rows: listed, note });
            };
            const shown = (given: readonly string[]): string =>
                `the block of the session's first request: ${JSON.stringify(given)}; shown unasked: ${JSON.stringify(running().told())}; the readings: ${readings.join(" || ")}`;
            if (flow === "two-project") {
                // The decision was typed before either had a name, so it is the project's; then each sets a name.
                await open(first);
                await say(DECISION.typed);
                await stored(DECISION);
                await end();
                await look("p0: the decision was typed with no name set; the tasks' first starts");
                await restart();
                // Afternoon, in the other harness, under her name: she corrects the project's rule.
                await open(other(first), "ada");
                const hers = standingRules(await say(QUESTION));
                await say(CORRECTION.typed);
                const came = await correctionCame();
                await Bun.sleep(3_000);
                await look(
                    "p1: the first person, under her name, has typed the correction of the project's rule",
                    `a row with the correction came within a minute: ${came}; ${shown(hers)}`,
                );
                await end();
                // Next morning, in the first harness, under his name: what he is given, and his own list.
                await open(first, "ben");
                const his = standingRules(await say(QUESTION));
                await Bun.sleep(3_000);
                await look("p2: the second person's next session, under his name", shown(his));
                await end();
                // She sees two rules in her list and ends the first one as the README says, by a mark on the project's rule.
                await open(other(first), "ada");
                const answer = await markStale("decision");
                await look(
                    "p3: the first person marks the project's rule stale",
                    `the mark's answer: ${answer}`,
                );
                await end();
                if (fault) throw fault;
                return;
            }
            // Morning, in the first harness: each of the two types a decision on the same matter, under her and his name.
            await open(first, "ada");
            await say(DECISION.typed);
            await stored(DECISION);
            await end();
            await open(first, "ben");
            const bensFirst = standingRules(await say(QUESTION));
            await say(BENS.typed);
            await stored(BENS);
            await look(
                "t0: each has typed a decision under a name; the tasks' first starts",
                shown(bensFirst),
            );
            await end();
            await look("t0r: the tasks started again, nothing changed");
            await restart();
            // Afternoon, in the other harness: she corrects hers, and then he corrects his.
            await open(other(first), "ada");
            const hers = standingRules(await say(QUESTION));
            await say(CORRECTION.typed);
            await stored(CORRECTION);
            await Bun.sleep(3_000);
            await look("t1: the first person has typed her correction", shown(hers));
            await end();
            readings.length = 0;
            await open(other(first), "ben");
            const his = standingRules(await say(QUESTION));
            await say(BENS_CORRECTION.typed);
            await stored(BENS_CORRECTION);
            await Bun.sleep(3_000);
            await look("t2: the second person has typed his correction", shown(his));
            await end();
            // Each one's state file under the other's name and under no name, as where a line of the timer is copied.
            const crossed = {
                "her state, his name": await startTask(states.ada, place, env.dataDir, "ben"),
                "her state, no name": await startTask(states.ada, place, env.dataDir),
                "his state, her name": await startTask(states.ben, place, env.dataDir, "ada"),
                "his state, no name": await startTask(states.ben, place, env.dataDir),
            };
            write({
                first,
                place: placeName,
                flow,
                moment: "t3: each one's state file started under the other's name and under no name",
                people: crossed,
            });
            if (fault) throw fault;
            return;
        }

        // The morning: the decision, typed in the first harness, and the task's first start.
        await open(first);
        await say(DECISION.typed);
        await stored(DECISION);
        const toldFirst = running().told().join("\n---\n");
        /** The id under which the store keeps the decision in the morning. */
        const firstId = (await rows()).find((one) => one.holds === "decision")?.id ?? "";
        await end();
        const begun = await startTask(stateFile, place, env.dataDir);
        const atMorning = await nightByTools(env.dataDir, place);
        morning = atMorning.first;
        write({
            first,
            place: placeName,
            flow,
            moment: "morning: the task's first start",
            session: { told: toldFirst },
            rows: await rows(),
            task: begun,
            tools: atMorning.reading,
        });
        await night("m0: the correction is not typed");
        await restart();

        // The afternoon, in the other harness.
        await open(other(first));
        const before = standingRules(await say(QUESTION));
        if (flow === "replace") {
            const released = Promise.withResolvers<void>();
            let asked = false;
            live.holds = ({ caller, request }) => {
                if (caller !== "memory_capture" || fault) return undefined;
                if (!asksOf(request?.lastUser ?? "", CORRECTION)) return undefined;
                asked = true;
                return released.promise;
            };
            await say(CORRECTION.typed);
            await until("the reading of the correction asked", () => asked);
            await night("m1: typed, its reading has no answer yet, the session open", {
                session: true,
                fresh: true,
                note: `the block of the session's first request: ${JSON.stringify(before)}`,
            });
            await end();
            live.holds = undefined;
            released.resolve();
            await Bun.sleep(3_000);
            await night("m1c: typed and not read, the harness closed for the night", {
                fresh: true,
            });
            await open(other(first));
            await say(QUESTION);
            await stored(CORRECTION);
            await night("m2: read and stored as the replacement", { session: true, fresh: true });
        } else if (flow === "beside") {
            await say(CORRECTION.typed);
            await stored(CORRECTION);
            await night("m3: read and stored beside the decision", { session: true, fresh: true });
            const answer = await markStale();
            await night("m3s: then the person marks the decision stale", {
                session: true,
                fresh: true,
                note: `the mark's answer: ${answer}`,
            });
        } else if (flow === "replace-now") {
            await say(CORRECTION.typed);
            await stored(CORRECTION);
            await Bun.sleep(3_000);
            await night("m2n: read at once and stored as the replacement, its session still open", {
                session: true,
            });
            await say(QUESTION);
            // What the person is shown for the id that the notice of the replacement names.
            const shown = await running().command("eidnara-memory-mark", `show ${firstId}`);
            const listed = await running().command("eidnara-memory-mark", `list ${firstId}`);
            await night("m2q: the same session, one turn later", {
                session: true,
                note: `show ${firstId}: ${shown}\n=====\nlist ${firstId}: ${listed}`,
            });
        } else if (flow === "words") {
            await say(CORRECTION.typed);
            const came = await correctionCame();
            await Bun.sleep(3_000);
            await night(
                "mw: she types the correction in words of her own, and the reader names the decision as replaced",
                {
                    session: true,
                    fresh: true,
                    note: `typed: ${CORRECTION.typed}; a row with it came within a minute: ${came}; the readings: ${readings.join(" || ")}`,
                },
            );
            // The next morning, in the first harness again: what its new session is given.
            await end();
            await open(first);
            const given = standingRules(await say(QUESTION));
            write({
                first,
                place: placeName,
                flow,
                moment: "mw2: the first harness's next session",
                rows: await rows(),
                note: `the block of its first request: ${JSON.stringify(given)}`,
            });
        } else if (flow === "stale-replace") {
            const answer = await markStale();
            await say(CORRECTION.typed);
            const came = await correctionCame();
            await night(
                "m4r: she marks the decision stale, then types the correction, which the reader names as its replacement",
                {
                    session: true,
                    fresh: true,
                    note: `a row with the correction's words came within a minute: ${came}; the mark's answer: ${answer}`,
                },
            );
        } else if (flow === "reject") {
            await say(CORRECTION.typed);
            await stored(CORRECTION);
            const answer = await markStale("decision", "explicit_reject");
            await night("m3r: stored beside the decision, then she rejects the decision", {
                session: true,
                fresh: true,
                note: `the mark's answer: ${answer}`,
            });
        } else if (flow === "replace-stale") {
            await say(CORRECTION.typed);
            await stored(CORRECTION);
            const answer = await markStale("correction");
            await night("m2s: stored as the replacement, then she marks the correction stale too", {
                session: true,
                fresh: true,
                note: `the mark's answer: ${answer}`,
            });
        } else {
            const answer = await markStale();
            await night("m4a: the person marks the decision stale and types nothing else", {
                session: true,
                fresh: true,
                note: `the mark's answer: ${answer}`,
            });
            await say(CORRECTION.typed);
            await stored(CORRECTION);
            await night("m4b: then she types the new rule", { session: true, fresh: true });
        }
        await end();
    } finally {
        await disposeAll(opened);
    }
    if (fault) throw fault;
}

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const args = process.argv.slice(2);
    const pick = <T extends string>(all: readonly T[]): T[] => {
        const named = all.filter((one) => args.includes(one));
        return named.length > 0 ? named : [...all];
    };
    const harnesses = pick(["Pi", "OpenCode"] as const);
    const places = pick(["root", "bare"] as const);
    const named = (
        [
            "replace",
            "beside",
            "stale",
            "stale-replace",
            "reject",
            "replace-stale",
            "replace-now",
            "words",
            "two",
            "two-project",
        ] as const
    ).filter((one) => args.includes(one));
    const flows: Flow[] = named.length > 0 ? named : ["replace", "beside", "stale"];
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "nw-"))));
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
        for (const first of harnesses)
            for (const place of places)
                for (const flow of flows)
                    await walk(first, place, flow, fixtureBin).catch((error) => {
                        failed += 1;
                        console.error(`${first} first, ${place}, ${flow}: FAILED`, error);
                    });
    } finally {
        removeFixtureRoot(own);
    }
    return failed === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(await main());
