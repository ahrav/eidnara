#!/usr/bin/env bun
/**
 * Shows whether a decision that a person types in one harness stands in the other behind a restart of the daemon,
 * and whether the correction typed there is what the first harness and the gateway's tool mode find behind the next
 * restart. Each cell walks this in Pi and OpenCode over the fixture daemon, from a data root and a home of its own.
 * Run it from `packages/e2e-tests`, with `TMPDIR` set to a directory of the run:
 *
 *     bun scripts/typed-walk.ts
 *
 * It builds the fixture daemon, unless `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN` names one, and takes the rest as it was
 * built last. From the repository's root:
 *
 *     cargo +1.98 build -p daemon --bin eidnara-host --locked
 *     bun run --cwd packages/shm-native build
 *     bun run --cwd packages/opencode-plugin build
 *     bun run --cwd packages/e2e-tests ensure:pi-dist
 *
 * `opencode` and `node` on `PATH` have to be the pinned ones. The first run of a machine installs the pinned Pi from the
 * package registry; no cell calls an address but the loopback.
 *
 * The model is scripted, and its extractor names the stored rule that a message changes. Where a model names none, both
 * rules stand, which no cell shows. The status is 0 where every cell showed what its row expects, and 1 otherwise.
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { captureAnswer } from "../src/bedrock-peer/answers";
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
import { isExecutableFile } from "../src/rust-runner/daemon-examples";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import {
    RULE as DECISION,
    memoryBlock,
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
    storedStatements,
    type Talk,
} from "../src/standing-rules";
import { isolate } from "./pair-memory";

const OLD_VALUE = "zq17";
const NEW_VALUE = "kw83";
const corrected = DECISION.typed.replace(OLD_VALUE, NEW_VALUE);
const CORRECTION: Rule = { typed: corrected, quote: corrected, stated: corrected };

const QUESTION = "What is left to do here?";
/** Words of both rules, and of neither value. */
const SEARCH = "temporary file prefix";

type Harness = "Pi" | "OpenCode";
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");

const PLACES = {
    root: "at a checkout's root",
    bare: "in a directory with no repository",
    link: "in a directory with no repository, through a link",
    below: "two levels below a checkout's root",
};
type Place = keyof typeof PLACES;

/**
 * What a reader shows of the two rules: "the decision" or "the correction" where one stands whole, "a word of" it where
 * its value stands in any other form, and "nothing". So "the correction" alone says that no word of the old value is
 * left.
 */
type Shown = string;
/** The block of the second harness's first request, that of the first harness behind the correction, and the Read. */
type Reading = readonly [before: Shown, after: Shown, read: Shown];

export interface Cell {
    readonly first: Harness;
    readonly place: Place;
    /** The first session ends before its statement is read for memory. */
    readonly endsEarly?: true;
    readonly expects: Reading;
    /** While this stands, the cell expects what the fault shows, and fails where it shows anything else. */
    readonly limit?: { readonly ticket?: number; readonly clause: string; readonly shows: Reading };
}

const RETRIEVED: Reading = ["the decision", "the correction", "the correction"];
/** The clause of the two cells below a root, where Pi and the tool mode go by the checkout and OpenCode does not. */
const OWN_PROJECT = "below a checkout's root OpenCode keeps another project";

const inBothOrders = (cell: Omit<Cell, "first">): Cell[] =>
    (["Pi", "OpenCode"] as const).map((first) => ({ first, ...cell }));

export const CELLS: readonly Cell[] = [
    ...inBothOrders({ place: "root", expects: RETRIEVED }),
    ...inBothOrders({ place: "bare", expects: RETRIEVED }),
    ...inBothOrders({ place: "link", expects: RETRIEVED }),
    {
        first: "Pi",
        place: "below",
        expects: RETRIEVED,
        limit: { clause: OWN_PROJECT, shows: ["nothing", "the decision", "the decision"] },
    },
    {
        first: "OpenCode",
        place: "below",
        expects: RETRIEVED,
        limit: { clause: OWN_PROJECT, shows: ["nothing", "the decision", "the correction"] },
    },
    ...inBothOrders({
        place: "root",
        endsEarly: true,
        expects: ["nothing", "the correction", "the correction"],
        limit: {
            ticket: 1678,
            clause: "a statement read late replaced the correction",
            shows: ["nothing", "the decision", "the decision"],
        },
    }),
];

export const nameOf = ({ first, place, endsEarly }: Cell): string =>
    `${first} first, ${PLACES[place]}${endsEarly ? ", the first session ends early" : ""}`;

