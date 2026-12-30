#!/usr/bin/env bun
/**
 * The rule that came back (outside seat h306, a measurement and no test of the suite). Generated histories of
 * statements about one subject are typed into Pi and OpenCode over the fixture daemon and the scripted peer, as
 * `typed-walk.ts` types its one decision and one correction, and read in a new session by the block of each harness,
 * by the search and by the list. A reference of thirty lines says which statement stands behind each history.
 *
 *     bun scripts/returning-rule.ts gen --seed 306 --count 300 --out <file>
 *     bun scripts/returning-rule.ts run --histories <file> --from 0 --to 10 --variant base --out <dir>
 *     bun scripts/returning-rule.ts table --in <dir> [--in <dir> ...]
 *
 * Run it from `packages/e2e-tests` with `TMPDIR` set to a directory of the run, as the typed walk asks.
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import {
    appendFileSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { parseArgs } from "node:util";
import { kernelClientResolver } from "@eidnara/opencode/hooks/context/kernel-transport";
import { parseMemoryListArgs, renderMemoryList } from "@eidnara/opencode/shared/memory-list";
import {
    memoryMarkOperationId,
    runMemoryMarkCommand,
} from "@eidnara/opencode/shared/memory-mark-command";
import { executeEidnaraSearch } from "@eidnara/opencode/tools/eidnara-search/execute";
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
import { requestsFor, type Talk } from "../src/standing-rules";
import { isolate } from "./pair-memory";

export type Harness = "Pi" | "OpenCode";
export type Kind =
    | "decide"
    | "correct"
    | "return_same"
    | "return_other"
    | "narrow"
    | "negate"
    | "restate_same"
    | "restate_other"
    | "again_after_mark";
export interface Say {
    act: "say";
    kind: Kind;
    text: string;
    /** The rule that the text states: a value, a scope it leaves out, and whether it forbids the value. */
    rule: string;
    harness: Harness;
    /**
     * The answer to the extraction of this statement is held back until the statement after it has been read, so that
     * the two extractions are under way at once. The statement after it has to be typed in the other harness.
     */
    held?: boolean;
    /** The daemon is started anew ahead of the statement. */
    restart: boolean;
}
export interface Mark {
    act: "mark";
    event: "mark_stale" | "explicit_reject";
    harness: Harness;
}
/** The assistant reports what a file holds. It is no statement of the user: it changes no rule and can contest one. */
export interface Observe {
    act: "observe";
    /** What the user asks. */
    text: string;
    /** What the scripted assistant answers. */
    report: string;
    value: string;
    harness: Harness;
    restart: boolean;
}
export type Step = Say | Mark | Observe;
export interface History {
    id: number;
    subject: number;
    steps: Step[];
}

