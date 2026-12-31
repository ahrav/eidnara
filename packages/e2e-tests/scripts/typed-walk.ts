#!/usr/bin/env bun
/**
 * Shows whether a decision that a person types in one harness stands in the other behind a restart of the daemon,
 * and whether the correction typed there is what the first harness and the gateway's tool mode find behind the next
 * restart. Each cell walks this in Pi and OpenCode over the fixture daemon, from a data root and a home of its own. In the
 * cells whose row states its reading, a host's task uses the decision, is stopped half way, and goes on behind the last
 * restart.
 *
 * Run it from `packages/e2e-tests`, with `TMPDIR` set to a directory of the run. Its real path has 41 bytes at most, and
 * no directory above it holds a repository or what Pi or OpenCode would read:
 *
 *     bun scripts/typed-walk.ts
 *
 * It builds the fixture daemon, unless `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN` names one, and takes the rest as it was
 * built last, in Cargo's default target directory. From the repository's root:
 *
 *     cargo +1.98 build -p daemon --bin eidnara-host --locked
 *     cargo +1.98 build --locked -p portable-conformance --example resumed_task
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
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import type { Readable } from "node:stream";
import { requireTrustedAncestors } from "../src/atomic-publish";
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
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import {
    RULE as DECISION,
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
    storedStatements,
    type Talk,
} from "../src/standing-rules";
import { INSTRUCTION_FILES, isolate } from "./pair-memory";

const OLD_VALUE = "zq17";
const NEW_VALUE = "kw83";
const corrected = DECISION.typed.replace(OLD_VALUE, NEW_VALUE);
const CORRECTION: Rule = { typed: corrected, quote: corrected, stated: corrected };
/**
 * The correction in words that hold none of the words of the task's query (outside seat h447): the value is the
 * correction's, and no word of `SEARCH` stands in it.
 */
const reworded = `Scratch names start with ${NEW_VALUE} from now on.`;
const REWORDED: Rule = { typed: reworded, quote: reworded, stated: reworded };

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
/** What the host's task printed once it was started again, and what the gateway told it of the record that it had used. */
type Used = readonly [printed: Shown, told: string];
/**
 * The same of the task that was begun with `--listing` (a prototype of outside seat h399), and what it shows of the
 * records that its query names since its first half.
 */
type Listed = readonly [printed: Shown, told: string, since: Shown];
/**
 * The block of the second harness's first request, that of the first harness behind the correction, the Read, and the
 * host's task, which runs in a cell whose row states what it reads, as the task with the listing does, and as a clean
 * run of the task does, which is begun and started again once everything else is read.
 */
type Reading = readonly [
    before: Shown,
    after: Shown,
    read: Shown,
    task?: Used,
    listed?: Listed,
    clean?: Shown,
];

export interface Cell {
    readonly first: Harness;
    readonly place: Place;
    /** The first session ends before its statement is read for memory. */
    readonly endsEarly?: true;
    /** The extractor names no stored rule that a message changes, so the correction is a record of its own. */
    readonly namesNone?: true;
    /**
     * Nobody types the correction: it is put beside the decision through the seeding mode, as a record of the kind that
     * the memory tool writes.
     */
    readonly byTool?: true;
    /** The person types the correction in words that hold none of the task's query (outside seat h447). */
    readonly reworded?: true;
    readonly expects: Reading;
    /** While this stands, the cell expects what the fault shows, and fails where it shows anything else. */
    readonly limit?: { readonly ticket?: number; readonly clause: string; readonly shows: Reading };
}

const RETRIEVED = ["the decision", "the correction", "the correction"] as const;
const USED: Reading = [...RETRIEVED, ["the correction", "changed"]];
/** What the statement asks of a cell of the listing's: the correction by each of the three tasks. */
const USED_BY_BOTH: Reading = [
    ...RETRIEVED,
    ["the correction", "changed"],
    ["the correction", "changed", "nothing"],
    "the correction",
];
/**
 * What the statement asks where the decision is read late, behind the stored correction, and the tasks are begun behind
 * the correction, since no decision stands before: each task has the correction from its start.
 */