/** A data root with its daemon, a place, and the two harnesses that a cell opens there, one at a time. */
export interface World {
    /** What the world saw of an answer that is held, as it came about. */
    readonly record: readonly string[];
    /** The process id of the daemon that runs. */
    daemon(): number;
    restart(): Promise<void>;
    open(harness: Harness): Promise<void>;
    /** Types `text` in the open session and returns the first request that the harness sent for it. */
    say(text: string): Promise<CapturedBedrockRequest>;
    /** Waits until the memory of the open session's project holds the statement of `rule`. */
    stored(rule: Rule): Promise<void>;
    /** How many messages of that project, from either harness, wait to be read for memory. */
    waiting(): Promise<number>;
    /** Waits until no more than `left` of them do. */
    unread(left: number): Promise<void>;
    /** Holds the answer to the next extraction. `asked` settles once the request for it is there. */
    hold(): { asked(): Promise<void>; release(): void };
    /** Ends the open session, and returns once its harness is gone. */
    end(): Promise<void>;
    /** What the tool mode, bound to the place, gives of each result of one Find. */
    read(query: string): Promise<string[]>;
    close(): Promise<void>;
}

/** `rules` are the ones that stand whole in `text`. */
function shown(text: string, rules: readonly string[]): Shown {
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

/** What the block of a session's first request shows. An old value counts in the messages around it as well. */
const shownInBlock = (request: CapturedBedrockRequest): Shown =>
    shown(`${memoryBlock(request)}\n${request.request?.messages ?? ""}`, standingRules(request));

async function restart(world: World): Promise<void> {
    const before = world.daemon();
    await world.restart();
    if (world.daemon() === before) throw new Error("the daemon was not restarted");
}

const EARLY_END = "extraction asked, session ended, answer released";

/** States the decision in a first session, which ends behind the reading of it for memory or, held back, before. */
async function decide({ first, endsEarly }: Cell, world: World): Promise<void> {
    await world.open(first);
    if (!endsEarly) {
        await world.say(DECISION.typed);
        await world.stored(DECISION);
        await world.end();
        return;
    }
    const held = world.hold();
    await world.say(DECISION.typed);
    await held.asked();
    await world.end();
    held.release();
    const record = world.record.join(", ");
    if (record !== EARLY_END) throw new Error(`the order "${record}"`);
}

/** Walks the cell, each act once. */
async function walk(cell: Cell, world: World): Promise<Reading> {
    await decide(cell, world);
    await restart(world);

    await world.open(other(cell.first));
    const left = await world.waiting();
    const before = shownInBlock(await world.say(QUESTION));
    await world.say(CORRECTION.typed);
    await world.stored(CORRECTION);
    // What waited ahead of this session is the other harness's to read. What this one leaves, nobody reads later on.
    await world.unread(left);
    await world.end();
    await restart(world);

    await world.open(cell.first);
    if (cell.endsEarly) {
        // OpenCode reads what waits for memory behind a turn, and so behind that session's first request. The cell judges
        // the first request behind the late reading and not a race with it, so one more session asks.
        await world.say(QUESTION);
        await world.unread(0);
        await world.end();
        await world.open(cell.first);
    }
    const after = shownInBlock(await world.say(QUESTION));
    const read = await world.read(SEARCH);
    await world.end();
    return [before, after, shown(read.join("\n"), read)];
}

const spelled = ([before, after, read]: Reading): string =>
    `${before}, then ${after}, and ${read} by the tool mode's Read`;

/** Runs the cells one behind another, prints a line for each and one with the counts, and returns the exit status. */
export async function runCells(
    cells: readonly Cell[],
    openWorld: (cell: Cell) => Promise<World>,
    print: (line: string) => void,
): Promise<number> {
    let expected = 0;
    let limits = 0;
    for (const cell of cells) {
        const { limit } = cell;
        const wanted = spelled(limit?.shows ?? cell.expects);
        let got: string;
        try {
            const world = await openWorld(cell);
            try {
                got = spelled(await walk(cell, world));
            } finally {
                await world.close();
            }
        } catch (error) {
            console.error(error);
            got = String(error instanceof Error ? error.message : error).split("\n", 1)[0] ?? "";
        }
        if (got !== wanted) {
            print(`${nameOf(cell)}: expected ${wanted}; read ${got}`);
            continue;
        }
        expected += 1;
        if (limit) limits += 1;
        const known = `known limit${limit?.ticket ? `, ticket #${limit.ticket}` : ""}`;
        print(`${nameOf(cell)}: ${limit ? `${known}: ${limit.clause}` : "retrieved, retrieved"}`);
    }
    print(`${expected} cells as expected, ${limits} of them known limits`);
    return expected === cells.length ? 0 : 1;
}

interface Extraction {
    decisions: { memories: { quote: string; replaces?: string }[] }[];
}

/** The extractor's answer: a message that states one rule gives it, in place of the other where that is stored. */
export function extraction(prompt: string): string {
    const answer: Extraction = JSON.parse(
        captureAnswer(prompt, scriptedCaptures([DECISION, CORRECTION])),
    );
    const { existing_memories: stored }: { existing_memories: { id: string; content: string }[] } =
        JSON.parse(prompt.slice(prompt.indexOf("{")));
    for (const memory of answer.decisions.flatMap(({ memories }) => memories)) {
        const changed = memory.quote === DECISION.quote ? CORRECTION : DECISION;
        memory.replaces = stored.find(({ content }) => content.includes(changed.quote))?.id;
    }
    return JSON.stringify(answer);
}

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const WAIT_MS = 180_000;
/** The fixture binds its control socket in the data root, and a socket's path has 107 bytes at most. */
const DATA_ROOT_BYTES = 82;

/** Makes the place in `workdir` and returns the name by which a harness enters it. */
function makePlace(place: Place, workdir: string): string {
    if (place === "bare") return workdir;
    if (place === "link") {
        const link = `${workdir}-link`;
        symlinkSync(workdir, link);
        return link;
    }
    const made = Bun.spawnSync(["git", "init", "--quiet", workdir]);
    if (made.exitCode !== 0) throw new Error(`git init: ${made.stderr}`);
    if (place === "root") return workdir;
    const below = join(workdir, "docs", "plans");
    mkdirSync(below, { recursive: true });
    return below;
}

/** One Find by the tool mode of `eidnara-host`, bound to the project at `directory`, and the Read of each result. */
async function readByTools(dataDir: string, directory: string, query: string): Promise<string[]> {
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
        timeout: WAIT_MS,
    });
    let log = "";
    server.stderr.on("data", (chunk: Buffer) => {
        log += chunk;
    });
    await once(server, "spawn");
    try {
        const lines = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
        const call = async (name: string, args: object) => {
            const params = { name, arguments: args };
            const request = { jsonrpc: "2.0", id: name, method: "tools/call", params };
            server.stdin.write(`${JSON.stringify(request)}\n`);
            const { value: line } = await lines.next();
            const answer = line && JSON.parse(line).result?.structuredContent;
            if (!answer || answer.refusal) throw new Error(`${name} answered ${line}\n${log}`);
            return answer;
        };
        const { results, sources } = await call("memory_find", {
            query,
            sources: ["memory"],
            limit: 8,
        });
        if (sources[0].outcome !== "complete")
            throw new Error(`memory_find searched ${JSON.stringify(sources)}`);
        const texts: string[] = [];
        for (const { source, key, revision } of results) {
            const { outcome, content } = await call("memory_read", { source, key, revision });
            if (outcome !== "content") throw new Error(`memory_read answered ${outcome}`);
            texts.push(content.summary, content.rationale);
        }
        return texts;
    } finally {
        await stopChild(server);
    }
}