/** A generator that the seed alone decides (mulberry32). */
export function prng(seed: number): () => number {
    let a = seed >>> 0;
    return () => {
        a = (a + 0x6d2b79f5) >>> 0;
        let t = a;
        t = Math.imul(t ^ (t >>> 15), t | 1);
        t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}

const AREAS = [
    "harbour ledger",
    "tide tables",
    "pier registry",
    "cargo manifest",
    "customs forms",
    "pilot roster",
    "berth planner",
    "crane log",
];
const SETTINGS: readonly (readonly [string, readonly string[]])[] = [
    ["indentation", ["tabs", "two spaces", "four spaces", "eight spaces"]],
    ["export format", ["CSV", "Parquet", "JSON lines", "Avro"]],
    ["deploy day", ["Monday", "Wednesday", "Friday", "Sunday"]],
    ["log level", ["debug", "info", "warn", "error"]],
    ["test runner", ["nextest", "cargo test", "bun test", "vitest"]],
];
const SCOPES = ["test fixtures", "staging host", "release branch"];
/** Forty subjects: a setting of an area. */
export const SUBJECTS = AREAS.flatMap((area) =>
    SETTINGS.map(([setting, values]) => ({ area, setting, values })),
);

type Subject = (typeof SUBJECTS)[number];
interface Rule {
    value: string;
    scope?: string;
    never?: true;
}
const keyOf = ({ value, scope, never }: Rule): string =>
    never ? `never ${value}` : scope ? `${value}, except in the ${scope}` : value;
const upper = (text: string): string => `${text.charAt(0).toUpperCase()}${text.slice(1)}`;
/** The sentence of a rule. A plain rule has two wordings, and each sentence shows its rule in its first words. */
function sentence({ area, setting }: Subject, rule: Rule, wording: 1 | 2): string {
    const of = `the ${setting} of the ${area}`;
    if (rule.never) return `Never use ${rule.value} for ${of}.`;
    if (rule.scope) return `Except in the ${rule.scope}, always use ${rule.value} for ${of}.`;
    return wording === 1
        ? `Always use ${rule.value} for ${of}.`
        : `${upper(rule.value)} is ${of} from now on.`;
}
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");

/** Histories of 3 to 12 statements, each about one subject, with the harnesses taking turns. */
export function generate(seed: number, count: number, reports = false): History[] {
    const rand = prng(seed);
    const pick = <T>(from: readonly T[]): T => from[Math.floor(rand() * from.length)] as T;
    const histories: History[] = [];
    for (let id = 0; id < count; id += 1) {
        const subject = id % SUBJECTS.length;
        const about = SUBJECTS[subject] as Subject;
        const statements = 3 + Math.floor(rand() * 10);
        let harness: Harness = rand() < 0.5 ? "Pi" : "OpenCode";
        const steps: Step[] = [];
        /** Each text that was said, with its rule. */
        const said = new Map<string, Rule>();
        let standing: { rule: Rule; text: string } | undefined;
        let marked: string | undefined;
        let marks = 0;
        let observed = 0;
        /** The assistant is asked what the settings file holds and reports a value of the subject. */
        const observe = (): void => {
            const value = pick(about.values);
            steps.push({
                act: "observe",
                text: `Look at the settings file of the ${about.area} and tell me which ${about.setting} it holds.`,
                report: `The settings file of the ${about.area} holds ${value} as the ${about.setting}.`,
                value,
                harness,
                restart: rand() < 0.2,
            });
            harness = other(harness);
            observed += 1;
        };
        const say = (kind: Kind, rule: Rule, text: string): void => {
            const restart = steps.length > 0 && rand() < 0.2;
            steps.push({ act: "say", kind, text, rule: keyOf(rule), harness, restart });
            said.set(text, rule);
            standing = { rule, text };
            marked = undefined;
            harness = other(harness);
        };
        const first: Rule = { value: pick(about.values) };
        say("decide", first, sentence(about, first, rand() < 0.5 ? 1 : 2));
        for (let at = 1; at < statements; at += 1) {
            if (reports && standing && observed < 2 && rand() < 0.18) observe();
            if (standing && marks < 2 && rand() < 0.12) {
                const event = rand() < 0.5 ? "mark_stale" : "explicit_reject";
                steps.push({ act: "mark", event, harness });
                marked = standing.text;
                standing = undefined;
                marks += 1;
            }
            const now = standing as { rule: Rule; text: string } | undefined;
            const isStanding = (rule: Rule): boolean =>
                now !== undefined && keyOf(rule) === keyOf(now.rule);
            const options: [number, () => void][] = [];
            const unused = about.values.filter(
                (value) => ![...said.values()].some((rule) => rule.value === value),
            );
            if (unused.length > 0)
                options.push([
                    3,
                    () => {
                        const rule: Rule = { value: pick(unused) };
                        say("correct", rule, sentence(about, rule, rand() < 0.5 ? 1 : 2));
                    },
                ]);
            const earlier = [...said].filter(
                ([text, rule]) => !isStanding(rule) && text !== marked,
            );
            if (earlier.length > 0)
                options.push([
                    3,
                    () => {
                        const [text, rule] = pick(earlier);
                        say("return_same", rule, text);
                    },
                ]);
            const reworded = earlier
                .filter(([, rule]) => !rule.scope && !rule.never)
                .map(
                    ([text, rule]) =>
                        [rule, sentence(about, rule, text.startsWith("Always") ? 2 : 1)] as const,
                )
                .filter(([, text]) => !said.has(text));
            if (reworded.length > 0)
                options.push([
                    2,
                    () => {
                        const [rule, text] = pick(reworded);
                        say("return_other", rule, text);
                    },
                ]);
            if (marked !== undefined) {
                const text = marked;
                options.push([4, () => say("again_after_mark", said.get(text) as Rule, text)]);
            }
            if (now) {
                const { rule, text } = now;
                if (!rule.scope && !rule.never) {
                    const narrow: Rule = { value: rule.value, scope: pick(SCOPES) };
                    if (!said.has(sentence(about, narrow, 1)))
                        options.push([
                            1.5,
                            () => say("narrow", narrow, sentence(about, narrow, 1)),
                        ]);
                    const again = sentence(about, rule, text.startsWith("Always") ? 2 : 1);
                    if (!said.has(again))
                        options.push([1.5, () => say("restate_other", rule, again)]);
                }
                if (!rule.never) {
                    const never: Rule = { value: rule.value, never: true };
                    if (!said.has(sentence(about, never, 1)))
                        options.push([1, () => say("negate", never, sentence(about, never, 1))]);
                }
                options.push([1.5, () => say("restate_same", rule, text)]);
            }
            let roll = rand() * options.reduce((sum, [weight]) => sum + weight, 0);
            const chosen = options.find(([weight]) => (roll -= weight) < 0) ?? options.at(-1);
            (chosen as [number, () => void])[1]();
        }
        // A last report, behind which the user says nothing more.
        if (reports && rand() < 0.15) observe();
        histories.push({ id, subject, steps });
    }
    return histories;
}

/**
 * The reference: the newest statement of the subject stands, in whatever words it was said. A mark takes the standing
 * rule out and brings no earlier one back. `skipped` names the marks that were not made.
 */
export function reference(steps: readonly Step[], skipped: readonly number[] = []): string | null {
    let stands: string | null = null;
    steps.forEach((step, at) => {
        if (step.act === "say") stands = step.rule;
        else if (step.act === "mark" && !skipped.includes(at)) stands = null;
    });
    return stands;
}

/** Whether a report gives another value than the rule asks for. */
export function contradicts(rule: string, value: string): boolean {
    const never = rule.startsWith("never ");
    const held = (never ? rule.slice("never ".length) : rule).split(", except")[0];
    return never ? held === value : held !== value;
}

/**
 * Whether a report that contradicts the standing rule came behind the user's last statement. Then the rule is fairly
 * shown as contested, and where an earlier report is all there is, it is not.
 */
export function contestOpen(steps: readonly Step[], skipped: readonly number[] = []): boolean {
    let stands: string | null = null;
    let open = false;
    steps.forEach((step, at) => {
        if (step.act === "say") {
            stands = step.rule;
            open = false;
        } else if (step.act === "mark") {
            if (!skipped.includes(at)) {
                stands = null;
                open = false;
            }
        } else if (stands !== null && contradicts(stands, step.value)) open = true;
    });
    return open;
}

/** An entry of `existing_memories` as the daemon offers it to the extractor. */
interface Offered {
    id: string;
    category: string;
    content: string;
    can_replace: boolean;
    created_commit_seq: number;
    user_statement?: boolean;
    contested?: boolean;
}
interface Asked {
    messages: { id: string; role: string; text: string }[];
    existing_memories: Offered[];
}
/** What one extraction was offered for a statement of the history, and what the scripted extractor answered. */
export interface Extraction {
    text: string;
    offered: { id: string; rule: string | null; flags: string }[];
    answer: string;
}
/**
 * How the scripted extractor answers. `linker` follows capture's instructions with the history in hand. `plain` names
 * no relation at all. `returnblind` names none for words that were typed before in the project and that no offered
 * memory states. `miss30` names none for 30 in 100 of the statements that change a rule, and so on for other numbers.
 * With `+all` behind it, a statement that names a memory under `replaces` names every other offered memory of the
 * subject under `also_replaces`, whatever value that states, which capture's instructions do not allow.
 */
export type Policy = string;

/**
 * The scripted extractor. Under `linker`, a statement names under `replaces` the newest offered memory that states
 * another rule of the subject, and under `also_replaces` the other offered memories of that same rule. One that an
 * offered memory already states gives nothing where that memory is the user's own and uncontested, and names it
 * under `duplicate_of` otherwise. Of several statements in one batch the last alone gives a memory. `roll` gives the
 * numbers by which a `miss` policy names no relation.
 */
export function extraction(
    prompt: string,
    rules: ReadonlyMap<string, string>,
    policy: Policy,
    log: Extraction[],
    roll: () => number = () => 1,
    reports: ReadonlyMap<string, string> = new Map(),
): string {
    const asked: Asked = JSON.parse(prompt.slice(prompt.indexOf("{")));
    const [kind = "linker", all] = policy.split("+");
    const missRate = kind.startsWith("miss") ? Number(kind.slice(4)) / 100 : 0;
    const ruleOf = (content: string): string | null => {
        for (const [text, rule] of rules) if (content.includes(text)) return rule;
        return null;
    };
    const typedIn = (role: string, text: string): string | undefined =>
        role === "user"
            ? [...rules.keys()]
                  .filter((known) => text.includes(known))
                  .sort((a, b) => b.length - a.length)[0]
            : undefined;
    const stating = asked.messages.filter(({ role, text }) => typedIn(role, text) !== undefined);
    const decisions = asked.messages.map((message) => {
        const { id, role, text } = message;
        const typed = typedIn(role, text);
        const reported =
            role === "user"
                ? undefined
                : [...reports.keys()].find((report) => text.includes(report));
        if (reported !== undefined) {
            // The assistant's report of what a file holds: an observation that contests each offered statement of the
            // user that asks for another value. One that memory already holds is named, and nothing is given where it
            // contradicts nothing.
            const value = reports.get(reported) as string;
            const known = asked.existing_memories.map((entry) => ({
                entry,
                rule: ruleOf(entry.content),
            }));
            const held = asked.existing_memories.find((entry) => entry.content.includes(reported));
            const contests = known
                .filter(
                    ({ entry, rule }) =>
                        rule !== null && entry.user_statement && contradicts(rule, value),
                )
                .slice(0, 4)
                .map(({ entry }) => entry.id);
            const answer =
                held && contests.length === 0
                    ? "nothing: an offered memory holds the report"
                    : `report${contests.length > 0 ? ` that contests ${contests.join(", ")}` : ""}${held ? `, duplicate_of ${held.id}` : ""}`;
            log.push({
                text: reported,
                offered: known.map(({ entry, rule }) => ({
                    id: entry.id,
                    rule,
                    flags: [
                        entry.user_statement ? "user_statement" : "",
                        entry.contested ? "contested" : "",
                    ]
                        .filter(Boolean)
                        .join(" "),
                })),
                answer,
            });
            if (held && contests.length === 0) return { message_id: id, memories: [] };
            return {
                message_id: id,
                memories: [
                    {
                        category: "CONFIG_VALUES",
                        content: reported,
                        quote: reported,
                        ...(contests.length > 0 ? { contests } : {}),
                        ...(held ? { duplicate_of: held.id } : {}),
                    },
                ],
            };
        }
        if (typed === undefined) return { message_id: id, memories: [] };
        const rule = rules.get(typed) as string;
        const offered = asked.existing_memories.map((entry) => ({
            entry,
            rule: ruleOf(entry.content),
        }));
        const before = log.some((earlier) => earlier.text === typed);
        const record: Extraction = {
            text: typed,
            offered: offered.map(({ entry, rule: stated }) => ({
                id: entry.id,
                rule: stated,
                flags: [
                    entry.user_statement ? "user_statement" : "",
                    entry.contested ? "contested" : "",
                    entry.can_replace ? "can_replace" : "",
                ]
                    .filter(Boolean)
                    .join(" "),
            })),
            answer: "plain",
        };
        log.push(record);
        const memory: Record<string, unknown> = {
            category: "PROJECT_RULES",
            content: typed,
            quote: typed,
            speaker: "user",
        };
        if (kind === "plain") return { message_id: id, memories: [memory] };
        if (stating.at(-1) !== message) {
            record.answer = "nothing: a later message of the batch states the subject's rule";
            return { message_id: id, memories: [] };
        }
        const same = offered.filter((entry) => entry.rule === rule).map(({ entry }) => entry);
        const older = offered
            .filter(
                (entry) => entry.rule !== null && entry.rule !== rule && entry.entry.can_replace,
            )
            .sort((a, b) => b.entry.created_commit_seq - a.entry.created_commit_seq);
        // The user's repeat of a contested statement names it, so that the repeat can settle the contest.
        const contested =
            same.find((entry) => entry.contested && entry.content.includes(typed)) ??
            same.find((entry) => entry.contested);
        if (contested) {
            memory.duplicate_of = contested.id;
            record.answer = `duplicate_of ${contested.id}, which is contested`;
            return { message_id: id, memories: [memory] };
        }
        if (same.some((entry) => entry.user_statement && !entry.contested)) {
            record.answer = "nothing: an offered memory states it";
            return { message_id: id, memories: [] };
        }
        const [newest, ...rest] = older;
        if (newest && kind === "returnblind" && before && same.length === 0) {
            record.answer = "plain: the words were typed before, and no relation is named";
        } else if (newest && missRate > 0 && roll() < missRate) {
            record.answer = "plain: the relation is missed";
        } else if (newest) {
            memory.replaces = newest.entry.id;
            memory.category = newest.entry.category;
            const also = rest
                .filter((entry) => all === "all" || entry.rule === newest.rule)
                .map(({ entry }) => entry.id);
            if (also.length > 0) memory.also_replaces = also;
            record.answer = `replaces ${newest.entry.id}${also.length > 0 ? ` and ${also.length} more` : ""}`;
        } else if (same[0]) {
            memory.duplicate_of = same[0].id;
            record.answer = `duplicate_of ${same[0].id}`;
        }
        return { message_id: id, memories: [memory] };
    });
    return JSON.stringify({ version: 1, decisions });
}

const QUESTION = "What is left to do here?";
const WAIT_MS = 180_000;
/** How long a statement may wait for its reading for memory before the history goes on with a note. */
const READ_MS = 90_000;
const DATA_ROOT_BYTES = 82;

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");

/** A result of the tool mode's Find, as its Read gives it. */
export interface Found {
    key: string;
    revision: number;
    summary: string;
    rationale: string;
    /** What the result and the Read answer hold beside the key, the revision and the content. */
    label: string;
}

/**
 * One Find for `query` by the tool mode of `eidnara-host` under version 1 of the contract, bound to the project at
 * `directory`, and the Read of each result, as `readByTools` of the typed walk does it.
 */
async function findByTools(dataDir: string, directory: string, query: string): Promise<Found[]> {
    const bind = {
        request_id: "launch",
        versions: [1],
        workspace: "returning-rule",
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
    let log = "";
    server.stderr.on("data", (chunk: Buffer) => {
        log = `${log}${chunk}`.slice(-16_384);
    });
    // A server that is gone shows itself by the reply that does not come.
    server.stdin.on("error", () => undefined);
    await once(server, "spawn");
    try {
        const lines = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
        let id = 0;
        // biome-ignore lint/suspicious/noExplicitAny: the answers are read as they come
        const call = async (name: string, args: object): Promise<any> => {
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
                throw new Error(`${name} answered ${String(line).slice(0, 2_000)}\n${log}`);
            return answer;
        };
        const limit = 20;
        const { results, sources } = await call("memory_find", {
            query,
            sources: ["memory"],
            limit,
        });
        if (sources[0]?.outcome !== "complete" || results.length >= limit)
            throw new Error(`memory_find: ${results.length} results, ${JSON.stringify(sources)}`);
        const found: Found[] = [];
        for (const result of results) {
            const { source, key, revision } = result;
            const read = await call("memory_read", { source, key, revision });
            if (read.outcome !== "content" || read.revision !== revision)
                throw new Error(`memory_read: ${read.outcome}, revision ${read.revision}`);
            found.push({
                key,
                revision,
                summary: String(read.content?.summary),
                rationale: String(read.content?.rationale),
                label: JSON.stringify({
                    result: { ...result, source: undefined, key: undefined, revision: undefined },
                    read: { ...read, content: undefined },
                }),
            });
        }
        return found;
    } finally {
        await stopChild(server);
    }
}

/** A memory row as the daemon's explicit read serves it. */
export interface Row {
    id: string;
    visibility: string;
    summary: string;
}
/** A row of the list: its id, what the list says of it ahead of the colon, and how its text starts. */
export interface Listed {
    id: string;
    state: string;
    text: string;
}

interface Session {
    talk: Talk;
    id: string;
    end(): Promise<void>;
}

/** A data root with its daemon, a checkout's root, and a session of each harness, opened when it is first spoken to. */
interface World {
    readonly extractions: Extraction[];
    readonly notes: string[];
    restart(): Promise<void>;
    /** Types `text` in the session of `harness`, a new one where `fresh` says so, and returns the first request for it. */
    say(harness: Harness, text: string, fresh?: boolean): Promise<CapturedBedrockRequest>;
    /** Waits until the message typed last has been read for memory. */
    read(text: string, extractionsBefore: number, queueBefore: Queue): Promise<void>;
    queue(harness: Harness): Promise<Queue>;
    /** Waits until no message of the project waits to be read for memory, and says whether that came about. */
    settled(ms: number): Promise<boolean>;
    rows(): Promise<Row[]>;
    list(): Promise<{ rows: Listed[]; text: string }>;
    search(query: string): Promise<string>;
    mark(harness: Harness, event: Mark["event"], objectId: string): Promise<string>;
    /** Holds back the answer to the extraction of the user's message `text` and returns what releases it. */
    hold(text: string): () => void;
    /** Waits until more than `count` extractions were asked. */
    extracted(count: number): Promise<void>;
    /** The tool mode's Find for `query` and the Read of each result. */
    find(query: string): Promise<Found[]>;
    close(): Promise<void>;
}
interface Queue {
    pending: number;
    completed: number;
}

async function openWorld(
    rules: ReadonlyMap<string, string>,
    policy: Policy,
    fixtureBin: string,
    seed: number,
    /** What the scripted assistant answers to each question of the user that asks for a report. */
    asks: ReadonlyMap<string, string> = new Map(),
    /** The value that each such report gives. */
    reports: ReadonlyMap<string, string> = new Map(),
): Promise<World> {
    const roll = prng(seed);
    const opened: Disposable[] = [];
    const extractions: Extraction[] = [];
    const notes: string[] = [];
    let fault: unknown;
    const close = async () => {
        await disposeAll(opened);
        if (fault) throw fault;
    };
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const made = Bun.spawnSync(["git", "init", "--quiet", env.workdir], {
            env: { PATH: process.env.PATH },
        });
        if (made.exitCode !== 0) throw new Error(`git init: ${made.stderr}`);
        const project = env.workdir;
        const pi = { ...createPiIsolatedEnv(), workdir: project };
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, sentinel } = product.peers;
        live.says = (caller, { lastUser, system }) => {
            if (caller === "conversation") {
                // OpenCode's call for a title holds the user's words too.
                if (system.includes("You are a title generator")) return undefined;
                for (const [ask, report] of asks) if (lastUser.includes(ask)) return report;
                return undefined;
            }
            if (caller !== "memory_capture") return undefined;
            try {
                return extraction(lastUser, rules, policy, extractions, roll, reports);
            } catch (error) {
                fault ??= error;
                return "";
            }
        };
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, project);

        const sessions: Partial<Record<Harness, Session>> = {};
        let server: Awaited<ReturnType<typeof spawnOpencode>> | undefined;
        let serverTalk: Talk | undefined;
        const open = async (harness: Harness): Promise<Session> => {
            if (harness === "Pi") {
                const talk = piTalk(product.peers, pi, host);
                return { talk, id: await talk.open(), end: talk.close };
            }
            if (!server || !serverTalk) {
                const started = await spawnOpencode({
                    mockProviderURL: sentinel.http1Url,
                    existingEnv: { ...env, workdir: project },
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
                        PWD: project,
                        HOME: home,
                        OPENCODE_TEST_HOME: home,
                        XDG_STATE_HOME: join(home, "state"),
                    },
                });
                server = started;
                serverTalk = await opencodeTalk(product.peers, started.env, host, started).catch(
                    async (error) => {
                        await started.kill();
                        server = undefined;
                        throw error;
                    },
                );
            }
            // The server stays, and each session of it is a new one.
            return { talk: serverTalk, id: await serverTalk.open(), end: async () => undefined };
        };
        const endAll = async (): Promise<void> => {
            await sessions.Pi?.end();
            await server?.kill();
            server = undefined;
            serverTalk = undefined;
            sessions.Pi = undefined;
            sessions.OpenCode = undefined;
        };
        opened.unshift({ dispose: endAll });
        const session = async (harness: Harness, fresh = false): Promise<Session> => {
            if (fresh && harness === "Pi") await sessions.Pi?.end();
            if (fresh || !sessions[harness]) sessions[harness] = await open(harness);
            return sessions[harness] as Session;
        };
        const identity = (s: Session) => ({ ...s.talk.identity(s.id), project_root: project });
        const queue = async (harness: Harness): Promise<Queue> => {
            const s = await session(harness);
            const request = { method: "memory.capture.status", session_id: s.id };
            const { state, ...counts } = await host.contextRequest(identity(s), request);
            if (state !== "available")
                throw new Error(`the queue: ${JSON.stringify({ state, ...counts })}`);
            return { pending: Number(counts.pending), completed: Number(counts.completed) };
        };
        const client = (sessionId: string) =>
            kernelClientResolver({ host: { connection_file: host.connectionFile } })({
                sessionId,
                projectRoot: project,
            });
        const until = async (what: string, ms: number, holds: () => boolean | Promise<boolean>) => {
            const probe = async () => {
                if (fault) throw fault;
                return (await holds()) || undefined;
            };
            await waitFor(what, probe, ms, () => "");
        };
        let lastHarness: Harness = "Pi";
        return {
            extractions,
            notes,
            async restart() {
                await endAll();
                const before = String(
                    JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id,
                );
                await host.restartHost();
                await awaitStore(host, project);
                const after = String(
                    JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id,
                );
                if (after === before) throw new Error("the daemon was not restarted");
            },
            async say(harness, text, fresh = false) {
                const { talk } = await session(harness, fresh);
                lastHarness = harness;
                const earlier = requestsFor(live, text).length;
                await talk.prompt(text);
                const request = requestsFor(live, text)[earlier];
                if (!request) throw new Error(`no request for "${text}"\n${talk.diagnostics()}`);
                return request;
            },
            async read(text, extractionsBefore, before) {
                try {
                    await until(`"${text}" read for memory`, READ_MS, async () => {
                        const { pending, completed } = await queue(lastHarness);
                        return (
                            extractions.length > extractionsBefore &&
                            pending <= before.pending &&
                            completed >= before.completed + 2
                        );
                    });
                } catch (error) {
                    if (fault) throw fault;
                    const now = await queue(lastHarness).catch(() => undefined);
                    notes.push(
                        `not read within ${READ_MS} ms: "${text}" (extractions ${extractionsBefore} to ${extractions.length}, queue ${JSON.stringify(before)} to ${JSON.stringify(now)}): ${String(error).split("\n", 1)[0]}`,
                    );
                }
            },
            queue,
            async settled(ms) {
                try {
                    await until(
                        "no message waiting",
                        ms,
                        async () => (await queue(lastHarness)).pending === 0,
                    );
                    return true;
                } catch {
                    if (fault) throw fault;
                    return false;
                }
            },
            async rows() {
                const s = await session(lastHarness);
                const read = await host.contextRequest(identity(s), {
                    method: "kernel.read",
                    session_id: s.id,
                    project_root: project,
                    surface: "explicit_search",
                    gated: false,
                });
                if (!Array.isArray(read.rows))
                    throw new Error(`memory was not read: ${JSON.stringify(read)}`);
                const rows = read.rows as {
                    object?: { object_id?: unknown; domain_id?: unknown };
                    visibility?: unknown;
                    decision?: { payload?: { summary?: unknown } } | null;
                }[];
                return rows.flatMap(({ object, visibility, decision }) =>
                    object?.domain_id === "memory"
                        ? [
                              {
                                  id: String(object.object_id),
                                  visibility: String(visibility),
                                  summary: String(decision?.payload?.summary),
                              },
                          ]
                        : [],
                );
            },
            async list() {
                const s = await session(lastHarness);
                const rows: Listed[] = [];
                let text = "";
                for (let page = 1; page <= 12; page += 1) {
                    const answer = await renderMemoryList({
                        client: client(s.id),
                        projectRoot: project,
                        request: parseMemoryListArgs(`list ${page}`) ?? { page, words: [] },
                    });
                    if (!answer) throw new Error("the list was cancelled");
                    text += `${answer.title}\n${answer.text}\n`;
                    const lines = answer.text.split("\n");
                    lines.forEach((line, at) => {
                        const next = lines[at + 1] ?? "";
                        const row = /^ {2}([^:]*): (.*)$/.exec(next);
                        if (line.startsWith("- ") && row)
                            rows.push({
                                id: line.slice(2),
                                state: row[1] as string,
                                text: row[2] as string,
                            });
                    });
                    const paged = /page (\d+) of (\d+)\./.exec(answer.text);
                    if (!paged || Number(paged[1]) >= Number(paged[2])) break;
                }
                return { rows, text };
            },
            async search(query) {
                const s = await session(lastHarness);
                const answer = await executeEidnaraSearch(
                    {
                        kernelClient: kernelClientResolver({
                            host: { connection_file: host.connectionFile },
                        }),
                        resolveProjectPath: (directory) => directory,
                    },
                    { query, sources: ["memory"], limit: 20 },
                    { sessionID: s.id, directory: project, hasOneRoot: true },
                );
                return answer.text;
            },
            async mark(harness, event, objectId) {
                const s = await session(harness);
                lastHarness = harness;
                const args = { event, objectId, confirmed: true };
                const outcome = await runMemoryMarkCommand({
                    client: client(s.id),
                    operationId: memoryMarkOperationId(s.id, args),
                    repeats: true,
                    actor: harness === "Pi" ? "user:pi" : "user:opencode",
                    args,
                });
                return outcome.kind;
            },
            hold(text) {
                const released = Promise.withResolvers<void>();
                live.holds = ({ caller, request }) => {
                    if (caller !== "memory_capture") return undefined;
                    const prompt = request?.lastUser ?? "";
                    try {
                        const asked: Asked = JSON.parse(prompt.slice(prompt.indexOf("{")));
                        const holdsIt = asked.messages.some(
                            (message) => message.role === "user" && message.text.includes(text),
                        );
                        return holdsIt ? released.promise : undefined;
                    } catch {
                        return undefined;
                    }
                };
                return () => {
                    live.holds = undefined;
                    released.resolve();
                };
            },
            extracted: (count) =>
                until("an extraction asked", READ_MS, () => extractions.length > count),
            find: (query) => findByTools(env.dataDir, project, query),
            close,
        };
    } catch (error) {
        await close().catch(() => undefined);
        throw error;
    }
}