const HELD_FROM_THE_START: Reading = [
    "nothing",
    "the correction",
    "the correction",
    ["the correction", "content"],
    ["the correction", "content", "nothing"],
    "the correction",
];
/** The clause of the two cells below a root, where Pi and the tool mode go by the checkout and OpenCode does not. */
const OWN_PROJECT = "below a checkout's root OpenCode keeps another project";

const inBothOrders = (cell: Omit<Cell, "first">): Cell[] =>
    (["Pi", "OpenCode"] as const).map((first) => ({ first, ...cell }));

export const CELLS: readonly Cell[] = [
    ...inBothOrders({ place: "root", expects: USED }),
    ...inBothOrders({ place: "bare", expects: USED }),
    ...inBothOrders({ place: "link", expects: USED }),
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

/**
 * The cells of outside seat h399, which `TYPED_WALK_CELLS=listing` runs in the place of the others: a correction that
 * is a record of its own, since its extractor names no stored rule or since a tool wrote it, and a correction under the
 * decision's key, each with the task that keeps a listing and a clean run of the task beside the stopped one.
 */
export const LISTING_CELLS: readonly Cell[] = [
    ...inBothOrders({ place: "root", namesNone: true, expects: USED_BY_BOTH }),
    ...inBothOrders({ place: "bare", namesNone: true, expects: USED_BY_BOTH }),
    ...inBothOrders({ place: "root", byTool: true, expects: USED_BY_BOTH }),
    ...inBothOrders({ place: "bare", byTool: true, expects: USED_BY_BOTH }),
    ...inBothOrders({ place: "root", namesNone: true, reworded: true, expects: USED_BY_BOTH }),
    ...inBothOrders({ place: "bare", namesNone: true, reworded: true, expects: USED_BY_BOTH }),
    ...inBothOrders({ place: "root", expects: USED_BY_BOTH }),
    ...inBothOrders({ place: "root", endsEarly: true, expects: HELD_FROM_THE_START }),
];

export const nameOf = ({ first, place, endsEarly, namesNone, byTool, reworded }: Cell): string =>
    `${first} first, ${PLACES[place]}${endsEarly ? ", the first session ends early" : ""}${
        namesNone ? ", the extractor names no stored rule" : ""
    }${byTool ? ", the correction is a tool's record" : ""}${
        reworded ? ", the correction holds no word of the task's query" : ""
    }`;

/** The messages of a project, from either harness, that wait to be read for memory and that have been. */
interface Queue {
    readonly pending: number;
    readonly completed: number;
}

/** A memory as the tool mode's Read gives it. */
export interface Memory {
    readonly summary: string;
    readonly rationale: string;
}

/** The host's task, which keeps what it used between its two starts. */
export interface HostTask {
    /** Starts the task, reads what it says up to its half-way line, and stops it there. */
    begin(): Promise<void>;
    /** Starts it again and returns what it was told of the record that it had used, and the memory that it printed. */
    resume(): Promise<{
        readonly told: string;
        readonly content: Memory;
        readonly named_since?: readonly {
            readonly content: Memory;
            readonly ahead: boolean;
            readonly alike: number;
            readonly label?: string;
        }[];
        /** The records that were made behind the task's mark, with `--since` (a prototype of outside seat h447). */
        readonly made_since?: readonly {
            readonly content: Memory;
            readonly alike: number;
            readonly label?: string;
        }[];
    }>;
}

/** A data root with its daemon, a place, and the two harnesses that a cell opens there, one at a time. */
export interface World {
    /** What the world saw of an answer that is held, as it came about, and of a decision that is read late. */
    readonly record: readonly string[];
    /** Names the daemon that runs, by an id of its own. */
    daemon(): string;
    restart(): Promise<void>;
    open(harness: Harness): Promise<void>;
    /** Types `text` in the open session and returns the first request that the harness sent for it. */
    say(text: string): Promise<CapturedBedrockRequest>;
    /** Waits until the memory of the open session's project holds the statement of `rule`. */
    stored(rule: Rule): Promise<void>;
    /** The queue of that project. */
    queue(): Promise<Queue>;
    /** Waits until no more than `goal.pending` of its messages wait and `goal.completed` have been read. */
    drained(goal: Queue): Promise<void>;
    /** Holds the answer to an extraction of the decision. `asked` settles once the request for it is there. */
    hold(): { asked(): Promise<void>; release(): void };
    /** Ends the open session, and returns once its harness is gone. */
    end(): Promise<void>;
    /** What the tool mode, bound to the place, gives of each result of one Find. */
    read(query: string): Promise<Memory[]>;
    readonly task: HostTask;
    /** The same task, begun and started again with `--listing`. */
    readonly listing?: HostTask;
    /** The same task, begun and started again with `--since` (outside seat h447). */
    readonly marking?: HostTask;
    /** The same task with a state file of its own, for a run from its start once everything else is read. */
    readonly clean?: HostTask;
    /** Puts a record with this summary beside the project's others, as the memory tool writes one. */
    put?(summary: string): Promise<void>;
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
        // The reworded correction stands whole as a rule of its own; any other form of the value is the correction's.
        ...(rules.includes(shownAs(REWORDED))
            ? ["the correction in other words"]
            : held(CORRECTION, NEW_VALUE, "the correction")),
    ];
    return all.join(" and ") || "nothing";
}

