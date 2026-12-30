#!/usr/bin/env bun
/**
 * Seat h355's measurement, on its own branch alone: what a host's task that starts again is answered while a correction
 * that a person typed in the other harness waits to be read for memory, and how long that wait is.
 *
 * It walks the first acts of `typed-walk.ts` over the same fixture daemon and scripted model. A host's task finds the
 * decision through a gateway bound to the place, reads it and saves its pair, no text. Each play then types the
 * correction in the second harness and starts the task again:
 *
 * - `held`: the extractor's answer is kept back, the second harness closed and the daemon restarted; the task starts
 *   again with the correction typed and unread, unread behind the restart, with the first harness back, and once the
 *   second harness has brought the reading.
 * - `cut-end`, `cut-restart`: the session's end alone, and the restart alone with the session left open.
 * - `end-inside`: the session ends 300 ms behind the extraction's ask, the extractor answers `H355_CALL_MS` behind it.
 * - `race`: nothing cuts the reading; the extractor answers `H355_CALL_MS` (3,000) behind its ask and the task starts
 *   200 ms behind the ask.
 * - `floor`, `slow-turn`: nothing is kept back, and the saved pair is asked every 20 ms from the typed line to the
 *   first `changed`; in `slow-turn` the turn's own answer is held 5 s.
 * - `late`: the walk's cells of an early end, with the lines that a task's Find and Reads are answered.
 *
 *     TMPDIR=<a short directory of the run> H355_OUT=<a directory for the records> bun scripts/h355-window.ts
 *
 * `H355_PLAYS` names the plays and `H355_CELLS` the cells by index, both all by default. `H355_BUILD` is the name that
 * the records carry, `H355_HOST_BIN` an `eidnara-host` other than the tree's, `H355_VERSIONS` the versions of the
 * task's Bind, `H355_TASK_WAIT_MS` how long a task that is told of waiting words asks again, and `H355_SIGN=coarse`
 * the first form of the prototype's word. A run takes the daemon, the gateway and the plugins as they were built last:
 * build all of them from one commit.
 */