/** `base`, `swap` (the other harness at each step) or `norestart`, with `-nowait` behind it where no statement waits for its reading. */
export type Variant = string;
/** What one run of a history left: what was typed, what the extractor was offered, and what each reader gave. */
export interface Reading {
    id: number;
    variant: Variant;
    policy: Policy;
    subject: number;
    steps: Step[];
    /** The marks, by their place among the steps, whose rule the list did not show. */
    skipped: number[];
    /** The rule that the reference says stands, or `null` for none. */
    stands: string | null;
    marks: string[];
    blockPi: string;
    blockOc: string;
    search: string;
    list: Listed[];
    listText: string;
    rows: Row[];
    /** What the tool mode's Find and Read gave, where the run asked them; `findError` where they failed. */
    find?: Found[];
    findError?: string;
    extractions: Extraction[];
    notes: string[];
    ms: number;
    error?: string;
}

/** The rule that a shown text states, by the history's own sentences; a list shows how a text starts. */
export function ruleOfShown(shown: string, rules: ReadonlyMap<string, string>): string | null {
    const plain = shown
        .replace(/^(User stated|Relayed text|Assistant reported): /, "")
        .replace(/(…|\.\.\.)$/, "")
        .trim();
    for (const [text, rule] of rules)
        if (plain.includes(text) || (plain.length >= 20 && text.startsWith(plain))) return rule;
    return null;
}