/** What memories show: a rule by a summary, and an old value by either text. */
function shownIn(memories: readonly Memory[]): Shown {
    const texts = memories.flatMap(({ summary, rationale }) => [summary, rationale]).join("\n");
    const summaries = memories.map(({ summary }) => summary);
    return shown(texts, summaries);
}

/**
 * What a session's first request shows: a rule by the last block, and an old value by each block of the system text and
 * by all of the messages.
 */
function shownFirst(captured: CapturedBedrockRequest): Shown {
    const { system, messages } = captured.request ?? { system: "", messages: "" };
    const blocks = system.match(/<project-memory>\n[\s\S]*?<\/project-memory>/g) ?? [];
    return shown([...blocks, messages].join("\n"), standingRules(captured));
}

async function restart(world: World): Promise<void> {
    const before = world.daemon();
    await world.restart();
    if (world.daemon() === before) throw new Error("the daemon was not restarted");
}

const EARLY_END = "extraction asked, session ended, answer released";
const READ_LATE = "decision read behind the stored correction";
/** The lines of the task with the mark (outside seat h447), which `runCells` prints behind their cell's. */
const MARKED: string[] = [];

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

/** What the row that the cell is held to reads: its limit's while one stands. */
const heldTo = ({ expects, limit }: Cell): Reading => limit?.shows ?? expects;