/** A session's harness. Pi's project is the checkout, and OpenCode's the directory in which it was started. */
interface Started {
    readonly talk: Talk;
    readonly project: string;
    end(): Promise<void>;
}

/** Starts the cell's daemon and what stands in for the model of both harnesses. */
async function openWorld(cell: Cell, fixtureBin: string): Promise<World> {
    const opened: Disposable[] = [];
    const close = () => disposeAll(opened);
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const place = makePlace(cell.place, env.workdir);
        const pi = { ...createPiIsolatedEnv(), workdir: place };
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, sentinel } = product.peers;
        live.says = (caller, { lastUser }) =>
            caller === "memory_capture" ? extraction(lastUser) : undefined;
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, env.workdir);

        const start = async (harness: Harness): Promise<Started> => {
            if (harness === "Pi") {
                const talk = piTalk(product.peers, pi, host, { PWD: place });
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
                extraEnv: { ...AWS_ENV, PWD: place, HOME: home, OPENCODE_TEST_HOME: home },
            });
            const talk = await opencodeTalk(product.peers, opencode.env, host, opencode);
            return { talk, project: place, end: opencode.kill };
        };

        const record: string[] = [];
        let session: Started | undefined;
        let id = "";
        const running = (): Started => {
            if (!session) throw new Error("no session is open");
            return session;
        };
        const end = async (): Promise<void> => {
            await session?.end();
            session = undefined;
            if (live.holds) record.push("session ended");
        };
        const waiting = async (): Promise<number> => {
            const request = { method: "memory.capture.status", session_id: id };
            const status = await host.contextRequest(identity(), request);
            // `failed` counts a waiting message with an earlier error too, so only more of them than wait show one given up.
            if (Number(status.failed) > Number(status.pending))
                throw new Error(`a message was given up: ${JSON.stringify(status)}`);
            return Number(status.pending);
        };
        const identity = () => ({
            ...running().talk.identity(id),
            project_root: running().project,
        });
        const until = async (what: string, holds: () => boolean | Promise<boolean>) => {
            const probe = async () => (await holds()) || undefined;
            await waitFor(what, probe, WAIT_MS, running().talk.diagnostics);
        };
        opened.unshift({ dispose: end });
        return {
            record,
            daemon: () => JSON.parse(readFileSync(host.connectionFile, "utf8")).pid,
            async restart() {
                await host.restartHost();
                await awaitStore(host, env.workdir);
            },
            async open(harness) {
                session = await start(harness);
                id = await session.talk.open();
            },
            async say(text) {
                const { talk } = running();
                const earlier = requestsFor(live, text).length;
                await talk.prompt(text);
                const request = requestsFor(live, text)[earlier];
                if (!request) throw new Error(`no request for "${text}"\n${talk.diagnostics()}`);
                return request;
            },
            stored: (rule) =>
                until(`"${rule.quote}" stored`, async () =>
                    (await storedStatements(host, identity())).has(shownAs(rule)),
                ),
            waiting,
            unread: (left) =>
                until(`all but ${left} messages read`, async () => (await waiting()) <= left),
            hold() {
                const released = Promise.withResolvers<void>();
                live.holds = ({ caller }) => {
                    if (caller !== "memory_capture") return undefined;
                    record.push("extraction asked");
                    return released.promise;
                };
                return {
                    asked: () => until("the extraction asked", () => record.length > 0),
                    release() {
                        live.holds = undefined;
                        record.push("answer released");
                        released.resolve();
                    },
                };
            },
            end,
            read: (query) => readByTools(env.dataDir, place, query),
            close,
        };
    } catch (error) {
        await close().catch(() => undefined);
        throw error;
    }
}