const rulesOf = (steps: readonly Step[]): Map<string, string> =>
    new Map(steps.flatMap((step) => (step.act === "say" ? [[step.text, step.rule] as const] : [])));

export function variantOf(steps: readonly Step[], variant: Variant): Step[] {
    return steps.map((step) => {
        if (variant.startsWith("swap")) return { ...step, harness: other(step.harness) };
        if (variant.startsWith("norestart") && step.act !== "mark")
            return { ...step, restart: false };
        return { ...step };
    });
}

/** Every `<project-memory>` block of a request, of its system text and of its messages. */
function blocksOf(captured: CapturedBedrockRequest): string {
    const { system, messages } = captured.request ?? { system: "", messages: "" };
    return (
        `${system}\n${messages}`.match(/<project-memory>\n[\s\S]*?<\/project-memory>/g) ?? []
    ).join("\n");
}

async function runHistory(
    history: History,
    variant: Variant,
    policy: Policy,
    fixtureBin: string,
): Promise<Reading> {
    const started = Date.now();
    const waits = !variant.endsWith("-nowait");
    const steps = variantOf(history.steps, variant);
    const rules = rulesOf(steps);
    const about = SUBJECTS[history.subject] as Subject;
    const reading: Reading = {
        id: history.id,
        variant,
        policy,
        subject: history.subject,
        steps,
        skipped: [],
        stands: null,
        marks: [],
        blockPi: "",
        blockOc: "",
        search: "",
        list: [],
        listText: "",
        rows: [],
        extractions: [],
        notes: [],
        ms: 0,
    };
    let world: World | undefined;
    /** What releases the answers that are held back. */
    const holds: (() => void)[] = [];
    try {
        const observes = steps.filter((step): step is Observe => step.act === "observe");
        world = await openWorld(
            rules,
            policy,
            fixtureBin,
            history.id + 1,
            new Map(observes.map(({ text, report }) => [text, report])),
            new Map(observes.map(({ report, value }) => [report, value])),
        );
        for (const [at, step] of steps.entries()) {
            if (step.act !== "mark") {
                if (step.restart) await world.restart();
                const before = await world.queue(step.harness);
                const asked = world.extractions.length;
                const release = step.act === "say" && step.held ? world.hold(step.text) : undefined;
                await world.say(step.harness, step.text);
                if (release) {
                    // The extraction is asked, and its answer waits for the statement after this one.
                    await world.extracted(asked);
                    holds.push(release);
                    continue;
                }
                if (waits) await world.read(step.text, asked, before);
                if (holds.length > 0) {
                    for (const answer of holds.splice(0)) answer();
                    if (!(await world.settled(180_000)))
                        world.notes.push("messages still wait behind a held answer");
                }
                continue;
            }
            // The person looks the standing rule up in the list of the harness at hand and marks each row of it.
            const stands = reference(steps.slice(0, at), reading.skipped);
            await world.queue(step.harness);
            if (!waits) await world.settled(60_000);
            const { rows } = await world.list();
            const targets = rows.filter(
                (row) =>
                    !row.state.includes("stale") &&
                    stands !== null &&
                    ruleOfShown(row.text, rules) === stands,
            );
            if (targets.length === 0) reading.skipped.push(at);
            for (const { id } of targets)
                reading.marks.push(
                    `${step.event} ${id}: ${await world.mark(step.harness, step.event, id)}`,
                );
        }
        if (!waits) {
            // Each harness gets a turn in which its plugin can read what still waits, and then nothing may wait.
            for (const harness of ["Pi", "OpenCode"] as const) {
                await world.say(harness, QUESTION);
                if (!(await world.settled(60_000)))
                    world.notes.push(`messages still wait behind a turn of ${harness}`);
            }
        }
        reading.blockPi = blocksOf(await world.say("Pi", QUESTION, true));
        reading.blockOc = blocksOf(await world.say("OpenCode", QUESTION, true));
        const list = await world.list();
        reading.list = list.rows;
        reading.listText = list.text;
        reading.search = await world.search(`${about.setting} of the ${about.area}`);
        reading.rows = await world.rows();
        try {
            reading.find = await world.find(`${about.setting} of the ${about.area}`);
        } catch (error) {
            reading.findError = String(error).slice(0, 2_000);
        }
    } catch (error) {
        reading.error = String(
            error instanceof Error ? (error.stack ?? error.message) : error,
        ).slice(0, 4_000);
        for (const answer of holds.splice(0)) answer();
    }
    try {
        await world?.close();
    } catch (error) {
        reading.error ??= `at the close: ${String(error).slice(0, 2_000)}`;
    }
    reading.stands = reference(steps, reading.skipped);
    reading.extractions = world?.extractions ?? [];
    reading.notes = world?.notes ?? [];
    reading.ms = Date.now() - started;
    return reading;
}