/** Walks the cell, each act once. */
async function walk(cell: Cell, world: World): Promise<Reading> {
    await decide(cell, world);
    const [, , , runsTask, runsListing] = heldTo(cell);
    // Where the first session ends early, no decision stands yet, and a task is begun behind the correction.
    const begin = async (): Promise<void> => {
        if (runsTask) await world.task.begin();
        if (runsListing) await world.listing?.begin();
        if (runsListing) await world.marking?.begin();
    };
    if (!cell.endsEarly) await begin();
    await restart(world);

    await world.open(other(cell.first));
    const { pending, completed } = await world.queue();
    const before = shownFirst(await world.say(QUESTION));
    if (cell.byTool && world.put) {
        await world.put(CORRECTION.quote);
        // One turn, with what was typed and its answer.
        await world.drained({ pending, completed: completed + 2 });
    } else {
        const said = cell.reworded ? REWORDED : CORRECTION;
        await world.say(said.typed);
        await world.stored(said);
        // Two turns, each with what was typed and its answer. What waited ahead of them is the other harness's to read,
        // and what this session would leave, nobody reads later on.
        await world.drained({ pending, completed: completed + 4 });
    }
    if (cell.endsEarly) await begin();
    await world.end();
    await restart(world);

    await world.open(cell.first);
    if (cell.endsEarly) {
        // OpenCode reads what waits for memory behind a turn, and so behind that session's first request. The cell judges
        // the first request behind the late reading and not a race with it, so one more session asks.
        await world.say(QUESTION);
        await world.drained({ pending: 0, completed: 0 });
        if (!world.record.includes(READ_LATE)) throw new Error(`no ${READ_LATE}`);
        await world.end();
        await world.open(cell.first);
    }
    const after = shownFirst(await world.say(QUESTION));
    const read = shownIn(await world.read(SEARCH));
    await world.end();
    if (!runsTask) return [before, after, read];
    const { told, content } = await world.task.resume();
    const used: Used = [shownIn([content]), told];
    if (!runsListing || !world.listing) return [before, after, read, used];
    const listed = await world.listing.resume();
    const named = listed.named_since ?? [];
    // Each record's place by the query, its likeness to the task's record and its label stand behind what the records show.
    const marks = named.map(
        ({ ahead, alike, label }) =>
            `${ahead ? "ahead" : "behind"}, ${alike} hundredths alike, ${label ? `marked \`${label}\`` : "no label"}`,
    );
    const shows = shownIn(named.map((record) => record.content));
    const since = marks.length > 0 ? `${shows} (${marks.join("; ")})` : shows;
    const both: Listed = [shownIn([listed.content]), listed.told, since];
    if (world.marking) {
        // Seat h447's arm stands in a line of its own behind the cell's, and is held to no expectation.
        const marked = await world.marking.resume();
        const made = marked.made_since ?? [];
        const likeness = made.map(
            ({ alike, label }) =>
                `${alike} hundredths alike, ${label ? `marked \`${label}\`` : "no label"}`,
        );
        const shows = shownIn(made.map((record) => record.content));
        const record = "content" in marked ? shownIn([marked.content]) : "no record";
        const named = likeness.length > 0 ? `${shows} (${likeness.join("; ")})` : shows;
        MARKED.push(
            `${nameOf(cell)}: ${record} by the task with the mark, told \`${marked.told}\`, with ${named} made since`,
        );
    }
    if (!world.clean) return [before, after, read, used, both];
    await world.clean.begin();
    const fresh = await world.clean.resume();
    return [before, after, read, used, both, shownIn([fresh.content])];
}

function spelled([before, after, read, task, listed, clean]: Reading): string {
    const harnesses = `${before}, then ${after}, and ${read} by the tool mode's Read`;
    if (!task) return harnesses;
    const [printed, told] = task;
    const tasks = `${harnesses}, and ${printed} by the host's task, told \`${told}\``;
    if (!listed) return tasks;
    const [again, word, since] = listed;
    const both = `${tasks}, and ${again} by the task with the listing, told \`${word}\`, with ${since} named since`;
    return clean === undefined ? both : `${both}, and ${clean} by a clean run of the task`;
}

/**
 * Runs the cells one behind another, prints a line on the host's task, one for each cell and one with the counts, and
 * returns the exit status.
 */