import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { once } from "node:events";
import { appendFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { type Disposable, disposeAll, waitFor } from "../src/harness-primitives";
import { createIsolatedEnv, spawnOpencode, stopChild } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import {
    RULE as DECISION,
    type Rule,
    requestsFor,
    shownAs,
    standingRules,
    storedStatements,
    type Talk,
} from "../src/standing-rules";
import { isolate } from "./pair-memory";
import { extraction, makePlace } from "./typed-walk";

const OLD_VALUE = "zq17";
const NEW_VALUE = "kw83";
const corrected = DECISION.typed.replace(OLD_VALUE, NEW_VALUE);
const CORRECTION: Rule = { typed: corrected, quote: corrected, stated: corrected };
const QUESTION = "What is left to do here?";
const SEARCH = "temporary file prefix";
const HOST_BIN =
    process.env.H355_HOST_BIN ?? resolve(import.meta.dir, "../../../target/debug/eidnara-host");
/**
 * The tree's own example of a host's task, `resumed_task` of the conformance crate, where `H355_TASK_BIN` names its
 * program: it is started and started again beside the script's own task, as the typed walk runs it.
 */
const TASK_BIN = process.env.H355_TASK_BIN ?? "";
const exampleArgs = (dataDir: string, directory: string, name = "saved"): string[] => [
    join(dirname(dataDir), `h355-example-${name.replace(/[^a-z]/g, "")}.json`),
    directory,
    SEARCH,
    HOST_BIN,
    "gateway",
];

async function all(stream: NodeJS.ReadableStream): Promise<string> {
    let text = "";
    for await (const chunk of stream) text += chunk;
    return text;
}

/** The example's first start: it saves its pair, says that it is half way, and is stopped there. */
async function exampleStarts(
    say: Say,
    dataDir: string,
    directory: string,
    name?: string,
): Promise<void> {
    const task = spawn(TASK_BIN, exampleArgs(dataDir, directory, name), {
        env: { XDG_DATA_HOME: dataDir },
        stdio: "pipe",
    });
    await once(task, "spawn");
    let said = "";
    for await (const chunk of task.stderr) {
        said += chunk;
        if (/^resumed_task: half way; .*\n/m.test(said)) break;
    }
    await stopChild(task);
    const [line] = said.split("\n").filter((it) => it.startsWith("resumed_task:"));
    say("the tree's example starts", { said: line ?? said.slice(-400) });
}

/** The example's second start: what it prints, its lines on standard error, and its status. */
async function exampleGoesOn(
    say: Say,
    moment: string,
    dataDir: string,
    directory: string,
    name?: string,
): Promise<void> {
    const task = spawn(TASK_BIN, exampleArgs(dataDir, directory, name), {
        env: { XDG_DATA_HOME: dataDir },
        stdio: "pipe",
    });
    await once(task, "spawn");
    task.stdin.end();
    const [printed, said, [status]] = await Promise.all([
        all(task.stdout),
        all(task.stderr),
        once(task, "close"),
    ]);
    const lines = said.split("\n").filter((it) => it.startsWith("resumed_task:"));
    let uses = "none";
    let told: unknown;
    try {
        const result = JSON.parse(printed) as { told?: string; content?: Answer["content"] };
        uses = prefixIn(result.content);
        told = result.told;
    } catch {
        told = "no result line";
    }
    say(`${moment}: the tree's example`, {
        status,
        uses,
        told,
        printed: printed.trim(),
        said: lines,
    });
}
const WAIT_MS = 180_000;

type Harness = "Pi" | "OpenCode";
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");
type Place = "root" | "bare";
const PLACES: Record<Place, string> = {
    root: "at a checkout's root",
    bare: "in a directory with no repository",
};
interface Cell {
    readonly first: Harness;
    readonly place: Place;
}
const CELLS: readonly Cell[] = (["root", "bare"] as const).flatMap((place) =>
    (["Pi", "OpenCode"] as const).map((first) => ({ first, place })),
);
const nameOf = ({ first, place }: Cell): string => `${first} first, ${PLACES[place]}`;

const OUT = process.env.H355_OUT ?? "";
const BUILD = process.env.H355_BUILD ?? "tip";
const SIGN = process.env.H355_SIGN;
/** The versions that the task's Bind offers: 1 alone, or `1,2` in `H355_VERSIONS`. */
const VERSIONS = (process.env.H355_VERSIONS ?? "1").split(",").map(Number);
const started = performance.now();
const clock = (): number => Math.round(performance.now() - started);

/** One line of the run's record: what was done, and the bytes that came back. */
function note(cell: string, play: string, what: string, more: Record<string, unknown> = {}): void {
    const line = JSON.stringify({ build: BUILD, cell, play, at_ms: clock(), what, ...more });
    if (OUT) appendFileSync(join(OUT, "records.jsonl"), `${line}\n`);
    console.log(line.length > 900 ? `${line.slice(0, 900)}...` : line);
}

/** A gateway of the contract's own lines, bound to the project at `directory` as the tool mode of the walk is. */
class Gateway {
    private id = 0;
    private constructor(
        private readonly child: ChildProcessWithoutNullStreams,
        private readonly lines: AsyncIterator<string>,
        private readonly handle: string,
        readonly bound: string,
    ) {}

    static async bind(dataDir: string, directory: string, session: string): Promise<Gateway> {
        const child = spawn(HOST_BIN, ["gateway"], {
            // `H355_SIGN` chooses the form of the prototype's sign, where the gateway is the prototype's.
            env: { XDG_DATA_HOME: dataDir, ...(SIGN ? { H355_SIGN: SIGN } : {}) },
            stdio: ["pipe", "pipe", "pipe"],
        });
        child.stdin.on("error", () => undefined);
        child.stderr.resume();
        await once(child, "spawn");
        const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
        const bind = {
            request_id: "bind",
            versions: VERSIONS,
            workspace: "typed-walk",
            principal: "walker",
            host_session: session,
            sources: ["memory"],
            operations: ["find", "read"],
            directory,
            existing_project: true,
        };
        child.stdin.write(`${JSON.stringify({ bind })}\n`);
        const { value } = await lines.next();
        const answer = value && JSON.parse(value);
        if (typeof answer?.handle !== "string") {
            child.kill("SIGKILL");
            throw new Error(`the Bind answered ${String(value).slice(0, 600)}`);
        }
        return new Gateway(child, lines, answer.handle, value);
    }

    /** Sends one request and returns its answer's line as it came, with the milliseconds it took. */
    private async ask(body: Record<string, unknown>): Promise<Asked> {
        this.id += 1;
        const [operation, fields] = Object.entries(body)[0] as [string, object];
        const request = JSON.stringify({
            [operation]: { request_id: `r-${this.id}`, handle: this.handle, ...fields },
        });
        const before = performance.now();
        this.child.stdin.write(`${request}\n`);
        const { value } = await this.lines.next();
        const ms = Math.round((performance.now() - before) * 10) / 10;
        if (typeof value !== "string") throw new Error(`the gateway ended behind ${request}`);
        // The handle names the binding and nothing of the store; the record leaves it out.
        return {
            request: request.replace(this.handle, "<handle>"),
            line: value,
            answer: JSON.parse(value),
            ms,
        };
    }

    find(query: string): Promise<Asked> {
        return this.ask({ find: { query, sources: ["memory"], limit: 8, deadline_ms: 5000 } });
    }

    read(key: string, revision: number): Promise<Asked> {
        return this.ask({ read: { source: "memory", key, revision, deadline_ms: 5000 } });
    }

    async close(): Promise<void> {
        this.child.stdin.end();
        await stopChild(this.child);
    }
}

/** An answer's members as far as the script reads them. */
interface Answer {
    readonly outcome?: string;
    readonly key?: string;
    readonly revision?: number;
    readonly unread?: boolean;
    readonly content?: { summary?: string; rationale?: string };
    readonly provenance?: { label?: string };
    readonly results?: readonly { key: string; revision: number; label?: string }[];
    readonly sources?: readonly { outcome?: string; gap?: string; freshness?: string }[];
}

interface Asked {
    readonly request: string;
    readonly line: string;
    readonly answer: Answer;
    readonly ms: number;
}

/** What a task keeps for its next start: the query, and the pair of the memory that it used. No text. */
interface Saved {
    readonly query: string;
    readonly key: string;
    readonly revision: number;
}

/** The value of the prefix that a memory's text names: the task's result is the file name it would make. */
function prefixIn(content: { summary?: string; rationale?: string } | undefined): string {
    const text = `${content?.summary ?? ""}\n${content?.rationale ?? ""}`;
    const values = [OLD_VALUE, NEW_VALUE].filter((value) => text.includes(value));
    return values.join("+") || "neither";
}

/** Whether an answer says that typed words wait: a member or a gap word that the tip does not send. */
function waits(asked: Asked): boolean {
    const { answer } = asked;
    if (answer.unread === true) return true;
    return (answer.sources ?? []).some(({ gap }) => gap === "unread");
}
const FOLLOWS = 3;
/** How long a task that is told of waiting words asks again before it gives its result without them. */
const TASK_WAIT_MS = Number(process.env.H355_TASK_WAIT_MS ?? 20_000);

/** The task's first start: one Find, a Read of its first result, and the pair saved. */
async function taskStarts(say: Say, dataDir: string, directory: string): Promise<Saved> {
    const gateway = await Gateway.bind(dataDir, directory, "task-1");
    try {
        const found = await gateway.find(SEARCH);
        say("task starts: find", { request: found.request, answer: found.line, ms: found.ms });
        const [first] = found.answer.results ?? [];
        if (!first) throw new Error(`the task's first Find named no result: ${found.line}`);
        const read = await gateway.read(first.key, first.revision);
        say("task starts: read", { request: read.request, answer: read.line, ms: read.ms });
        if (read.answer.outcome !== "content") throw new Error(`the first Read: ${read.line}`);
        say("task starts: result", { uses: prefixIn(read.answer.content) });
        if (TASK_BIN) await exampleStarts(say, dataDir, directory);
        return { query: SEARCH, key: first.key, revision: first.revision };
    } finally {
        await gateway.close();
    }
}

interface Again {
    /** The value that the task's result holds. */
    readonly uses: string;
    /** What the answers told the task: the outcome of each Read, and the report of the Find. */
    readonly told: string;
    /** Whether an answer said that typed words wait, and whether the task's wait for them ran out. */
    readonly sign: boolean;
    readonly gaveUp: boolean;
}

/**
 * The task starts again on a new gateway, as the branch of #2426 rules it: a Read of the saved pair, `changed` followed
 * up to three times, and a Find with the saved query. Where an answer says that typed words wait, it asks again until
 * none says so or its wait is over.
 */
async function taskStartsAgain(
    say: Say,
    moment: string,
    dataDir: string,
    directory: string,
    saved: Saved,
): Promise<Again> {
    if (TASK_BIN) await exampleGoesOn(say, moment, dataDir, directory);
    const gateway = await Gateway.bind(dataDir, directory, `task-${moment}`);
    const began = performance.now();
    let sign = false;
    try {
        for (let round = 1; ; round += 1) {
            let { key, revision } = saved;
            let read = await gateway.read(key, revision);
            const outcomes = [read.answer.outcome];
            say(`${moment}: read of the saved pair`, {
                round,
                request: read.request,
                answer: read.line,
                ms: read.ms,
            });
            for (
                let follow = 0;
                read.answer.outcome === "changed" && follow < FOLLOWS;
                follow += 1
            ) {
                key = read.answer.key ?? key;
                revision = read.answer.revision ?? revision;
                read = await gateway.read(key, revision);
                outcomes.push(read.answer.outcome);
                say(`${moment}: read of the pair that changed named`, {
                    round,
                    request: read.request,
                    answer: read.line,
                    ms: read.ms,
                });
            }
            const found = await gateway.find(saved.query);
            say(`${moment}: find with the saved query`, {
                round,
                request: found.request,
                answer: found.line,
                ms: found.ms,
            });
            const waiting = waits(read) || waits(found);
            sign ||= waiting;
            const gaveUp = waiting && performance.now() - began >= TASK_WAIT_MS;
            if (waiting && !gaveUp) {
                await Bun.sleep(250);
                continue;
            }
            const [report] = found.answer.sources ?? [];
            const told = `read ${outcomes.join(" -> ")}; find ${report?.outcome}${report?.gap ? `/${report.gap}` : ""}/${report?.freshness}, ${found.answer.results?.length} result(s)`;
            const uses = read.answer.outcome === "content" ? prefixIn(read.answer.content) : "none";
            say(`${moment}: result`, { uses, told, sign, gave_up: gaveUp, rounds: round });
            return { uses, told, sign, gaveUp };
        }
    } finally {
        await gateway.close();
    }
}

interface Started {
    readonly talk: Talk;
    readonly project: string;
    end(): Promise<void>;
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

/** A data root with its daemon, the place, the scripted model and what it was asked, by the run's clock. */
async function openWorld(cell: Cell, fixtureBin: string) {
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
        const record: string[] = [];
        live.says = (caller, { lastUser }) => {
            if (caller !== "memory_capture") return undefined;
            try {
                return extraction(lastUser, record);
            } catch (error) {
                fault ??= error;
                return "";
            }
        };
        /** When the model was asked for the extraction of the correction and of the decision, and for the turn of the typed correction. */
        const asked = {
            extraction: [] as number[],
            decision: [] as number[],
            turn: [] as number[],
        };
        let gate: Promise<void> | undefined;
        let gated: Rule = CORRECTION;
        let turnDelayMs = 0;
        live.holds = ({ caller, request }) => {
            const prompt = request?.lastUser ?? "";
            if (caller === "memory_capture") {
                const ofCorrection = asksOf(prompt, CORRECTION);
                const ofDecision = asksOf(prompt, DECISION);
                if (ofCorrection) asked.extraction.push(clock());
                if (ofDecision) asked.decision.push(clock());
                return (gated === CORRECTION ? ofCorrection : ofDecision) ? gate : undefined;
            }
            if (caller === "conversation" && prompt.includes(CORRECTION.typed)) {
                asked.turn.push(clock());
                return turnDelayMs > 0 ? Bun.sleep(turnDelayMs) : undefined;
            }
            return undefined;
        };
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, env.workdir);

        const start = async (harness: Harness): Promise<Started> => {
            if (harness === "Pi") {
                const talk = piTalk(product.peers, pi, host);
                return { talk, project: env.workdir, end: talk.close };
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
            return { talk, project: place, end: opencode.kill };
        };
        let session: Started | undefined;
        let id = "";
        // The identity of the session that each harness had open last: the queue and the store are asked under it behind
        // the session's end too.
        const identities = new Map<
            Harness,
            { identity: ReturnType<Talk["identity"]>; id: string }
        >();
        let last: Harness | undefined;
        const running = (): Started => {
            if (!session) throw new Error("no session is open");
            return session;
        };
        const known = (harness = last) => {
            const found = harness && identities.get(harness);
            if (!found) throw new Error("no session was opened");
            return found;
        };
        const end = async (): Promise<void> => {
            await session?.end();
            session = undefined;
        };
        opened.unshift({ dispose: end });
        const until = async (
            what: string,
            holds: () => boolean | Promise<boolean>,
            ms = WAIT_MS,
        ) => {
            const probe = async () => {
                if (fault) throw fault;
                return (await holds()) || undefined;
            };
            await waitFor(
                what,
                probe,
                ms,
                () => session?.talk.diagnostics() ?? host.hostLog().slice(-4_000),
            );
        };
        return {
            dataDir: env.dataDir,
            place,
            asked,
            live,
            daemon: () => String(JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id),
            async restart() {
                await host.restartHost();
                await awaitStore(host, env.workdir);
            },
            async open(harness: Harness) {
                session = await start(harness);
                id = await session.talk.open();
                const identity = { ...session.talk.identity(id), project_root: session.project };
                identities.set(harness, { identity, id });
                last = harness;
            },
            async say(text: string) {
                const { talk } = running();
                const earlier = requestsFor(live, text).length;
                await talk.prompt(text);
                const request = requestsFor(live, text)[earlier];
                if (!request) throw new Error(`no request for "${text}"\n${talk.diagnostics()}`);
                return request;
            },
            /** The prompt alone: it returns the promise of the turn's end and does not look for the request. */
            type: (text: string) => running().talk.prompt(text),
            stored: (rule: Rule, ms = WAIT_MS) =>
                until(
                    `"${rule.quote}" stored`,
                    async () => (await storedStatements(host, known().identity)).has(shownAs(rule)),
                    ms,
                ),
            /** The daemon's own count of the messages that wait to be read for memory, by each harness that had a session. */
            async queue(): Promise<Record<string, unknown>> {
                const counts: Record<string, unknown> = {};
                for (const [harness, { identity, id: session_id }] of identities) {
                    const request = { method: "memory.capture.status", session_id };
                    const { state, ...count } = await host.contextRequest(identity, request);
                    counts[harness] = state === "available" ? count : state;
                }
                return counts;
            },
            /**
             * What `session.status` says to the last session of `harness` of the messages that wait: its member
             * `waiting_messages`, which the status of that harness shows a person, or "absent".
             */
            async status(harness: Harness): Promise<unknown> {
                const { identity, id: session_id } = known(harness);
                const request = { method: "session.status", session_id };
                const answer = await host.contextRequest(identity, request);
                return answer.waiting_messages ?? "absent";
            },
            /** The rows of the queue as the store's file holds them: who wrote what, and whether it was read. */
            rows(): string[] {
                const sql =
                    "select harness||'|'||role||'|'||case when commit_seq is not null then 'read' when abandoned_at_ms is not null then 'abandoned' else 'waits' end||'|attempts '||attempts||'|'||coalesce(last_error,'-')||'|'||substr(replace(text,char(10),' '),1,70) from memory_capture_jobs order by created_at_ms, rowid";
                const files = new Bun.Glob("**/*.{db,sqlite,sqlite3}").scanSync({
                    cwd: env.dataDir,
                    absolute: true,
                });
                for (const file of files) {
                    const asked = Bun.spawnSync(["sqlite3", "-readonly", file, sql]);
                    if (asked.exitCode === 0) return asked.stdout.toString().trim().split("\n");
                }
                return ["no file of the data root answered for the queue's table"];
            },
            /** Keeps back each answer to an extraction of `rule`, the correction where none is named, until `release`. */
            keepBack(rule: Rule = CORRECTION) {
                const released = Promise.withResolvers<void>();
                gate = released.promise;
                gated = rule;
                return () => {
                    gate = undefined;
                    released.resolve();
                };
            },
            /** What typed-walk's extractor noted: a line where the decision is read behind its stored correction. */
            record,
            slowTurn(ms: number) {
                turnDelayMs = ms;
            },
            until,
            end,
            close,
        };
    } catch (error) {
        await close().catch(() => undefined);
        throw error;
    }
}
type World = Awaited<ReturnType<typeof openWorld>>;

type Say = (what: string, more?: Record<string, unknown>) => void;

/** What every play begins with: the decision stored through the first harness, a restart, the task's first start. */
async function opening(cell: Cell, world: World, say: Say): Promise<Saved> {
    await world.open(cell.first);
    await world.say(DECISION.typed);
    await world.stored(DECISION);
    await world.end();
    const before = world.daemon();
    await world.restart();
    if (world.daemon() === before) throw new Error("the daemon was not restarted");
    const saved = await taskStarts(say, world.dataDir, world.place);
    await world.open(other(cell.first));
    const first = await world.say(QUESTION);
    say("second harness: first request", { block: shownIn(first) });
    return saved;
}

/** How long the play waits behind the restart for the daemon to ask for the extraction with no harness open. */
const NO_HARNESS_MS = Number(process.env.H355_NO_HARNESS_MS ?? 20_000);
/** How long it waits for the correction's record behind each act that could bring its reading. */
const STEP_MS = Number(process.env.H355_STEP_MS ?? 20_000);

/** Which of the two rules stand whole among the standing rules of a request's block. */
function shownIn(captured: CapturedBedrockRequest): string {
    const rules = standingRules(captured);
    const held = [
        rules.includes(shownAs(DECISION)) ? "the decision" : "",
        rules.includes(shownAs(CORRECTION)) ? "the correction" : "",
    ].filter(Boolean);
    return held.join(" and ") || "neither";
}

/** The correction typed with its extraction kept back, and the task started again at three moments. */
async function held(cell: Cell, world: World, say: Say): Promise<Record<string, unknown>> {
    const saved = await opening(cell, world, say);
    const release = world.keepBack();
    say("queue ahead of the correction", { queue: await world.queue() });
    const typedAt = clock();
    let turnEnded = false;
    const turn = world.type(CORRECTION.typed).then(() => {
        turnEnded = true;
    });
    await world.until(
        "the extraction of the correction asked",
        () => world.asked.extraction.length > 0,
    );
    say("correction typed, its extraction asked and kept back", {
        typed_at_ms: typedAt,
        extraction_asked_at_ms: world.asked.extraction[0],
        turn_ended: turnEnded,
        queue: await world.queue(),
    });
    const unread = await taskStartsAgain(
        say,
        "typed and unread",
        world.dataDir,
        world.place,
        saved,
    );
    await Promise.race([turn, Bun.sleep(60_000)]);
    say("the turn of the typed correction", { ended: turnEnded });
    await world.end();
    const asksAhead = world.asked.extraction.length;
    await world.restart();
    const askedAgain = await world
        .until(
            "an extraction asked behind the restart",
            () => world.asked.extraction.length > asksAhead,
            NO_HARNESS_MS,
        )
        .then(() => true)
        .catch(() => false);
    say("unread behind a restart, no harness open", {
        asks_ahead_of_restart: asksAhead,
        asks_now: world.asked.extraction.length,
        asked_again_within_ms: askedAgain ? world.asked.extraction[asksAhead] : null,
        waited_ms: NO_HARNESS_MS,
        queue: await world.queue(),
        rows: world.rows(),
    });
    const behind = await taskStartsAgain(
        say,
        "unread behind a restart",
        world.dataDir,
        world.place,
        saved,
    );
    release();
    const releasedAt = clock();
    const waitsFor = (ms: number) =>
        world
            .stored(CORRECTION, ms)
            .then(() => true)
            .catch(() => false);
    const steps: string[] = [];
    let isStored = await waitsFor(STEP_MS);
    steps.push(
        `answer released, ${STEP_MS / 1000} s with no harness open: ${isStored ? "stored" : "not stored"}`,
    );
    let firstAgain: Again | undefined;
    if (!isStored) {
        // The first harness is asked again, as the statement has it.
        await world.open(cell.first);
        const block = shownIn(await world.say(QUESTION));
        isStored = await waitsFor(STEP_MS);
        steps.push(
            `a session of ${cell.first} asked one question (its block held ${block}), ${STEP_MS / 1000} s: ${isStored ? "stored" : "not stored"}`,
        );
        say("the first harness asked again", {
            block,
            stored: isStored,
            status_waiting_messages: {
                [cell.first]: await world.status(cell.first),
                [other(cell.first)]: await world.status(other(cell.first)),
            },
            queue: await world.queue(),
            rows: world.rows(),
        });
        firstAgain = await taskStartsAgain(
            say,
            "unread, the first harness back",
            world.dataDir,
            world.place,
            saved,
        );
        await world.end();
    }
    if (!isStored) {
        // The harness in which the correction was typed comes back.
        const second = other(cell.first);
        await world.open(second);
        const block = shownIn(await world.say(QUESTION));
        isStored = await waitsFor(60_000);
        steps.push(
            `a session of ${second} asked one question (its block held ${block}), 60 s: ${isStored ? "stored" : "not stored"}`,
        );
        await world.end();
    }
    say("the correction's reading", {
        stored: isStored,
        steps,
        ms_behind_release: clock() - releasedAt,
        queue: await world.queue(),
        rows: world.rows(),
    });
    const read = await taskStartsAgain(
        say,
        isStored ? "read" : "still unread",
        world.dataDir,
        world.place,
        saved,
    );
    return {
        unread,
        behind,
        first_again: firstAgain,
        read,
        steps,
        asked_again_behind_restart: askedAgain,
    };
}

/** The correction typed with nothing kept back, the saved pair asked every 20 ms: the wait from the typed line to `changed`. */
async function floor(
    cell: Cell,
    world: World,
    say: Say,
    turnDelayMs: number,
): Promise<Record<string, unknown>> {
    const saved = await opening(cell, world, say);
    world.slowTurn(turnDelayMs);
    const gateway = await Gateway.bind(world.dataDir, world.place, "poll");
    let changedAt: number | undefined;
    let polls = 0;
    let stop = false;
    const poll = (async () => {
        while (!stop) {
            const read = await gateway.read(saved.key, saved.revision);
            polls += 1;
            if (read.answer.outcome !== "content") {
                changedAt = clock();
                say("first answer of the saved pair that is no content", {
                    answer: read.line,
                    ms: read.ms,
                });
                return;
            }
            await Bun.sleep(20);
        }
    })();
    try {
        const typedAt = clock();
        await world.type(CORRECTION.typed);
        const turnEndAt = clock();
        await world.until("the saved pair answers changed", () => changedAt !== undefined, 120_000);
        const window = {
            turn_delay_ms: turnDelayMs,
            typed_at_ms: typedAt,
            turn_asked_ms: (world.asked.turn[0] ?? Number.NaN) - typedAt,
            turn_end_ms: turnEndAt - typedAt,
            extraction_asked_ms: (world.asked.extraction[0] ?? Number.NaN) - typedAt,
            changed_ms: (changedAt ?? Number.NaN) - typedAt,
            polls,
        };
        say("window", window);
        return window;
    } finally {
        stop = true;
        await poll.catch(() => undefined);
        await gateway.close();
    }
}

/** What ends the correction's reading: the end of its session alone, or a restart of the daemon alone. */
async function cut(
    cell: Cell,
    world: World,
    say: Say,
    by: "end" | "restart",
): Promise<Record<string, unknown>> {
    const saved = await opening(cell, world, say);
    const second = other(cell.first);
    const release = world.keepBack();
    const turn = world.type(CORRECTION.typed);
    await world.until(
        "the extraction of the correction asked",
        () => world.asked.extraction.length > 0,
    );
    await Promise.race([turn, Bun.sleep(60_000)]);
    if (by === "end") await world.end();
    else await world.restart();
    release();
    const waitsFor = (ms: number) =>
        world
            .stored(CORRECTION, ms)
            .then(() => true)
            .catch(() => false);
    const steps: string[] = [];
    const act =
        by === "end"
            ? `the session of ${second} ended`
            : `the daemon restarted, the session of ${second} left open`;
    let isStored = await waitsFor(STEP_MS);
    steps.push(
        `${act}, the answer released, ${STEP_MS / 1000} s: ${isStored ? "stored" : "not stored"}`,
    );
    say("behind the cut", {
        by,
        stored: isStored,
        asks: world.asked.extraction.length,
        rows: world.rows(),
    });
    const behind = await taskStartsAgain(
        say,
        `unread behind the ${by}`,
        world.dataDir,
        world.place,
        saved,
    );
    if (!isStored && by === "end") {
        await world.open(cell.first);
        const block = shownIn(await world.say(QUESTION));
        isStored = await waitsFor(STEP_MS);
        steps.push(
            `a session of ${cell.first} asked one question (its block held ${block}), ${STEP_MS / 1000} s: ${isStored ? "stored" : "not stored"}`,
        );
        await world.end();
    }
    if (!isStored) {
        if (by === "end") await world.open(second);
        const block = shownIn(await world.say(QUESTION));
        isStored = await waitsFor(60_000);
        steps.push(
            `${by === "end" ? "a" : "the open"} session of ${second} asked one question (its block held ${block}), 60 s: ${isStored ? "stored" : "not stored"}`,
        );
    }
    await world.end();
    say("the correction's reading", {
        stored: isStored,
        steps,
        asks: world.asked.extraction.length,
        rows: world.rows(),
    });
    const read = await taskStartsAgain(
        say,
        isStored ? "read" : "still unread",
        world.dataDir,
        world.place,
        saved,
    );
    return { by, behind, read, steps };
}

const READ_LATE = "decision read behind the stored correction";

/**
 * The first session ends before its decision is read for memory, as in the walk's cells of an early end: the correction
 * is stored first and the decision read behind it. What a host's task that starts then is answered, line by line.
 */
async function late(cell: Cell, world: World, say: Say): Promise<Record<string, unknown>> {
    const release = world.keepBack(DECISION);
    await world.open(cell.first);
    const turn = world.type(DECISION.typed);
    await world.until(
        "the extraction of the decision asked",
        () => world.asked.decision.length > 0,
    );
    await Promise.race([turn, Bun.sleep(60_000)]);
    await world.end();
    release();
    await world.restart();
    await world.open(other(cell.first));
    const before = shownIn(await world.say(QUESTION));
    await world.say(CORRECTION.typed);
    await world.stored(CORRECTION);
    await world.end();
    await world.restart();
    const ahead = await freshTask(
        say,
        "correction stored, decision unread",
        world.dataDir,
        world.place,
    );
    await world.open(cell.first);
    await world.say(QUESTION);
    await world.until("the decision read late", () => world.record.includes(READ_LATE));
    const mine = `${cell.first.toLowerCase()}|`;
    await world.until("nothing of the first harness waits", () =>
        world.rows().every((row) => !(row.startsWith(mine) && row.includes("|waits|"))),
    );
    await world.end();
    await world.open(cell.first);
    const after = shownIn(await world.say(QUESTION));
    await world.end();
    say("blocks", {
        second_harness_first_request: before,
        first_harness_behind_the_late_reading: after,
        rows: world.rows(),
    });
    const behind = await freshTask(say, "decision read late", world.dataDir, world.place);
    return { block_before: before, block_after: after, ahead, behind };
}

/** A task's first start: one Find, and a Read of each result in the Find's order. Its result is the first result's. */
async function freshTask(
    say: Say,
    moment: string,
    dataDir: string,
    directory: string,
): Promise<Record<string, unknown>> {
    if (TASK_BIN) {
        // A first start of the tree's example in this state, stopped half way, and its second start at once.
        await exampleStarts(say, dataDir, directory, moment);
        await exampleGoesOn(say, moment, dataDir, directory, moment);
    }
    const gateway = await Gateway.bind(dataDir, directory, `fresh-${moment}`);
    try {
        const found = await gateway.find(SEARCH);
        say(`${moment}: find`, { request: found.request, answer: found.line, ms: found.ms });
        const read: string[] = [];
        for (const { key, revision, label } of found.answer.results ?? []) {
            const answered = await gateway.read(key, revision);
            say(`${moment}: read`, {
                request: answered.request,
                answer: answered.line,
                ms: answered.ms,
            });
            const caution = answered.answer.provenance?.label ?? label;
            read.push(
                `${prefixIn(answered.answer.content)}${caution ? ` (${caution})` : " (no label)"}`,
            );
        }
        const [report] = found.answer.sources ?? [];
        const told = `find ${report?.outcome}${report?.gap ? `/${report.gap}` : ""}/${report?.freshness}`;
        const result = { results_in_order: read, uses_the_first: read[0] ?? "none", told };
        say(`${moment}: result`, result);
        return result;
    } finally {
        await gateway.close();
    }
}

/** How long the play `race` keeps the extractor's answer back: about a model call's length. */
const CALL_MS = Number(process.env.H355_CALL_MS ?? 3_000);

/**
 * Nothing cuts the reading: the extractor answers `CALL_MS` behind its ask, as a model would, and the task starts again
 * 200 ms behind that ask, inside the wait.
 */
async function race(cell: Cell, world: World, say: Say): Promise<Record<string, unknown>> {
    const saved = await opening(cell, world, say);
    const release = world.keepBack();
    const typedAt = clock();
    const turn = world.type(CORRECTION.typed);
    await world.until(
        "the extraction of the correction asked",
        () => world.asked.extraction.length > 0,
    );
    const askedAt = world.asked.extraction[0] as number;
    setTimeout(release, Math.max(0, CALL_MS - (clock() - askedAt)));
    await Bun.sleep(Math.max(0, 200 - (clock() - askedAt)));
    const startedAt = clock();
    const again = await taskStartsAgain(
        say,
        "inside a model call",
        world.dataDir,
        world.place,
        saved,
    );
    const endedAt = clock();
    await turn;
    await world.stored(CORRECTION);
    const summary = {
        call_ms: CALL_MS,
        extraction_asked_ms_behind_typed: askedAt - typedAt,
        task_started_ms_behind_ask: startedAt - askedAt,
        task_took_ms: endedAt - startedAt,
        again,
    };
    await world.end();
    return summary;
}

/**
 * The session of the second harness is ended 300 ms behind the extraction's ask, while the extractor answers
 * `CALL_MS` behind that ask: whether the harness's own end waits for a reading that is under way.
 */
async function endInside(cell: Cell, world: World, say: Say): Promise<Record<string, unknown>> {
    const saved = await opening(cell, world, say);
    const release = world.keepBack();
    const turn = world.type(CORRECTION.typed);
    await world.until(
        "the extraction of the correction asked",
        () => world.asked.extraction.length > 0,
    );
    const askedAt = world.asked.extraction[0] as number;
    setTimeout(release, Math.max(0, CALL_MS - (clock() - askedAt)));
    await Promise.race([turn, Bun.sleep(60_000)]);
    await Bun.sleep(Math.max(0, 300 - (clock() - askedAt)));
    const endSentAt = clock();
    await world.end();
    const goneAt = clock();
    const isStored = await world
        .stored(CORRECTION, STEP_MS)
        .then(() => true)
        .catch(() => false);
    const summary = {
        call_ms: CALL_MS,
        end_sent_ms_behind_ask: endSentAt - askedAt,
        harness_gone_ms_behind_ask: goneAt - askedAt,
        stored: isStored,
        waited_ms: STEP_MS,
        asks: world.asked.extraction.length,
        rows: world.rows(),
    };
    say("the session ended inside the extraction", summary);
    const behind = await taskStartsAgain(
        say,
        "behind an end inside the extraction",
        world.dataDir,
        world.place,
        saved,
    );
    return { ...summary, behind };
}

const PLAYS: Record<
    string,
    (cell: Cell, world: World, say: Say) => Promise<Record<string, unknown>>
> = {
    held,
    "end-inside": endInside,
    race,
    "cut-end": (cell, world, say) => cut(cell, world, say, "end"),
    "cut-restart": (cell, world, say) => cut(cell, world, say, "restart"),
    late,
    floor: (cell, world, say) => floor(cell, world, say, 0),
    "slow-turn": (cell, world, say) => floor(cell, world, say, 5_000),
};

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    if (OUT) mkdirSync(OUT, { recursive: true });
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "hw-"))));
    process.env.TMPDIR = own;
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    const plays = (process.env.H355_PLAYS ?? Object.keys(PLAYS).join(",")).split(",");
    const cells = (process.env.H355_CELLS ?? CELLS.map((_, index) => index).join(","))
        .split(",")
        .map((index) => CELLS[Number(index)] as Cell);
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
        for (const play of plays) {
            const run = PLAYS[play];
            if (!run) throw new Error(`no play "${play}"`);
            for (const cell of cells) {
                const name = nameOf(cell);
                const say: Say = (what, more = {}) => note(name, play, what, more);
                let world: World | undefined;
                try {
                    world = await openWorld(cell, fixtureBin);
                    say("summary", await run(cell, world, say));
                } catch (error) {
                    failed += 1;
                    console.error(error);
                    say("failed", {
                        error: String(error instanceof Error ? error.message : error).slice(
                            0,
                            2_000,
                        ),
                    });
                } finally {
                    await world?.close().catch((error) => console.error(error));
                }
            }
        }
    } finally {
        removeFixtureRoot(own);
    }
    return failed === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(await main());