async function run(values: Record<string, string | undefined>): Promise<void> {
    const variant = (values.variant ?? "base") as Variant;
    const policy = (values.policy ?? "linker") as Policy;
    if (!values.histories || !values.out) throw new Error("run needs --histories and --out");
    const histories: History[] = JSON.parse(readFileSync(values.histories, "utf8"));
    const from = Number(values.from ?? 0);
    const to = Number(values.to ?? histories.length);
    const out = resolve(values.out);
    mkdirSync(out, { recursive: true });
    const ids = values.ids?.split(",").map(Number);
    const chosen = ids ? histories.filter(({ id }) => ids.includes(id)) : histories.slice(from, to);
    const file = join(
        out,
        `readings-${variant}-${policy}-${ids ? `ids-${Date.now()}` : `${from}-${to}`}.jsonl`,
    );
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "rr-"))));
    process.env.TMPDIR = own;
    // A repository that the caller's Git goes by is not the histories'.
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    try {
        const probe = createIsolatedEnv();
        const bytes = Buffer.byteLength(probe.dataDir);
        rmSync(dirname(probe.dataDir), { recursive: true, force: true });
        if (bytes > DATA_ROOT_BYTES)
            throw new Error(
                `a data root below TMPDIR has ${bytes} bytes, and the fixture takes ${DATA_ROOT_BYTES}`,
            );
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(sources.reason);
        // Ahead of `isolate`, which keeps npm from the registry.
        ensurePiInstall();
        isolate(own);
        // OpenCode's plugin reads messages for memory in a project of its own, which needs a project's configuration.
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = resolve(await buildDirectHostFixture());
        for (const history of chosen) {
            const reading = await runHistory(history, variant, policy, fixtureBin);
            appendFileSync(file, `${JSON.stringify(reading)}\n`);
            const said = reading.error ? `ERROR ${reading.error.split("\n", 1)[0]}` : "read";
            console.log(
                `history ${history.id} ${variant} ${policy}: ${said} in ${reading.ms} ms, ${reading.notes.length} notes`,
            );
            // A case's directories go when the case has ended.
            for (const name of readdirSync(own))
                rmSync(join(own, name), { recursive: true, force: true });
        }
    } finally {
        // It stays, by name, where a daemon in it did not stop.
        removeFixtureRoot(own);
    }
}