export async function runCells(
    cells: readonly Cell[],
    openWorld: (cell: Cell) => Promise<World>,
    print: (line: string) => void,
): Promise<number> {
    let expected = 0;
    let limits = 0;
    print(
        "The host's task is the example `resumed_task`; it stands in the place of another system's host.",
    );
    for (const cell of cells) {
        const { limit } = cell;
        const [, , , task] = heldTo(cell);
        const wanted = spelled(heldTo(cell));
        // A cell with an error fails by it, whatever the error says and also where it comes at the close.
        const errors: unknown[] = [];
        const note = (error: unknown) => {
            console.error(error);
            errors.push(error);
        };
        const world = await openWorld(cell).catch(note);
        const reading = world && (await walk(cell, world).catch(note));
        await world?.close().catch(note);
        const [error] = errors;
        const got = reading && errors.length === 0 ? spelled(reading) : undefined;
        const marked = MARKED.splice(0);
        if (got !== wanted) {
            const message = String(error instanceof Error ? error.message : error).split(
                "\n",
                1,
            )[0];
            print(`${nameOf(cell)}: expected ${wanted}; read ${got ?? message}`);
            for (const line of marked) print(line);
            continue;
        }
        expected += 1;
        if (limit) limits += 1;
        const known = `known limit${limit?.ticket ? `, ticket #${limit.ticket}` : ""}`;
        const used = task ? `, and used by the host's task, resumed and told \`${task[1]}\`` : "";
        const passed = limit ? `${known}: ${limit.clause}` : `retrieved, retrieved${used}`;
        print(`${nameOf(cell)}: ${passed}`);
        for (const line of marked) print(line);
    }
    print(`${expected} cells as expected, ${limits} of them known limits`);
    return expected === cells.length ? 0 : 1;
}

interface Extraction {
    decisions: { memories: { quote: string; replaces?: string }[] }[];
}

/** The messages of an extraction's prompt and the memories that it offers. */
function asked(prompt: string): {
    messages: { role: string; text: string }[];
    existing_memories: unknown;
} {
    return JSON.parse(prompt.slice(prompt.indexOf("{")));
}

/** Whether an extraction is asked of a message in which the user typed the decision. */
export const asksOfDecision = (prompt: string): boolean =>
    asked(prompt).messages.some(
        ({ role, text }) => role === "user" && text.includes(DECISION.typed),
    );

/**
 * The extractor's answer: a message that states one rule gives it, in place of the other where that is stored and
 * `namesNone` is not set. `record` gets a line where the decision is read behind its correction.
 */
export function extraction(prompt: string, record: string[], namesNone = false): string {
    if (!Array.isArray(asked(prompt).existing_memories))
        throw new Error("the extraction offers no list of stored memories");
    const other = (quote: string) => (quote === DECISION.quote ? CORRECTION.quote : DECISION.quote);
    const captures = scriptedCaptures([DECISION, CORRECTION, REWORDED]).map((capture) => ({
        ...capture,
        replaces: namesNone ? undefined : other(capture.quote),
    }));
    const answer = captureAnswer(prompt, captures);
    for (const { memories } of (JSON.parse(answer) as Extraction).decisions)
        for (const { quote, replaces } of memories)
            if (quote === DECISION.quote && replaces !== undefined) record.push(READ_LATE);
    return answer;
}

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const TASK_BIN = resolve(import.meta.dir, "../../../target/debug/examples/resumed_task");
const WAIT_MS = 180_000;
/**
 * The fixture binds `direct-host-control.sock` in the data root: 25 bytes with its slash, of the 107 that a socket's path
 * has at most.
 */
const DATA_ROOT_BYTES = 82;

/** Makes the place in `workdir` and returns the name by which a harness enters it. */
export function makePlace(place: Place, workdir: string): string {
    if (place === "bare") return workdir;
    if (place === "link") {
        const link = `${workdir}-link`;
        symlinkSync(workdir, link);
        return link;
    }
    // Git goes by nothing of its caller here, neither a repository nor settings.
    const made = Bun.spawnSync(["git", "init", "--quiet", workdir], {
        env: { PATH: process.env.PATH },
    });
    if (made.exitCode !== 0) throw new Error(`git init: ${made.stderr}`);
    if (place === "root") return workdir;
    const below = join(workdir, "docs", "plans");
    mkdirSync(below, { recursive: true });
    return below;
}

/** What the tool mode answers to a Find and to a Read, as far as it is read here. */
interface Answer {
    readonly sources: readonly { readonly outcome: string }[];
    readonly results: readonly { source: string; key: string; revision: number }[];
    readonly outcome: string;
    readonly revision: number;
    readonly content: Memory;
}

const FIND_LIMIT = 8;