/** Throws where the cells could not stand below `own`, before anything is started. */
function refuseUnfit(own: string): void {
    // The data root of each cell has a name of this one's length.
    const bytes = Buffer.byteLength(createIsolatedEnv().dataDir);
    if (bytes > DATA_ROOT_BYTES)
        throw new Error(
            `a data root below TMPDIR has ${bytes} bytes, and the fixture takes ${DATA_ROOT_BYTES}: name a shorter TMPDIR`,
        );
    // Four cells want no repository above them, and OpenCode would go by a person's own configuration there.
    for (let dir = own; dir !== dirname(dir); dir = dirname(dir))
        for (const name of [".git", ".opencode", "opencode.json", "opencode.jsonc"])
            if (existsSync(join(dir, name)))
                throw new Error(`TMPDIR lies below ${join(dir, name)}, which the cells would meet`);
}

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = realpathSync(mkdtempSync(join(process.env.TMPDIR, "tw-")));
    process.env.TMPDIR = own;
    // The daemon outlives this process, so a signal ends the run behind the cell at work, which closes its world.
    const stop = new AbortController();
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"])
        process.on(signal, () => stop.abort(new Error(`stopped by ${signal}`)));
    try {
        refuseUnfit(own);
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(sources.reason);
        if (!isExecutableFile(HOST_BIN)) throw new Error(`${HOST_BIN} is not built`);
        // Ahead of `isolate`, which keeps npm from the registry.
        ensurePiInstall();
        isolate(own);
        // OpenCode's plugin reads messages for memory in a project of its own, which needs a project's configuration.
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = resolve(await buildDirectHostFixture());
        const open = async (cell: Cell) => {
            stop.signal.throwIfAborted();
            return openWorld(cell, fixtureBin);
        };
        return await runCells(CELLS, open, console.log);
    } finally {
        rmSync(own, { recursive: true, force: true });
    }
}

if (import.meta.main) process.exit(await main());