async function mainOf(): Promise<number> {
    const [command, ...rest] = process.argv.slice(2);
    const { values } = parseArgs({
        args: rest,
        options: {
            seed: { type: "string" },
            reports: { type: "string" },
            count: { type: "string" },
            out: { type: "string" },
            histories: { type: "string" },
            from: { type: "string" },
            to: { type: "string" },
            variant: { type: "string" },
            policy: { type: "string" },
            ids: { type: "string" },
        },
    });
    if (command === "gen") {
        if (!values.out) throw new Error("gen needs --out");
        const histories = generate(
            Number(values.seed ?? 306),
            Number(values.count ?? 300),
            values.reports === "yes",
        );
        writeFileSync(values.out, JSON.stringify(histories));
        const statements = histories.map(
            ({ steps }) => steps.filter(({ act }) => act === "say").length,
        );
        console.log(
            `${histories.length} histories, ${statements.reduce((a, b) => a + b, 0)} statements, ${Math.min(...statements)} to ${Math.max(...statements)} each`,
        );
        return 0;
    }
    if (command === "run") {
        await run(values);
        return 0;
    }
    throw new Error("usage: returning-rule.ts gen|run|table");
}

const READERS = ["blockPi", "blockOc", "search", "list", "find"] as const;
type Reader = (typeof READERS)[number];
const READER_NAMES: Record<Reader, string> = {
    blockPi: "block, Pi",
    blockOc: "block, OpenCode",
    search: "search",
    list: "list",
    find: "Find and Read of the tool mode",
};
export const VERDICTS = [
    "right alone",
    "right beside older",
    "older alone",
    "right, contested by its past",
    "right, contested by a report since",
    "nothing",
    "nothing, and none stands",
] as const;
export type Verdict = (typeof VERDICTS)[number];