/** One Find and the Read of each result. It throws where the Find can have left a match out. */
export async function readAll(
    call: (name: string, args: object) => Promise<Answer>,
    query: string,
): Promise<Memory[]> {
    const args = { query, sources: ["memory"], limit: FIND_LIMIT };
    const { results, sources } = await call("memory_find", args);
    if (sources[0]?.outcome !== "complete" || results.length >= FIND_LIMIT)
        throw new Error(`memory_find: ${results.length} results, ${JSON.stringify(sources)}`);
    const memories: Memory[] = [];
    for (const { source, key, revision } of results) {
        const read = await call("memory_read", { source, key, revision });
        if (read.outcome !== "content" || read.revision !== revision)
            throw new Error(`memory_read: ${read.outcome}, revision ${read.revision}`);
        memories.push(read.content);
    }
    return memories;
}

/** `readAll` by the tool mode of `eidnara-host`, bound to the project at `directory`. */
async function readByTools(dataDir: string, directory: string, query: string): Promise<Memory[]> {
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
        killSignal: "SIGKILL",
    });
    await once(server, "spawn");
    let log = "";
    server.stderr.on("data", (chunk: Buffer) => {
        log = `${log}${chunk}`.slice(-16_384);
    });
    // A server that is gone shows itself by the reply that does not come.
    server.stdin.on("error", () => undefined);
    try {
        const lines = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
        let id = 0;
        const call = async (name: string, args: object): Promise<Answer> => {
            id += 1;
            const params = { name, arguments: args };
            const request = { jsonrpc: "2.0", id, method: "tools/call", params };
            server.stdin.write(`${JSON.stringify(request)}\n`);
            const { value: line } = await lines.next();
            const reply = line && JSON.parse(line);
            const answer = reply?.id === id && reply.result?.structuredContent;
            if (!answer || answer.refusal)
                throw new Error(`${name} answered ${String(line).slice(0, 2_000)}\n${log}`);
            return answer;
        };
        return await readAll(call, query);
    } finally {
        await stopChild(server);
    }
}

/** The most that is read of a task's output, which is more than a result at the contract's bounds. */
const MAX_OUTPUT = 16 * 1024 * 1024;

/** What `stream` gives until `isDone` of its last lines, its end, the bound, or the end of the wait for it, which can cut it. */
async function read(stream: Readable, isDone = (_: string) => false): Promise<string> {
    const chunks: string[] = [];
    // Each look is at what is new and at the longest line that it can end, so the work stays linear in the output.
    let tail = "";
    let length = 0;
    stream.setEncoding("utf8");
    try {
        for await (const chunk of stream) {
            chunks.push(chunk);
            tail = tail.slice(-8_192) + chunk;
            length += chunk.length;
            if (isDone(tail) || length > MAX_OUTPUT) break;
        }
    } catch (error) {
        chunks.push(`\n${error}`);
    }
    return chunks.join("");
}

const isHalfWay = (said: string): boolean => /^resumed_task: half way; .*\n/m.test(said);

/**
 * The task that `program` with `args` runs, the same at both starts, of which none comes behind `stop`. Its output is read
 * for `drainMs` behind its end at most, since a gateway that it left could hold that open.
 */
export function hostTask(
    program: string,
    args: readonly string[],
    env: NodeJS.ProcessEnv,
    { stop, drainMs = 10_000 }: { stop?: AbortSignal; drainMs?: number } = {},
): HostTask {
    const start = async () => {
        stop?.throwIfAborted();
        const task = spawn(program, args, {
            env,
            stdio: "pipe",
            timeout: WAIT_MS,
            killSignal: "SIGKILL",
        });
        const pipes = [task.stdout, task.stderr];
        const drop = () => pipes.map((pipe) => pipe.destroy());
        task.once("exit", () => setTimeout(drop, drainMs).unref());
        // Without its pipes a task that did not start would throw ahead of its error, which nobody would then take.
        await once(task, "spawn");
        return task;
    };
    return {
        async begin() {
            const task = await start();
            let said = "";
            try {
                said = await read(task.stderr, isHalfWay);
            } finally {
                await stopChild(task);
            }
            if (!isHalfWay(said))
                throw new Error(
                    `the host's task ended with no half-way line\n${said.slice(-16_384)}`,
                );
            if (task.signalCode === null)
                throw new Error("the host's task ended by itself half way");
        },
        async resume() {
            const task = await start();
            task.stdin.end();
            const [printed, said, [status]] = await Promise.all([
                read(task.stdout),
                read(task.stderr),
                once(task, "close"),
            ]);
            if (status !== 0)
                throw new Error(`the host's task ended with ${status}\n${said.slice(-16_384)}`);
            return JSON.parse(printed);
        },
    };
}