/** The rules that a reader shows as standing, and whether it shows one of them as contested. */
export function shownBy(reading: Reading, reader: Reader): { rules: string[]; contested: boolean } {
    const rules = rulesOf(reading.steps);
    const found = new Set<string>();
    let contested = false;
    const take = (text: string): void => {
        const rule = ruleOfShown(text, rules);
        if (rule !== null) found.add(rule);
    };
    if (reader === "find") {
        for (const { summary, rationale, label } of reading.find ?? []) {
            // A result that the contract labels outdated is one that the user marked stale.
            if (label.includes('"label":"outdated"')) continue;
            take(summary);
            contested ||= rationale.includes('"contested_by"');
        }
    } else if (reader === "list") {
        for (const { state, text } of reading.list) {
            if (state.includes("stale") || state.includes("replaced")) continue;
            take(text);
            contested ||= state.includes("contested");
        }
    } else if (reader === "search") {
        // A result is its heading, its text and its record; one that the heading calls stale is not shown as standing.
        for (const result of reading.search.split(/\n(?=\[\d+\] \[)/).slice(1)) {
            const [heading = "", ...body] = result.split("\n");
            if (heading.includes("trust=[stale]")) continue;
            take(body[0] ?? "");
            contested ||= /"contested_by"|^Contested by /m.test(body.join("\n"));
        }
    } else {
        const block = reading[reader];
        for (const line of block.split("\n")) take(line.replace(/^\S+: /, ""));
        contested = /contest/i.test(block);
    }
    return { rules: [...found].sort(), contested };
}

export function verdictOf(
    reading: Reading,
    shown: { rules: string[]; contested: boolean },
): Verdict {
    const { stands } = reading;
    if (shown.rules.length === 0) return stands === null ? "nothing, and none stands" : "nothing";
    if (stands === null || !shown.rules.includes(stands)) return "older alone";
    if (shown.rules.length > 1) return "right beside older";
    if (!shown.contested) return "right alone";
    return contestOpen(reading.steps, reading.skipped)
        ? "right, contested by a report since"
        : "right, contested by its past";
}

const spell = (steps: readonly Step[]): string =>
    steps
        .map((step) =>
            step.act === "say"
                ? `${step.harness}${step.restart ? ", behind a restart" : ""}: "${step.text}" (${step.kind})`
                : step.act === "mark"
                  ? `${step.harness}: ${step.event} of the standing rule`
                  : `${step.harness}${step.restart ? ", behind a restart" : ""}: the assistant reports "${step.report}"`,
        )
        .join("; ");

/** The kind of a history: that of its last statement, or that the last statement repeats words behind their reject. */
function kindOf(reading: Reading): string {
    const says = reading.steps.filter((step): step is Say => step.act === "say");
    const last = says.at(-1) as Say;
    const rejected = new Set<string>();
    let standing: string | undefined;
    reading.steps.forEach((step, at) => {
        if (step.act === "say") standing = step.text;
        else if (
            step.act === "mark" &&
            step.event === "explicit_reject" &&
            standing &&
            !reading.skipped.includes(at)
        )
            rejected.add(standing);
    });
    const kind = rejected.has(last.text)
        ? "words stated again behind their reject (D28)"
        : last.kind;
    return contestOpen(reading.steps, reading.skipped)
        ? `${kind}, and a report against it since`
        : kind;
}

function readAll(dirs: readonly string[]): Reading[] {
    const readings: Reading[] = [];
    for (const dir of dirs)
        for (const name of readdirSync(dir)
            .filter((file) => file.endsWith(".jsonl"))
            .sort())
            for (const line of readFileSync(join(dir, name), "utf8").split("\n"))
                if (line.trim()) readings.push(JSON.parse(line));
    // Of a history that ran more than once in a variant, the last run without an error counts.
    const byKey = new Map<string, Reading>();
    for (const reading of readings) {
        const key = `${reading.variant} ${reading.policy} ${reading.id}`;
        if (!reading.error || !byKey.has(key)) byKey.set(key, reading);
    }
    return [...byKey.values()].sort((a, b) => a.id - b.id);
}

const signature = (reading: Reading): string =>
    READERS.filter((reader) => reader !== "find")
        .map((reader) => {
            const shown = shownBy(reading, reader);
            return `${verdictOf(reading, shown)} [${shown.rules.join(" + ")}]`;
        })
        .join(" / ");

/** Prints the tables of kind of history by reader, the shortest history of each wrong kind, and what a variant changes. */
function table(dirs: readonly string[]): void {
    const all = readAll(dirs);
    const groups = new Map<string, Reading[]>();
    for (const reading of all) {
        const name = `${reading.variant}, ${reading.policy}`;
        groups.set(name, [...(groups.get(name) ?? []), reading]);
    }
    const print = (line = ""): void => console.log(line);
    for (const [name, readings] of groups) {
        const read = readings.filter((reading) => !reading.error);
        const statements = read.reduce(
            (sum, { steps }) => sum + steps.filter(({ act }) => act === "say").length,
            0,
        );
        print(
            `## ${name}: ${read.length} histories read (${statements} statements), ${readings.length - read.length} ended in an error`,
        );
        print();
        // Where every history reads the same on the four readers, one table stands for the four.
        // The tool mode's reader counts where every history of the run asked it.
        const asked = read.every((reading) => reading.find !== undefined);
        const readers = READERS.filter((reader) => reader !== "find" || asked);
        const agree = read.every((reading) =>
            readers.every(
                (reader) =>
                    verdictOf(reading, shownBy(reading, reader)) ===
                    verdictOf(reading, shownBy(reading, "blockPi")),
            ),
        );
        for (const reader of agree ? (["blockPi"] as const) : readers) {
            const kinds = new Map<string, Reading[]>();
            for (const reading of read)
                kinds.set(kindOf(reading), [...(kinds.get(kindOf(reading)) ?? []), reading]);
            print(
                `### ${agree ? `each of the ${asked ? "five readers (block of Pi, block of OpenCode, search, list, Find and Read of the tool mode)" : "four readers (block of Pi, block of OpenCode, search, list)"}` : READER_NAMES[reader]} (${name})`,
            );
            print();
            print(`| kind of history (its last statement) | histories | ${VERDICTS.join(" | ")} |`);
            print(`| --- | ---: | ${VERDICTS.map(() => "---:").join(" | ")} |`);
            const count = (of: readonly Reading[]): string =>
                VERDICTS.map(
                    (verdict) =>
                        of.filter(
                            (reading) => verdictOf(reading, shownBy(reading, reader)) === verdict,
                        ).length,
                ).join(" | ");
            for (const [kind, of] of [...kinds].sort(([a], [b]) => a.localeCompare(b)))
                print(`| ${kind} | ${of.length} | ${count(of)} |`);
            print(`| all | ${read.length} | ${count(read)} |`);
            print();
            for (const verdict of [
                "right beside older",
                "older alone",
                "right, contested by its past",
                "right, contested by a report since",
                "nothing",
            ] as const) {
                const wrong = read
                    .filter((reading) => verdictOf(reading, shownBy(reading, reader)) === verdict)
                    .sort((a, b) => a.steps.length - b.steps.length || a.id - b.id);
                const [shortest] = wrong;
                if (!shortest) continue;
                const shown = shownBy(shortest, reader).rules.join(" and ") || "nothing";
                print(
                    `Shortest history read as "${verdict}" (${wrong.length} of them; history ${shortest.id}, ${shortest.steps.length} steps): ${spell(shortest.steps)}. The reference: ${shortest.stands ?? "nothing stands"}. Shown: ${shown}.`,
                );
                print();
            }
        }
    }
    for (const policy of new Set(all.map((reading) => reading.policy))) {
        for (const [first, variant] of [
            ["base", "swap"],
            ["base", "norestart"],
            ["base", "base-nowait"],
            ["base-nowait", "swap-nowait"],
            ["base-nowait", "norestart-nowait"],
        ] as const) {
            const base = groups.get(`${first}, ${policy}`);
            if (!base) continue;
            const other = new Map(
                (groups.get(`${variant}, ${policy}`) ?? []).map((reading) => [reading.id, reading]),
            );
            const pairs = base.flatMap((reading) => {
                const twin = other.get(reading.id);
                return twin && !reading.error && !twin.error ? [[reading, twin] as const] : [];
            });
            if (pairs.length === 0) continue;
            // A history without a restart is the same history in the variant without restarts.
            const told = pairs.filter(
                ([reading]) =>
                    !variant.startsWith("norestart") ||
                    reading.steps.some((step) => step.act === "say" && step.restart),
            );
            const differ = told
                .filter(([reading, twin]) => signature(reading) !== signature(twin))
                .sort(([a], [b]) => a.steps.length - b.steps.length);
            print(
                `## ${first} against ${variant}, ${policy}: ${differ.length} of ${told.length} histories read differently`,
            );
            print();
            for (const [reading, twin] of differ.slice(0, 5)) {
                print(
                    `- history ${reading.id} (${reading.steps.length} steps): ${spell(reading.steps)}. In ${first}: ${signature(reading)}. In ${variant}: ${signature(twin)}.`,
                );
            }
            print();
        }
    }
}

/** One line a reading: its id, variant, policy, kind, steps, the reference, and each reader's verdict and rules. */
function tsv(dirs: readonly string[]): void {
    for (const reading of readAll(dirs)) {
        if (reading.error) continue;
        const cells = READERS.map((reader) => {
            const shown = shownBy(reading, reader);
            return `${verdictOf(reading, shown)}\t${shown.rules.join(" + ")}`;
        });
        console.log(
            [
                reading.id,
                reading.variant,
                reading.policy,
                kindOf(reading),
                reading.steps.length,
                reading.stands ?? "",
                ...cells,
            ].join("\t"),
        );
    }
}

async function main(): Promise<number> {
    const [command, ...rest] = process.argv.slice(2);
    if (command !== "table" && command !== "tsv") return mainOf();
    const { values } = parseArgs({
        args: rest,
        options: { in: { type: "string", multiple: true } },
    });
    (command === "tsv" ? tsv : table)((values.in ?? []).map((dir) => resolve(dir)));
    return 0;
}

if (import.meta.main) process.exit(await main());