/**
 * A session's harness. Pi's project is the checkout, and OpenCode's the directory in which it was started, which changes
 * with the limit of the cells below a root.
 */
interface Started {
    readonly talk: Talk;
    readonly project: string;
    end(): Promise<void>;
}

/** Starts the cell's daemon and what stands in for the model of both harnesses. */
async function openWorld(cell: Cell, fixtureBin: string, stop: AbortSignal): Promise<World> {
    const opened: Disposable[] = [];
    /** The first extraction that could not be answered. It fails the cell, at its close if not before. */
    let fault: unknown;
    const close = async () => {
        await disposeAll(opened);
        if (fault) throw fault;
    };
    const record: string[] = [];
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const place = makePlace(cell.place, env.workdir);
        const pi = { ...createPiIsolatedEnv(), workdir: place };
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, sentinel } = product.peers;
        live.says = (caller, { lastUser }) => {
            if (caller !== "memory_capture") return undefined;
            try {
                return extraction(lastUser, record, cell.namesNone);
            } catch (error) {
                fault ??= error;
                return "";
            }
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
        const running = (): Started => {
            if (!session) throw new Error("no session is open");
            return session;
        };
        const end = async (): Promise<void> => {
            await session?.end();
            session = undefined;
            if (live.holds) record.push("session ended");
        };
        const queue = async (): Promise<Queue> => {
            const request = { method: "memory.capture.status", session_id: id };
            const { state, ...counts } = await host.contextRequest(identity(), request);
            const [pending, completed, failed] = [
                counts.pending,
                counts.completed,
                counts.failed,
            ].map(Number);
            // `failed` counts a waiting message with an earlier error too, so only more of them than wait show one given up.
            if (state !== "available" || !(failed <= pending))
                throw new Error(`the queue: ${JSON.stringify({ state, ...counts })}`);
            return { pending, completed };
        };
        const identity = () => ({
            ...running().talk.identity(id),
            project_root: running().project,
        });
        const until = async (what: string, holds: () => boolean | Promise<boolean>) => {
            const probe = async () => {
                stop.throwIfAborted();
                if (fault) throw fault;
                return (await holds()) || undefined;
            };
            await waitFor(what, probe, WAIT_MS, running().talk.diagnostics);
        };
        opened.unshift({ dispose: end });
        return {
            record,
            daemon: () => String(JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id),
            async restart() {
                stop.throwIfAborted();
                await host.restartHost();
                await awaitStore(host, env.workdir);
            },
            async open(harness) {
                stop.throwIfAborted();
                session = await start(harness);
                id = await session.talk.open();
            },
            async say(text) {
                stop.throwIfAborted();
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
            queue,
            drained: (goal) =>
                until(`a queue of ${JSON.stringify(goal)}`, async () => {
                    const { pending, completed } = await queue();
                    return pending <= goal.pending && completed >= goal.completed;
                }),
            hold() {
                const released = Promise.withResolvers<void>();
                live.holds = ({ caller, request }) => {
                    if (caller !== "memory_capture" || fault) return undefined;
                    if (!asksOfDecision(request?.lastUser ?? "")) return undefined;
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
            task: hostTask(
                TASK_BIN,
                [join(home, "task.json"), place, SEARCH, HOST_BIN, "gateway"],
                { XDG_DATA_HOME: env.dataDir },
                { stop },
            ),
            listing: hostTask(
                TASK_BIN,
                ["--listing", join(home, "listing.json"), place, SEARCH, HOST_BIN, "gateway"],
                { XDG_DATA_HOME: env.dataDir },
                { stop },
            ),
            marking: hostTask(
                TASK_BIN,
                ["--since", join(home, "marking.json"), place, SEARCH, HOST_BIN, "gateway"],
                { XDG_DATA_HOME: env.dataDir },
                { stop },
            ),
            clean: hostTask(
                TASK_BIN,
                [join(home, "clean.json"), place, SEARCH, HOST_BIN, "gateway"],
                { XDG_DATA_HOME: env.dataDir },
                { stop },
            ),
            async put(summary) {
                stop.throwIfAborted();
                // The seeding mode writes where its marker stands, in the managed directory of the data root.
                writeFileSync(join(env.dataDir, "eidnara", "portable-seeding.marker"), "");
                const memory = {
                    category: "PROJECT_RULES",
                    summary,
                    rationale: "",
                    source_kind: "assistant",
                    lineage: "eidnara_memory",
                };
                const statement = {
                    workspace: "typed-walk",
                    directory: place,
                    existing_project: true,
                    write: { put: { name: "correction", memory } },
                };
                const seeded = Bun.spawnSync(
                    [HOST_BIN, "gateway", "--seed", JSON.stringify(statement)],
                    { env: { XDG_DATA_HOME: env.dataDir } },
                );
                if (seeded.exitCode !== 0) throw new Error(`the seeding mode: ${seeded.stderr}`);
            },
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
    requireTrustedAncestors(own);
    // Four cells want no repository above them, and the harnesses would go by a person's own files there.
    const names = [".git", ".opencode", "opencode.json", "opencode.jsonc", "CONTEXT.md"];
    const above = [own];
    while (above[0] !== "/") above.unshift(dirname(above[0] as string));
    for (const dir of above)
        for (const name of [...names, ...INSTRUCTION_FILES])
            if (existsSync(join(dir, name)))
                throw new Error(`TMPDIR lies below ${join(dir, name)}, which the cells would meet`);
}

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "tw-"))));
    process.env.TMPDIR = own;
    // A repository that the caller's Git goes by is not the cells'.
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    // The daemon outlives this process, so a signal ends the run at the next act or wait of the cell, whose world closes.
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
        const started = realpathSync(Bun.which("opencode") ?? "");
        if (started !== join(sources.sources.opencodeRoot, "opencode.exe"))
            throw new Error(`${started} is not the pinned OpenCode beside it`);
        for (const built of [HOST_BIN, TASK_BIN])
            if (!isExecutableFile(built)) throw new Error(`${built} is not built`);
        // Ahead of `isolate`, which keeps npm from the registry.
        ensurePiInstall();
        isolate(own);
        // OpenCode's plugin reads messages for memory in a project of its own, which needs a project's configuration.
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = resolve(await buildDirectHostFixture());
        const open = async (cell: Cell) => {
            stop.signal.throwIfAborted();
            return openWorld(cell, fixtureBin, stop.signal);
        };
        // `TYPED_WALK_CELLS=listing` runs the cells that hold the task with the listing beside the other, and no other.
        // `TYPED_WALK_CELLS=reworded` runs the four of them in which the correction holds no word of the task's query.
        const asked = process.env.TYPED_WALK_CELLS;
        const listing =
            asked === "reworded" ? LISTING_CELLS.filter((cell) => cell.reworded) : LISTING_CELLS;
        const cells = asked === "listing" || asked === "reworded" ? listing : CELLS;
        const status = await runCells(cells, open, console.log);
        stop.signal.throwIfAborted();
        return status;
    } finally {
        // It stays, by name, where a daemon in it did not stop.
        removeFixtureRoot(own);
    }
}

if (import.meta.main) process.exit(await main());
