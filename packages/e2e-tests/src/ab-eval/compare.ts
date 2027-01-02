/**
 * The driver of a comparison of memory means: it lives one workflow on its fresh and its aged project through each
 * harness that it is given, once with each means, and leaves the records that `eval_runner compare-score` reads. The
 * form of a record is that of `crates/eval-core/src/compare.rs`. The driver reads no label and knows no right answer.
 */
import { createHash } from "node:crypto";
import { linkSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ConverseStreamCommand } from "@aws-sdk/client-bedrock-runtime";
import { MAX_RENDER_FIELD_BYTES } from "@eidnara/opencode/tools/eidnara-search/bounds";
import { publishJsonAtomically, realDirectory } from "../atomic-publish";
import { canonicalJson } from "../canonical-json";
import { waitFor } from "../harness-primitives";
import { ROOT_LIMIT } from "../rust-runner/data-root";
import { isSearchCaughtUp } from "../rust-runner/payload-host";
import { type AskedMemory, memoryBlock, storedAndLeftOut, storedRows } from "../standing-rules";
import { type Arm, type ArmContext, type ArmSpec, armRoot, hasAnswer, makeArm } from "./arms";
import { TaskBudget } from "./budget";
import { CommandArm, toolDirs } from "./command-arm";
import { within } from "./deadline";
import {
    type ArmTurn,
    type CallRecord,
    type ConverseBody,
    converseRequest,
    estimateTokens,
    isBeside,
    ownerOf,
    promptAt,
    type ReportedUsage,
    requestText,
    resultText,
    type ToolExchange,
    turnExchanges,
    type Upstream,
    unwrapped,
} from "./gateway";
import { type HarnessFile, MEANS, parseHarness, parseInputs } from "./harness-file";
import { type KeyedRow, rowText } from "./keyed-log";
import { procStats } from "./procs";
import { claimRunDir } from "./run-dir";
import {
    checkRunRoot,
    hasPlugin,
    isByTools,
    keepsMemory,
    runsEidnara,
    sharedKeep,
} from "./sandbox";
import type { RunStart } from "./starts";
import { digestsOf, readWorkflow, sha256, type Workflow, type WorkflowTurn } from "./workflow";
import { initRepo, type Turn, writeRepo } from "./world";

export type Means = ArmSpec["memory"];
export type Age = keyof Workflow["projects"];
export const AGES: readonly Age[] = ["fresh", "aged"];

/** What a run holds equal across the records of a cell, beside what the workflow states. */
export interface GivenInputs {
    time: {
        pace_ms: number;
        session_gap_ms: number;
        history_deadline_ms: number;
        /** A task's turn is stopped at this time. The records state it as the budget's hard deadline too. */
        task_deadline_ms: number;
    };
    permissions: {
        /**
         * Every tool that a means offers the model in each harness, by the harness's name and its own tools among them.
         * An arm that offers others ends the run.
         */
        tools: Record<string, Partial<Record<Means, string[]>>>;
    };
    /** The model of the harness's calls and of the product's own, whose output limits the daemon sets itself. */
    model: { identifier: string; output_tokens: number };
    /** The gateways refuse a request past the window. By the others a task's row ends: see `TaskBudget`. */
    budget: {
        max_model_calls: number;
        max_tool_calls: number;
        max_tokens_in: number;
        max_tokens_out: number;
        max_no_progress_iterations: number;
        context_window_tokens: number;
    };
}

export const ORDERS = ["as_written", "turned"] as const;
export type Order = (typeof ORDERS)[number];

export interface Comparison {
    workflow: Workflow;
    harnesses: readonly HarnessFile[];
    /** Each harness lives those of them that its file holds. */
    means: readonly Means[];
    /**
     * `turned` lives the means of a cell from the last to the first, and so the tasks that stand side by side in a session.
     * Of two runs of a cell one is turned, so that a figure which goes with a place shows as a difference.
     */
    order?: Order;
    inputs: GivenInputs;
    /** Answers every call that an arm's gateways forward. */
    upstream: Upstream;
    /**
     * The daemon's test fixture, which each arm with Eidnara starts and whose digest every manifest states as the build.
     * The driver asks its control channel whether a run of the daemon is under way.
     */
    fixtureBin: string;
    /** The `eidnara-host` whose tool mode a harness with Eidnara's tools alone is given. */
    gatewayBin?: string;
    /** Missing or empty. `records/` in it holds the manifest and the records alone. */
    dir: string;
    /** Launches each arm in the sandbox, which hides `dir` but for the arm's own root. The caller knows that it can be made. */
    sandbox?: boolean;
    /** A built payload's `payload-manifest.json`: each daemon then answers a search by the production route. */
    productionSearchManifest?: string;
    /** What the manifest says of the run beside what it was asked to hold. */
    stated?: RunStated;
    /** Called once behind the manifest and ahead of the first arm. What it throws ends the comparison there. */
    onManifest?: () => void;
}

export const KINDS = ["development", "held_out"] as const;

export interface RunStated {
    /** A run with a kind is a run of record. */
    kind?: (typeof KINDS)[number];
    started_at: string;
    /** Each start of this workflow, this run's the last. */
    starts?: RunStart[];
    binaries: { name: string; digest: BinaryDigest }[];
    host_revision?: string;
    contract_version?: number;
    checkout: { commit: string; clean: boolean };
}

type BinaryDigest = { kind: "present"; sha256: string };

export interface FixedInput {
    digest: string;
    value?: unknown;
}

export interface FixedInputs {
    time: FixedInput;
    permissions: FixedInput;
    evidence: FixedInput;
    model: FixedInput;
    budget: { task_budgets: Record<string, number>; context_window_tokens: number };
}

/** What the arm of a record lived. */
export interface LivedRun {
    sandbox: "on" | "off";
    search_route?: "production" | "fixture_scan" | "tool_mode";
    search_admission?: unknown;
    fused_searches?: boolean[];
    /** The arm's sessions: how long they stood open together, and how much of that the driver's own pauses took. */
    sessions: { count: number; open_ms: number; paused_ms: number };
    /**
     * How long the driver waited behind the arm's turns for the work that each left, and how many of them had not ended
     * within a turn's period (`pace_ms`). Such a turn is lived to its end, and the next one starts at once behind it.
     */
    waits: { turns: number; total_ms: number; longest_ms: number; late: number };
    /** The distinct texts among the statements that memory serves to a search behind the last task. */
    stored_memories?: { count: number };
    work_turns: {
        basis: "estimated";
        turns: { turn: number; requests: number; request_bytes: number; input_tokens: number }[];
    };
    /**
     * The model calls that Eidnara took for the turns of history: the product's own and, in a harness with its tools
     * alone, the harness's that wrote a message down, whose tokens are estimates.
     */
    history_calls?: ModelCall[];
    /** The harness's own model calls for the turns of history: its compactions, its titles and the like. The script answers the agent's. */
    harness_history_calls: ModelCall[];
    /** Each search index that stood behind some turn, with the largest size that it was seen at. */
    indexes: { name: string; bytes: number; stood_ms: number }[];
}

export interface RecordHead {
    schema: "eval-compare-record/v1";
    harness: string;
    means: Means;
    workflow: string;
    age: Age;
    fixed: FixedInputs;
    run?: LivedRun;
    tasks: number;
}

export interface ModelCall {
    owner: "harness" | "product";
    /** A token figure is null where it never arrived. */
    tokens_in: number | null;
    cache_read: number | null;
    cache_write: number | null;
    tokens_out: number | null;
    elapsed_ms: number;
}

export type StageText = { text: string } | { unseen: string };

export interface RecordRow {
    task: string;
    prompt_digest: string;
    answer: string | null;
    censored: "hard_deadline_ms" | NonNullable<TaskBudget["spent"]>["limit"] | null;
    /** Whose call passed the budget that ended the row, or would have. */
    ended_by?: ModelCall["owner"];
    elapsed_ms: number;
    model_calls: ModelCall[];
    tool_calls: { name: string; key: string }[];
    stages: Record<
        "capture" | "retrieval" | "selection" | "model_input" | "own_input" | "final_action",
        StageText
    >;
    upkeep:
        | "none"
        | { log: { bytes: number } }
        | {
              index: {
                  store: { file: number; wal: number; shm: number };
                  size: number;
                  processor_ms: number;
                  product_calls: number;
              };
          };
}

/** The members of a record in the order of the form. `elapsed_ms` stands behind the tokens of a call and ahead of a row's calls. */
const ORDER = `
    schema harness means workflow age
    fixed time permissions evidence model budget digest value
    task_budgets max_model_calls max_tool_calls max_tokens_in max_tokens_out hard_deadline_ms
    max_no_progress_iterations context_window_tokens
    run sandbox search_route search_admission fused_searches sessions waits stored_memories count
    open_ms paused_ms
    work_turns basis turns total_ms longest_ms late turn requests request_bytes input_tokens history_calls harness_history_calls indexes tasks
    task prompt_digest answer censored ended_by
    owner tokens_in cache_read cache_write tokens_out elapsed_ms model_calls tool_calls name key
    stages upkeep capture retrieval selection model_input own_input final_action text unseen
    log bytes stood_ms index store size file wal shm processor_ms product_calls`.split(/\s+/);

/** The members that hold any JSON, whose own members stand by their names. */
const OPEN = ["value", "search_admission"];

/** `value` with its members in the order of the form. */
function inOrder(value: unknown): unknown {
    // The reader takes no half of a surrogate pair, which leaves as U+FFFD.
    if (typeof value === "string") return Buffer.from(value).toString();
    if (value === null || typeof value !== "object") return value;
    if (Array.isArray(value)) return value.map(inOrder);
    const members = Object.entries(value).sort(([a], [b]) => ORDER.indexOf(a) - ORDER.indexOf(b));
    const unknown = members.find(([name]) => !ORDER.includes(name));
    if (unknown) throw new Error(`the form of a record holds no member ${unknown[0]}`);
    return Object.fromEntries(
        members.map(([name, member]) => [
            name,
            OPEN.includes(name) ? JSON.parse(canonicalJson(member)) : inOrder(member),
        ]),
    );
}

/** `MAX_COMPARISON_LINE_BYTES` of the reader. */
const MAX_LINE_BYTES = 4 * 1024 * 1024;

function recordLine(line: RecordHead | RecordRow): string {
    const text = JSON.stringify(inOrder(line));
    if (Buffer.byteLength(text) > MAX_LINE_BYTES) {
        const of = "task" in line ? line.task : "the head";
        throw new Error(`the record's line of ${of} is longer than its reader takes`);
    }
    return `${text}\n`;
}

/** The text of a record file: its head and then a line a task, in the order in which they were lived. */
export function recordText(head: RecordHead, rows: readonly RecordRow[]): string {
    return [head, ...rows].map(recordLine).join("");
}

const digest = (value: unknown): FixedInput => ({ digest: sha256(canonicalJson(value)), value });

/** One harness on the project of one age. */
interface Cell {
    harness: HarnessFile;
    age: Age;
}

/** The five fixed inputs, of one cell for a record's head and of them all for the manifest. */
function fixedInputs(comparison: Comparison, cell?: Cell): FixedInputs {
    const { workflow, inputs, sandbox } = comparison;
    const { harness, age } = cell ?? {};
    const { tools } = inputs.permissions;
    const { context_window_tokens, ...budgets } = inputs.budget;
    const { fresh, aged } = workflow.projects;
    const dates = { fresh: fresh.commit_date, aged: aged.commit_date };
    const { projects } = digestsOf(workflow);
    const { identifier } = inputs.model;
    return {
        time: digest({
            commit_date: age ? dates[age] : dates,
            ...inputs.time,
            // In a run of before this member the pace was a pause behind each turn and what it left.
            pace_from: "the start of a turn",
            index_pause_ms: indexPauseMs(comparison),
        }),
        permissions: digest({
            workspace: "a directory of the arm's own, which holds the project's files",
            principal: "the user that runs the driver",
            sandbox: sandbox ? "on" : "off",
            tools: harness ? tools[harness.name] : tools,
        }),
        evidence: digest({
            workflow: sha256(JSON.stringify(workflow)),
            project: age ? projects[age] : projects,
        }),
        model: digest({ harness: inputs.model, product: { identifier } }),
        budget: {
            task_budgets: { ...budgets, hard_deadline_ms: inputs.time.task_deadline_ms },
            context_window_tokens,
        },
    };
}

/** How long the product may take over the work that a turn left it: a working value above an ordinary judging run. */
const SETTLE_MS = 480_000;

/** A call as its gateway recorded it, with the usage that arrived for it. */
export type Heard = CallRecord & { reported?: ReportedUsage };

/** An arm with what its gateways have recorded since the turn began. */
interface LivingArm {
    arm: Arm;
    calls: Heard[];
    /** How long the driver waited in the open turn for the product's work. */
    waited: number;
    /** The calls of the harness's in turns of history that wrote a message down. */
    written: ModelCall[];
    /** Each index that stood at some look, by its name and when it was made: a rebuild takes the same place again. */
    indexes: Map<string, LivedRun["indexes"][number]>;
}

/** The daemon of an Eidnara arm, and the arm's open session as a caller of its routes. */
export function daemonOf(arm: Arm) {
    if (!arm.host) throw new Error(`the arm ${arm.spec.name} has no daemon`);
    // A harness with the tools alone has no session in the daemon, and its project is read as the tool mode reads it.
    const own = { harness: arm.spec.harness, session: arm.sessionId() ?? "" };
    const reader = isByTools(arm.spec) ? { harness: "cli", session: "comparison" } : own;
    const identity = { project_root: arm.ctx.workdir, ...reader };
    return { host: arm.host, identity };
}

function ask(arm: Arm, method: string): Promise<Record<string, unknown>> {
    const { host, identity } = daemonOf(arm);
    return host.contextRequest(identity, { method, session_id: identity.session });
}

/** How many messages the product's capture has done with, and how many wait. */
async function captured(arm: Arm): Promise<{ done: number; pending: number }> {
    const status = await ask(arm, "memory.capture.status");
    const counts = [status.completed, status.failed, status.pending];
    if (status.state !== "available" || !counts.every(Number.isSafeInteger)) {
        throw new Error(`the capture queue was not read: ${JSON.stringify(status)}`);
    }
    const [completed, failed, pending] = counts as [number, number, number];
    return { done: completed + failed, pending };
}

/** Whether nothing of the daemon's work is under way and its capture has done with `awaited` messages. */
async function isIdle(arm: Arm, awaited: number): Promise<boolean> {
    const { host } = daemonOf(arm);
    const { done, pending } = await captured(arm);
    if (pending !== 0 || done < awaited) return false;
    return !(await host.historySummarizerLive()) && !(await host.blockOrderJudgingLive());
}

/**
 * Waits until the work that a turn caused has ended: the calls at both gateways and what the daemon does behind them.
 * A run of the daemon can start just behind the capture queue's end, so two looks in a row have to find nothing, with
 * no call recorded between them. Work that starts later still is not waited for, since the daemon tells of no end.
 */
async function settled(
    { arm, calls }: Pick<LivingArm, "arm" | "calls">,
    awaited: number,
): Promise<void> {
    let quiet = 0;
    let heard = calls.length;
    const isOpen = () => arm.main.inFlight + arm.closure.inFlight > 0;
    await waitFor(
        "the end of the work that a turn left",
        async () => {
            if (!runsEidnara(arm.spec)) return isOpen() ? undefined : true;
            const isQuiet = (await isIdle(arm, awaited)) && !isOpen() && calls.length === heard;
            quiet = isQuiet ? quiet + 1 : 0;
            heard = calls.length;
            return quiet >= 2 ? true : undefined;
        },
        SETTLE_MS,
        () => arm.host?.hostLog().slice(-6_000) ?? "",
    );
}

/**
 * The pause ahead of each task, the same in every arm: an allowance for the embedding of a memory, of whose end the daemon
 * tells nothing. A script answers a turn of history, whatever its request shows, so the index is needed nowhere else.
 */
const indexPauseMs = (of: Pick<Comparison, "productionSearchManifest">) =>
    of.productionSearchManifest ? 10_000 : 0;

/**
 * Waits, with the arm's session open, for what a search on the production route reads: an index that trails the store by
 * its texts and then by their vectors. The first is seen. The second is given the pause, which is no proof, and the look
 * behind it sees a text that was published during the pause. A look that finds nothing in its time ends the run.
 */
async function indexed(arm: Arm): Promise<void> {
    const { host, identity } = daemonOf(arm);
    const { session: session_id, project_root } = identity;
    const look = async () => {
        const body = { method: "search.lifecycle.status", session_id, project_root };
        return isSearchCaughtUp(await host.contextRequest(identity, body)) || undefined;
    };
    await waitFor("the search index's end", look, SETTLE_MS, () => host.hostLog());
}

async function waiting(living: LivingArm, work: () => Promise<void>): Promise<void> {
    const from = performance.now();
    await work();
    living.waited += performance.now() - from;
}

/** Lives one turn, with the wait for what it caused behind it and outside its time. A turn of history has no `budget`. */
async function live(
    living: LivingArm,
    key: string,
    turn: ArmTurn,
    deadlineMs: number,
    budget?: TaskBudget,
) {
    const { arm, calls, indexes } = living;
    const isCaptured = hasPlugin(arm.spec) && keepsMemory(arm.spec);
    const done = isCaptured ? (await captured(arm)).done : 0;
    calls.length = 0;
    arm.setTurn({ key, turn, probe: null, deadlineAt: Date.now() + deadlineMs, budget });
    // An arm reads its time from here on, and can return long behind the end of it: Pi does once it has settled.
    const began = performance.now();
    const result = await arm.prompt(turn.user, deadlineMs);
    // The driver `command` has ended the process, so nothing reads the answer to a call that is still open.
    if (result.timedOut || arm.spec.harness === "command") arm.main.abandonCalls();
    arm.assertAlive(key, result.error);
    // While memory is on, the capture queue takes the user's message of every turn that reached the model.
    const isQueued = isCaptured && arm.main.mainTurn(key) !== undefined;
    await waiting(living, () => settled({ arm, calls }, isQueued ? done + 1 : 0));
    for (const { name, bytes, made } of arm.indexes()) {
        const index = `${name} ${made}`;
        const largest = Math.max(bytes, indexes.get(index)?.bytes ?? 0);
        const stood_ms = Math.round(Date.now() - made);
        indexes.set(index, { name, bytes: largest, stood_ms });
    }
    return { ...result, began };
}

const linesOf = (log: Buffer) => log.toString("utf8").split("\n").filter(Boolean);

const NO_REQUEST = { unseen: "the agent's last request was not seen with the prompt in it" };

/**
 * What an Eidnara arm could give a task: the block that the task's request holds, each stored text that the daemon named
 * as without room in a new session's block, and what the task's reads of memory `found`. The daemon fits that block
 * behind the task, so it is no record of the task's own pass; no line of the text says so, since a score looks for a
 * label's value in all of it. It is `unseen` where the request was not seen, which is a `block` of `undefined`, and
 * where no answer named what has no room; an empty list is an answer. It throws for an id that `texts` lacks.
 */
export function retrievalStage(
    { texts, leftOut, asks }: AskedMemory,
    block: string | undefined,
    found: readonly string[],
): StageText {
    const unknown = leftOut?.find((id) => !texts.has(id));
    if (unknown !== undefined) throw new Error(`the daemon's read holds no row ${unknown}`);
    if (block === undefined) return NO_REQUEST;
    if (!leftOut) {
        const reason = "the daemon gave no answer on the room of a new session's block";
        return { unseen: `${reason} in ${asks} asks` };
    }
    return { text: [block, ...leftOut.map((id) => texts.get(id)), ...found].join("\n") };
}

/** The block that a search hint puts behind what the user typed. A line of it that begins with a dash is a stored text. */
const HINT = /<eidnara-search-hint>\n[\s\S]*?\n<\/eidnara-search-hint>/g;

/**
 * What stands in a search's answer around a text of a memory or a summary, by the forms in which the product writes it: the
 * head of a result or of the summaries, what a record says of a memory, what is left out, and that the summaries failed.
 */
const FRAME = new RegExp(
    [
        /^\[\d+\] \[(?:memory|anti-memory warning)\] score=.*$/,
        /^\(\d+ results? omitted to fit the output budget .*\)$/,
        /^(?:Ended|Changed \((?:replaced|moot)\)) by mem[\w-]+$|^Changed \((?:replaced|moot)\)$/,
        /^Contested by mem[\w-]+(?::|$)|^(?:Evidence|Rationale): |^\[messages [\d-]+\] /,
        /^A model wrote these summaries\. .*$|^\(\d+ summar(?:y|ies) of this session .*\)$/,
        /^The summaries of this session could not be searched\.$/,
    ]
        .map(({ source }) => source)
        .join("|"),
    "m",
);

/** The texts of the memories in the answer to a read by id, or none where it is no whole answer. */
function textsOf(answer: string): string[] {
    try {
        return JSON.parse(answer).memories.map(({ content }: { content: string }) => content);
    } catch {
        return [];
    }
}

/** The value of a text of JSON, or `undefined` where it is none. */
function parsed(json: string): unknown {
    try {
        return JSON.parse(json);
    } catch {
        return undefined;
    }
}

/** The search's own words at the end of a stored text that it cut (`boundStoredText` of the plugins). A copy, which changes with them. */
const CUT_END = /… \[truncated\](?: \(eidnara_memory get .+ reads more of it\))?(?=\n*$)/;

/**
 * How a record of capture opens: with the member that stands first where the daemon writes a record's members in their
 * order, which is `anchor` for a memory that capture wrote and one of the others for a sentence that a session review
 * recorded. The list is a copy, and changes with the daemon's `memory_capture.rs`.
 */
const RECORD_OPENS = /^\{"(?:anchor|changed_by|contested_by|ended_by|lifetime)":/;

/**
 * A text of a search's answer as the memory or the summary has it. The product stands each of its lines two spaces in,
 * under its head or its first line, and writes capture's own record as JSON behind a captured memory's text: from the
 * last line that begins as an object to the text's end, which is one line unless the record holds a line end that JSON
 * leaves as it is. Of the record this keeps the words that a person wrote, its `lead` and its `quote`, and none of its
 * names or fixed values. The product cuts a text at its bound, and a record that it cut is no whole JSON: of one line
 * that opens as a record does and does not parse, in a text of the bound's length, the `lead` and the `quote` are kept
 * where they are whole, and nothing else. That length is counted with three bytes for each line end, and behind the
 * search's own words at the end of a stored text that it cut, which go first. So such a text is as a rule shorter than
 * the bound here, and a memory's own last line of that kind stays in it; it is dropped where the line ends make up for
 * the words, and in a whole text that counts so many bytes. Every other text stands as the answer shows it, a memory's
 * own JSON with it, whole or cut.
 */
function ownWords(answered: string): string {
    const shown = answered.replace(CUT_END, "");
    const text = shown.replace(/^ {2}/gm, "");
    const lines = text.trimEnd().split("\n");
    const at = lines.map((line) => line.startsWith('{"')).lastIndexOf(true);
    const last = lines.slice(at);
    const record = parsed(last.join(" ")) as Record<string, unknown> | undefined;
    // The answer shows each line end of a text as a line break and two spaces: three bytes, the most that a line end
    // has. So this length is no less than that of the text as the product cut it, and a cut can leave three bytes
    // fewer than the bound, ahead of a character that it would have split.
    const stored = shown.replace(/^\n {2}|\n+$/g, "");
    const isLong = Buffer.byteLength(stored) >= MAX_RENDER_FIELD_BYTES - 3;
    const isCut = last.length === 1 && isLong && RECORD_OPENS.test(last[0] ?? "");
    if (at < 0 || (record ? record.source !== "memory_capture" : !isCut)) return text;
    const whole = (last[0] ?? "").matchAll(/"(?:lead|quote)":("(?:[^"\\]|\\.)*")/g);
    const said = record ? [record.lead, record.quote] : [...whole].map(([, json]) => parsed(json));
    return [...lines.slice(0, at), ...said].filter((line) => typeof line === "string").join("\n");
}

/**
 * What the product's reads of memory gave the model behind `prompt`, or in all of `messages` where none is given: the
 * texts that its search and its read by id answered, and then those of the search hints. What an answer says beside
 * them, as the query that it repeats, is no memory's. The prompt of a turn that was stopped can stand ahead of `prompt`
 * in one message with it.
 */
function memoryReads(messages: NonNullable<ConverseBody["messages"]>, prompt = ""): string[] {
    const calls = turnExchanges(messages, promptAt(messages, prompt));
    const read = calls.flatMap(({ name, input, output }) => {
        const answer = unwrapped(output);
        if (name === "eidnara_search") return answer.split(FRAME).slice(1).map(ownWords);
        const isGet = (input as { action?: unknown } | null)?.action === "get";
        return name === "eidnara_memory" && isGet ? textsOf(answer) : [];
    });
    const typed = messages.filter(({ role }) => role === "user");
    const text = converseRequest({ messages: typed }).messages;
    const unhinted = text.replace(HINT, (hint) => " ".repeat(hint.length));
    const hints = text.slice(prompt ? unhinted.lastIndexOf(prompt) : 0).match(HINT) ?? [];
    const hinted = hints.flatMap((hint) => hint.match(/^- .*$/gm) ?? []);
    return [...read, ...hinted].map((text) => text.trim()).filter(Boolean);
}

/**
 * What stood there where the harness reaches Eidnara by its tools alone: the texts that the store holds, those that the
 * task's searches named and its reads gave, and what of the reads the request shows, an earlier task's among them.
 */
async function toolStages(arm: Arm, body: ConverseBody | undefined, prompt: string) {
    const { host, identity } = daemonOf(arm);
    const rows = await storedRows(host, identity);
    const texts = new Map(rows.map(({ id, summary }) => [id, summary]));
    const messages = body?.messages ?? [];
    const own = arm.serverTools();
    /** The answers of the tool mode behind a message, each in the first line of its result. Another tool can print the like. */
    const given = (start: number) =>
        turnExchanges(messages, start).flatMap(({ name, output }) => {
            if (!own.includes(name)) return [];
            const answer: any = parsed(output.split("\n", 1)[0] ?? "") ?? {};
            const { results = [], content: { summary = "", rationale = "" } = {} } = answer;
            const named: string[] = results.map(({ key }: { key: string }) => texts.get(key) ?? "");
            return [{ named, read: `${summary}\n${rationale}`.trim() }];
        });
    const text = (of: string[]) => ({ text: of.filter(Boolean).join("\n") });
    const ofTask = given(promptAt(messages, prompt)).flatMap(({ named, read }) => [...named, read]);
    return {
        stored: new Set(texts.values()).size,
        capture: text([...texts.values()]),
        retrieval: body ? text(ofTask) : NO_REQUEST,
        selection: body ? text(given(-1).map(({ read }) => read)) : NO_REQUEST,
    };
}

/** The product puts its block ahead of the first message; one that a later message quotes is none of it. */
const blockOf = (body: ConverseBody) =>
    memoryBlock({ request: converseRequest({ ...body, messages: body.messages?.slice(0, 1) }) });

/**
 * The part of a task's last request that is its own: the block of memory, and what stands from its `prompt` on. What an
 * earlier task of the session asked, searched for and was answered stands between the two.
 */
export function ownInput(body: ConverseBody | undefined, prompt: string): StageText {
    const messages = body?.messages ?? [];
    const from = promptAt(messages, prompt);
    if (!body || from < 0) return NO_REQUEST;
    const [{ role, content }, ...behind] = messages.slice(from) as [(typeof messages)[number]];
    // Of a task that was stopped its prompt or its last call's result can stand in one message with this prompt, ahead of it.
    const at = content.map(({ text }) => String(text ?? "").includes(prompt)).lastIndexOf(true);
    const text = String(content[at]?.text ?? "");
    const own = [{ text: text.slice(text.lastIndexOf(prompt)) }, ...content.slice(at + 1)];
    const messagesOwn = [{ role, content: own }, ...behind];
    return { text: [blockOf(body), requestText({ messages: messagesOwn })].join("\n") };
}

/**
 * What stood at the stages ahead of the model under the turn `key`, whose keyed calls are those behind `before`, and
 * how many distinct texts Eidnara's statements held.
 */
export async function memoryStages(
    arm: Arm,
    key: string,
    before: number,
    prompt: string,
): Promise<Pick<RecordRow["stages"], "capture" | "retrieval" | "selection"> & { stored?: number }> {
    const { spec, main } = arm;
    const body = main.mainRequest(key);
    if (isByTools(spec)) return toolStages(arm, body, prompt);
    if (runsEidnara(spec)) {
        const { host, identity } = daemonOf(arm);
        const stored = await storedAndLeftOut(host, identity);
        const block = body && blockOf(body);
        const messages = body?.messages ?? [];
        const found = memoryReads(messages, prompt);
        const shown = memoryReads(messages);
        return {
            stored: stored.statements.size,
            capture: { text: [...stored.statements.keys()].join("\n") },
            retrieval: retrievalStage(stored, block, found),
            selection: block === undefined ? NO_REQUEST : { text: [block, ...shown].join("\n") },
        };
    }
    if (spec.memory !== "keyed") {
        return { capture: { text: "" }, retrieval: { text: "" }, selection: { text: "" } };
    }
    const texts = new Map<string, string>();
    for (const line of linesOf(arm.keyedLog())) {
        const row = JSON.parse(line) as KeyedRow;
        if (typeof row.id !== "string" || texts.has(row.id))
            throw new Error("the log is not whole");
        texts.set(row.id, rowText(row));
    }
    const answered = linesOf(arm.keyedCalls())
        .slice(before)
        .map((line): { rows: string[]; isError?: true } => JSON.parse(line));
    const returned = answered.flatMap(({ rows }) => rows);
    const unknown = returned.find((id) => !texts.has(id));
    if (unknown !== undefined) throw new Error(`the log's server returned no row ${unknown}`);
    // Results of an earlier task of the session can stand in the request too.
    const exchanges = turnExchanges(body?.messages ?? [], -1);
    const selected = exchanges.filter(({ name }) => arm.keyedTools().includes(name));
    return {
        capture: { text: [...texts.values()].join("\n") },
        retrieval:
            answered.length > 0 && answered.every(({ isError }) => isError)
                ? { unseen: "a call of the log's tools failed" }
                : { text: returned.map((id) => texts.get(id)).join("\n") },
        selection: body
            ? { text: selected.map(({ output }) => resultText({ text: output })).join("\n") }
            : NO_REQUEST,
    };
}

function modelCall({ role, caller, status, ms, reported }: Heard): ModelCall {
    // A finished call whose answer leaves out a cache figure read or wrote none.
    const cached = status === 200 && reported ? 0 : null;
    return {
        owner: ownerOf({ role, caller }),
        tokens_in: reported?.inputTokens ?? null,
        cache_read: reported?.cacheReadInputTokens ?? cached,
        cache_write: reported?.cacheWriteInputTokens ?? cached,
        tokens_out: reported?.outputTokens ?? null,
        elapsed_ms: Math.round(ms),
    };
}

function upkeepOf(arm: Arm): RecordRow["upkeep"] {
    if (arm.spec.memory === "none") return "none";
    if (arm.spec.memory === "keyed") return { log: { bytes: arm.keyedLog().length } };
    const processor = procStats(arm.hostPid());
    if (processor === null) throw new Error("the daemon's processor time cannot be read");
    const store = arm.storeBytes();
    return {
        index: {
            store,
            size: arm.storeSize(),
            // The daemon's own process since its start, with its answers to this driver and without the harnesses that
            // it runs for its model calls.
            processor_ms: Math.round(processor.cpuMs),
            product_calls: 0,
        },
    };
}

/**
 * Puts each call that stands beside the agent's (`isBeside`) into the row of the task that it was made for, whatever turn was
 * open, and returns those that were made for the history.
 */
export function shareOut(beside: readonly Heard[], rows: ReadonlyMap<string, RecordRow>) {
    const history: ModelCall[] = [];
    for (const call of beside) {
        const row = rows.get(call.madeFor ?? call.turn ?? "");
        (row?.model_calls ?? history).push(modelCall(call));
        const isProduct = ownerOf(call) === "product";
        if (isProduct && row && typeof row.upkeep === "object" && "index" in row.upkeep)
            row.upkeep.index.product_calls += 1;
    }
    return history;
}

/**
 * Asks one task and reads its row, which holds no call beside the agent's yet, the stages before a keyed log takes the turn
 * and the upkeep behind it, and how many distinct texts Eidnara's statements hold.
 */
async function taskRow(
    living: LivingArm,
    at: { id: string; session: number; turn: number },
    task: Workflow["tasks"][number],
    { time, permissions, ...inputs }: GivenInputs,
    harness: string,
): Promise<{ row: RecordRow; stored?: number; marks: TurnMark[] }> {
    const { arm, calls } = living;
    const { spec, main } = arm;
    const before = spec.memory === "keyed" ? linesOf(arm.keyedCalls()).length : 0;
    const turn: Turn = {
        index: at.turn,
        kind: "probe",
        user: task.prompt,
        steps: [],
        factIds: [],
    };
    const budget = new TaskBudget(inputs.budget);
    const result = await live(living, at.id, turn, time.task_deadline_ms, budget);
    const { answer, error, ms, began } = result;
    const { spent } = budget;
    // What came first ended the task: a harness can stand until its deadline behind a call that was refused.
    const stoppedAt = spent ? Math.min(ms, spent.at - began) : ms;
    const timedOut = result.timedOut && !(spent && spent.at - began < time.task_deadline_ms);
    const budgetEnd = spent && `stopped at ${spent.limit} by a call of the ${spent.by}: ${error}`;
    const stopped = timedOut ? "stopped at the deadline" : budgetEnd;
    const offered = main.mainTurn(at.id)?.offered.sort().join();
    // Pi and OpenCode can cut the prompt from a turn's first request by a compaction, and it is a request all the same.
    if (spec.harness === "command" && error === undefined && offered === undefined)
        throw new Error(`turn ${at.id} was answered and reached no request of the agent`);
    const stated = [...(permissions.tools[harness]?.[spec.memory] ?? [])].sort().join();
    if (offered !== undefined && offered !== stated) {
        throw new Error(`turn ${at.id} offered ${offered} and the inputs state ${stated}`);
    }
    const { stored, ...stages } = await memoryStages(arm, at.id, before, task.prompt);
    const isAnswered = hasAnswer({ answer, error });
    arm.logTurn({ ...at, user: task.prompt, answer: isAnswered ? answer : "" });
    const request = main.mainRequest(at.id);
    const own = calls.filter((call) => call.turn === at.id && !isBeside(call));
    const row: RecordRow = {
        task: task.id,
        prompt_digest: sha256(task.prompt),
        answer: isAnswered ? answer : null,
        censored: timedOut ? "hard_deadline_ms" : (spent?.limit ?? null),
        ...(!timedOut && spent && { ended_by: spent.by }),
        elapsed_ms: timedOut ? time.task_deadline_ms : Math.round(stoppedAt),
        model_calls: own.map(modelCall),
        tool_calls: main.toolCalls
            .filter(({ turn }) => turn === at.id)
            .map(({ name, input }) => ({ name, key: sha256(canonicalJson([name, input])) })),
        stages: {
            ...stages,
            model_input: request ? { text: requestText(request) } : NO_REQUEST,
            own_input: ownInput(request, task.prompt),
            final_action: error === undefined ? { text: answer } : { unseen: stopped ?? error },
        },
        upkeep: upkeepOf(arm),
    };
    return { row, stored, marks: marksOf({ task: task.id }, result) };
}

type Lived = Awaited<ReturnType<Arm["prompt"]>>;
type Counts = Pick<Lived, "cutAttempts" | "lateEvents" | "refusedSends">;
type Named = { task: string } | { turn: string };

/**
 * What a turn met and its row has no member for. A task's mark names the `task`, and a history turn's names the `turn`
 * by its session and its place in it, as the turn's key does. `PromptResult` says what each count is of.
 */
export type TurnMark = Named & Counts;

/** The mark of the turn that `of` names, or none. */
export function marksOf(of: Named, { cutAttempts, lateEvents, refusedSends }: Counts): TurnMark[] {
    const met = { cutAttempts, lateEvents, refusedSends };
    return cutAttempts || lateEvents || refusedSends ? [{ ...of, ...met }] : [];
}

/** What one turn of history sent to the gateway that answered it from its script. */
export interface WorkTurn {
    turn: string;
    requests: number;
    requestBytes: number;
    estimatedInputTokens: number;
}

/** What one arm of a run did, beside its record. */
export interface ArmReport {
    harness: string;
    age: Age;
    means: Means;
    /** The arm's directory under `arms/`. */
    place: string;
    /** How many tasks got no answer. */
    unanswered: number;
    /** Each of those tasks with the reason that its record holds. */
    failures: string[];
    /** Whether an arm with Eidnara's memory on held a statement behind the last task, or null for another means. */
    stored: boolean | null;
    /** The state of the daemon's fused search route, or null where it reported none. */
    searchAdmission: unknown;
    /** For each search of the product's whose result a task's last request holds, whether the fused route gave one. */
    fusedSearches: boolean[];
    sessions: LivedRun["sessions"];
    waits: LivedRun["waits"];
    workTurns: WorkTurn[];
    /**
     * One for each task and each turn of history that has one, as `marks.json` in the arm's directory under `results/`
     * holds them. A mark ends no comparison; whether the run counts is decided behind it.
     */
    marks: TurnMark[];
}

const total = (figures: (number | null)[]) =>
    figures.reduce<number>((all, figure) => all + (figure ?? 0), 0);

/** Lives one turn of history as it is written, says what it sent, and adds the turn's mark to `marks`. */
async function workTurn(
    living: LivingArm,
    at: { id: string; session: number; turn: number },
    { user, steps }: Exclude<WorkflowTurn, { task: string }>,
    deadlineMs: number,
    marks: TurnMark[],
): Promise<WorkTurn> {
    const { arm, calls, written } = living;
    const { id, turn: index } = at;
    const scripted = steps.map((step) =>
        "text" in step ? { kind: "text" as const, ...step } : { kind: "tool" as const, ...step },
    );
    const own = arm.writing(user);
    const turn: ArmTurn = { index, kind: "filler", user, steps: scripted, factIds: [], own };
    const { answer, error, ...met } = await live(living, id, turn, deadlineMs);
    marks.push(...marksOf({ turn: id }, met));
    // A turn that was not lived as written leaves another history than the workflow states.
    if (error !== undefined) throw new Error(`history turn ${id} ended in ${error}`);
    if (arm.main.scriptMismatches > 0) throw new Error(`history turn ${id} left its script`);
    // The script answers an agent alone. A harness whose requests are not known as one's would hear the model instead.
    if (!arm.main.mainTurn(id))
        throw new Error(`history turn ${id} reached no request of the agent`);
    const all = arm.main.mainTurn(id)?.exchanges ?? [];
    const made = all.filter(({ name }) => name === own[0]?.tool);
    const { output = "" } = made.at(-1) ?? {};
    if (own.length > 0 && !output.includes('"outcome":"written"'))
        throw new Error(`history turn ${id} was not written down: ${output.slice(0, 200)}`);
    arm.logTurn({ ...at, user, answer });
    const sent = calls.filter(({ caller }) => caller === "main_scripted");
    // Each call of the arm's own took one request more than the harness alone would have sent, which is the last.
    for (const [place, call] of sent.slice(sent.length - made.length).entries()) {
        const bytes = Buffer.byteLength(JSON.stringify(made[place]?.input));
        const tokens = { tokens_in: call.estimatedInputTokens, tokens_out: estimateTokens(bytes) };
        const cached = { cache_read: 0, cache_write: 0, elapsed_ms: Math.round(call.ms) };
        written.push({ owner: "harness", ...tokens, ...cached });
    }
    const sum = (of: "requestBytes" | "estimatedInputTokens") =>
        total(sent.map((call) => call[of]));
    return {
        turn: id,
        requests: sent.length,
        requestBytes: sum("requestBytes"),
        estimatedInputTokens: sum("estimatedInputTokens"),
    };
}

/** For each search of the product's among `exchanges`, whether the fused route gave it. */
export function fusedOf(exchanges: readonly ToolExchange[]): boolean[] {
    const searches = exchanges.filter(({ name }) => name === "eidnara_search");
    return searches.map(({ output }) => output.includes("match=fused"));
}

/** The turns of a session with each row of tasks that stand side by side turned about. What a turn of history states stays ahead. */
export function turned(turns: readonly WorkflowTurn[]): WorkflowTurn[] {
    const done: WorkflowTurn[] = [];
    for (let at = 0; at < turns.length; ) {
        let end = at;
        while (end < turns.length && "task" in (turns[end] as WorkflowTurn)) end++;
        done.push(...turns.slice(at, end).reverse(), ...turns.slice(end, end + 1));
        at = end + 1;
    }
    return done;
}

/** Lives the sessions of the project of one age: a row for each task they ask, and what the report says of them. */
async function livedSessions(
    living: LivingArm,
    { workflow, inputs, order }: Comparison,
    { harness, age }: Cell,
) {
    const { arm } = living;
    const { time } = inputs;
    const rows = new Map<string, RecordRow>();
    const workTurns: WorkTurn[] = [];
    const fusedSearches: boolean[] = [];
    const marks: TurnMark[] = [];
    let searchAdmission: unknown = null;
    let storedCount: number | undefined;
    const sessions = { count: 0, open_ms: 0, paused_ms: 0 };
    const waits = { turns: 0, total_ms: 0, longest_ms: 0, late: 0 };
    const paused = async (ms: number) => {
        const from = performance.now();
        await Bun.sleep(ms);
        sessions.paused_ms += performance.now() - from;
    };
    const pauseMs = indexPauseMs(arm.ctx);
    // An arm with Eidnara's tools alone searches without the index, and its daemon makes one all the same, beside the task.
    const isIndexed = pauseMs > 0 && keepsMemory(arm.spec);
    for (const [session, written] of workflow.projects[age].sessions.entries()) {
        const turns = order === "turned" ? turned(written) : written;
        await arm.openSession(session);
        const opened = performance.now();
        for (const [index, turn] of turns.entries()) {
            const at = { id: `${session}:${index}`, session, turn: index };
            const from = performance.now();
            living.waited = 0;
            if ("task" in turn) {
                const task = workflow.tasks.find((task) => task.id === turn.task);
                if (!task) throw new Error(`the workflow holds no task ${turn.task}`);
                if (isIndexed) await waiting(living, () => indexed(arm));
                await paused(pauseMs);
                if (isIndexed) await waiting(living, () => indexed(arm));
                const asked = await taskRow(living, at, task, inputs, harness.name);
                const { row, stored } = asked;
                storedCount = stored;
                marks.push(...asked.marks);
                recordLine(row);
                rows.set(at.id, row);
                fusedSearches.push(...fusedOf(arm.main.mainTurn(at.id)?.exchanges ?? []));
            } else {
                workTurns.push(await workTurn(living, at, turn, time.history_deadline_ms, marks));
            }
            waits.turns += 1;
            waits.total_ms += living.waited;
            waits.longest_ms = Math.max(waits.longest_ms, living.waited);
            // The next turn starts a period behind this one, and behind a late one at once.
            const left = time.pace_ms - (performance.now() - from);
            if (left < 0) waits.late += 1;
            await paused(Math.max(0, left));
        }
        if (hasPlugin(arm.spec)) {
            searchAdmission = (await ask(arm, "session.status")).search_admission ?? null;
        }
        arm.setTurn(null);
        sessions.count += 1;
        sessions.open_ms += performance.now() - opened;
        await arm.closeSession();
        await Bun.sleep(time.session_gap_ms);
    }
    sessions.open_ms = Math.round(sessions.open_ms);
    sessions.paused_ms = Math.round(sessions.paused_ms);
    waits.total_ms = Math.round(waits.total_ms);
    waits.longest_ms = Math.round(waits.longest_ms);
    const told = { searchAdmission, fusedSearches, sessions, waits, workTurns, marks };
    return { rows, storedCount, told };
}

/** What a record's head says of the arm that lived it. A member that the arm cannot give is left out. */
export function livedRun(
    { spec, ctx }: Pick<Arm, "spec" | "ctx">,
    { storedCount, told }: Omit<Awaited<ReturnType<typeof livedSessions>>, "rows">,
    {
        history,
        own,
        indexes,
    }: { history: ModelCall[]; own: ModelCall[]; indexes: LivedRun["indexes"] },
): LivedRun {
    const { searchAdmission, fusedSearches, sessions, waits, workTurns } = told;
    const route = ctx.productionSearchManifest ? "production" : "fixture_scan";
    return {
        sandbox: ctx.sandboxDir ? "on" : "off",
        sessions,
        waits,
        ...(runsEidnara(spec) && {
            search_route: isByTools(spec) ? "tool_mode" : route,
            ...(searchAdmission !== null && { search_admission: searchAdmission }),
            fused_searches: fusedSearches,
            ...(storedCount !== undefined && { stored_memories: { count: storedCount } }),
        }),
        work_turns: {
            basis: "estimated",
            turns: workTurns.map(({ requests, requestBytes, estimatedInputTokens }, i) => ({
                turn: i + 1,
                requests,
                request_bytes: requestBytes,
                input_tokens: estimatedInputTokens,
            })),
        },
        ...(runsEidnara(spec) && { history_calls: history }),
        harness_history_calls: own,
        indexes,
    };
}

const DRIVEN = { "pi-rpc": "pi", "opencode-serve": "opencode", command: "command" } as const;

/** The directory of an arm under `arms/`: the harness's place in the run and eight hex digits of the arm's name. */
export function armPlace(harness: number, name: string): string {
    return `${harness}-${sha256(name).slice(0, 8)}`;
}

/** The arm of a means in the harness of a file. Its gateways forward the daemon's calls as they come. */
export function armOf({ driver }: HarnessFile, memory: Means, name: string): ArmSpec {
    return { name, harness: DRIVEN[driver], memory, stripClosureTemperature: false };
}

/** Those of the run's means that the harness can run, in the order in which they are lived. */
export function meansOf(
    { means, order }: Pick<Comparison, "means" | "order">,
    { memory }: HarnessFile,
): Means[] {
    const kept = means.filter((kind) => memory.includes(kind));
    return order === "turned" ? kept.reverse() : kept;
}

/** Those of the run's means that the harness cannot be given, or nothing where it can be given all. */
export function notOffered({ means }: Pick<Comparison, "means">, { memory }: HarnessFile) {
    const lacking = means.filter((kind) => !memory.includes(kind));
    return lacking.length > 0 ? lacking : undefined;
}

/** The arms of a run, one for each harness and means. */
export function specsOf(of: Pick<Comparison, "harnesses" | "means">): ArmSpec[] {
    return of.harnesses.flatMap((harness) =>
        meansOf(of, harness).map((memory) => armOf(harness, memory, harness.name)),
    );
}

/** The paths that the sandbox leaves readable to some arm of a run, the arms' own roots aside. */
export function keepOf(of: Pick<Comparison, "harnesses" | "means" | "gatewayBin">): string[] {
    const own = of.harnesses.flatMap((harness) => toolDirs(harness, of.gatewayBin));
    return sharedKeep(specsOf(of), own);
}

/** Lives one means in one cell, writes its record and its marks once the arm has stopped, and says what it did. */
async function runArm(
    comparison: Comparison,
    cell: Cell,
    means: Means,
    build: string,
): Promise<ArmReport> {
    const { workflow, harnesses, inputs, dir } = comparison;
    const { harness, age } = cell;
    const project = workflow.projects[age];
    const name = `${harness.name}-${age}-${means}`;
    // The path of a daemon's data root, which stands below, has a limit, and a harness prints its working directory into
    // its requests: the place is as long in bytes for each arm of a harness and names neither its age nor its means.
    // Its count of tokens can differ by a few for each arm.
    const place = armPlace(harnesses.indexOf(harness), name);
    const root = armRoot(join(dir, "arms"), place);
    const workdir = join(root, "work");
    mkdirSync(workdir);
    writeRepo(project, workdir);
    initRepo(workdir, project.commit_date);
    const calls: Heard[] = [];
    const beside: Heard[] = [];
    const models = new Set<unknown>();
    const spec = armOf(harness, means, name);
    const context: ArmContext = {
        root,
        resultsDir: armRoot(join(dir, "results"), name),
        workdir,
        sandboxDir: comparison.sandbox ? dir : "",
        productionSearchManifest: comparison.productionSearchManifest,
        gatewayBin: comparison.gatewayBin,
        model: {
            id: inputs.model.identifier,
            contextTokens: inputs.budget.context_window_tokens,
            outputTokens: inputs.model.output_tokens,
        },
        enforceWindow: true,
        onCall: (call, reported) => {
            calls.push({ ...call, reported });
            if (isBeside(call)) beside.push({ ...call, reported });
        },
        fixtureBin: comparison.fixtureBin,
        upstream: (command, sent) => {
            models.add(command.input.modelId);
            return comparison.upstream(command, sent);
        },
    };
    const arm = harness.command ? new CommandArm(spec, context, harness) : makeArm(spec, context);
    const living: LivingArm = { arm, calls, waited: 0, written: [], indexes: new Map() };
    let lived: Awaited<ReturnType<typeof livedSessions>>;
    try {
        await arm.start();
        const pid = arm.hostPid();
        if (pid !== undefined && fileMark(`/proc/${pid}/exe`) !== build) {
            throw new Error("the daemon runs another build than the manifest states");
        }
        lived = await livedSessions(living, comparison, cell);
    } catch (error) {
        await arm.stop().catch(() => undefined);
        throw new Error(`the arm ${name}: ${error}`, { cause: error });
    }
    await arm.stop();
    models.delete(inputs.model.identifier);
    if (models.size > 0) throw new Error(`the arm ${name} called ${[...models]} too`);
    const { storedCount = 0, told } = lived;
    const behind = shareOut(beside, lived.rows);
    const history = behind.filter(({ owner }) => owner === "product").concat(living.written);
    const own = behind.filter(({ owner }) => owner === "harness");
    const rows = [...lived.rows.values()];
    const unanswered = rows.filter((row) => row.answer === null);
    const head: RecordHead = {
        schema: "eval-compare-record/v1",
        harness: harness.name,
        means,
        workflow: workflow.id,
        age,
        fixed: fixedInputs(comparison, cell),
        run: livedRun(arm, lived, { history, own, indexes: [...living.indexes.values()] }),
        tasks: rows.length,
    };
    // The scorer refuses all records beside one that was cut short, so each gets its name once it is whole.
    const staged = join(dir, "records", `${name}.staged`);
    try {
        writeFileSync(staged, recordText(head, rows), { flag: "wx" });
        linkSync(staged, join(dir, "records", `${name}.jsonl`));
    } finally {
        rmSync(staged, { force: true });
    }
    // No arm can write in this directory of its results while the sandbox is on, so none leaves a file of this name.
    const marks = join(context.resultsDir, "marks.json");
    writeFileSync(marks, `${JSON.stringify(told.marks)}\n`, { flag: "wx" });
    return {
        harness: harness.name,
        age,
        means,
        place,
        unanswered: unanswered.length,
        failures: unanswered.map(({ task, stages: { final_action: end } }) =>
            `${task}: ${"unseen" in end ? end.unseen : "an empty answer"}`.replace(/\s+/g, " "),
        ),
        stored: keepsMemory({ memory: means }) ? storedCount > 0 : null,
        ...told,
    };
}

/** Throws where the model does not answer a first call to its end within `deadlineMs`, by the rule of the gateway. */
export async function checkModel(
    identifier: string,
    deadlineMs: number,
    upstream: Upstream,
): Promise<void> {
    const call = new AbortController();
    // The deadline ends the wait by itself: the client does not hear the signal while it asks for credentials.
    const { done } = await within(askModel(identifier, call.signal, upstream), deadlineMs);
    call.abort();
    if (!done) throw new Error(`the call timed out after ${deadlineMs} ms`);
}

async function askModel(modelId: string, abortSignal: AbortSignal, upstream: Upstream) {
    const messages = [{ role: "user" as const, content: [{ text: "Answer with one word." }] }];
    const command = new ConverseStreamCommand({ modelId, messages });
    const { stream } = (await upstream(command, { abortSignal })) as {
        stream: AsyncIterable<Record<string, unknown>>;
    };
    const seen = new Set<string>();
    for await (const event of stream) {
        for (const type of Object.keys(event)) seen.add(type);
        // The answer is whole here, however late the stream closes.
        if (seen.has("messageStop") && seen.has("metadata")) break;
    }
    const failed = [...seen].some((type) => type.endsWith("Exception"));
    if (failed || !seen.has("messageStop") || !seen.has("metadata")) {
        throw new Error(`the model ${modelId} does not answer`);
    }
}

/** The interfaces to a model that an arm's gateways speak. */
const APIS = ["bedrock-converse-stream", "anthropic-messages"];

/** What tells a file from another one that takes its name. */
function fileMark(path: string): string {
    const { dev, ino, size, mtimeMs } = statSync(path);
    return [dev, ino, size, mtimeMs].join();
}

export const binaryDigest = (path: string): BinaryDigest => ({
    kind: "present",
    sha256: createHash("sha256").update(readFileSync(path)).digest("hex"),
});

/**
 * The longest run directory of a run whose last harness with Eidnara stands at `harness`. The daemon's fixture, whose
 * control socket stands in its data root, takes a root of `ROOT_LIMIT` bytes, and that of an arm stands at
 * `/arms/0-0a1b2c3d/host-data` below a run's directory, with the harness's place where the first 0 is.
 */
const maxDirBytes = (harness: number) =>
    ROOT_LIMIT - Buffer.byteLength(`/arms/${armPlace(harness, "")}/host-data`);

/**
 * The caller's values as they stand at the start, held to what the forms of the run's files can state. A run of record
 * is held to its sandbox and its route too, and a sandboxed run's root to what the arms can read. Nothing is started or
 * installed.
 */
export function taken(given: Comparison): Comparison {
    const { means } = given;
    const inputs = parseInputs(JSON.stringify(given.inputs));
    if (new Set(means).size !== means.length || !means.every((kind) => MEANS.includes(kind))) {
        throw new Error(`the means are not distinct ones of ${MEANS}`);
    }
    const workflow = readWorkflow(JSON.stringify(given.workflow));
    const harnesses = given.harnesses.map((file) => parseHarness(JSON.stringify(file)));
    const comparison = { ...given, harnesses, means: [...means], inputs, workflow };
    if (new Set(harnesses.map(({ name }) => name)).size !== harnesses.length || !harnesses.length)
        throw new Error("the harnesses are not one or more of distinct names");
    for (const harness of harnesses) checkHarness(comparison, harness);
    if (given.stated?.kind && !(given.sandbox && given.productionSearchManifest))
        throw new Error("a run of record has the sandbox and the production search route");
    if (given.sandbox) checkRunRoot(given.dir, keepOf(comparison));
    const bytes = Buffer.byteLength(realDirectory(given.dir));
    const last = harnesses
        .map((harness) => meansOf(comparison, harness).some((memory) => runsEidnara({ memory })))
        .lastIndexOf(true);
    const room = maxDirBytes(last);
    if (last >= 0 && bytes > room)
        throw new Error(
            `--out is ${bytes} bytes long, and an arm with Eidnara has room for ${room}. Nothing was started.`,
        );
    return comparison;
}

/** Throws where the driver cannot run `harness` with a means of the run, or the inputs state no tools for one. */
export function checkHarness(
    comparison: Pick<Comparison, "means" | "inputs" | "gatewayBin">,
    harness: HarnessFile,
): void {
    const { name, eidnara, command } = harness;
    const asked = meansOf(comparison, harness);
    if (asked.length === 0) throw new Error(`the harness ${name} runs none of the means`);
    for (const memory of asked) {
        const isServed = memory === "eidnara" && command && eidnara === "tools";
        const isOutside = runsEidnara({ memory }) && (command || eidnara === "tools");
        if (isOutside && !(isServed && comparison.gatewayBin))
            throw new Error(`the harness ${name} is given no tool mode of eidnara-host`);
        if (!comparison.inputs.permissions.tools[name]?.[memory])
            throw new Error(`the inputs state no tools of ${name} with ${memory}`);
    }
    if (command && !APIS.includes(command.model.api))
        throw new Error(`the harness ${name} calls the model by another interface than ${APIS}`);
}

/**
 * Lives the workflow once for each harness, age and means, one arm after another. It leaves `records/`, which holds the
 * manifest and a record an arm, `results/<arm>/marks.json` with the arm's marks, and `work.json` beside them, which
 * holds the reports of the arms that have ended, their marks among them. A mark ends no comparison; whether the run
 * counts is decided behind it. It returns the reports. It throws ahead of the first arm where the model does not
 * answer, and at the first arm that does not live its sessions.
 */
export async function compare(given: Comparison): Promise<ArmReport[]> {
    const comparison = taken(given);
    const { workflow, harnesses, inputs, upstream, fixtureBin, dir } = comparison;
    const { kind, started_at, ...stated }: Partial<RunStated> = comparison.stated ?? {};
    await checkModel(inputs.model.identifier, inputs.time.task_deadline_ms, upstream);
    claimRunDir(dir);
    const cells = harnesses.flatMap((harness) => AGES.map((age) => ({ harness, age })));
    const build = fileMark(fixtureBin);
    const manifest = {
        schema: "eval-compare-manifest/v1",
        kind,
        started_at,
        build: binaryDigest(fixtureBin),
        ...stated,
        fixed: inOrder(fixedInputs(comparison)),
        order: comparison.order ?? "as_written",
        harnesses: harnesses.map(({ name, version }) => ({ name, version })),
        workflows: [{ id: workflow.id, outcome: workflow.outcome }],
        asked: cells.map(({ harness, age }) => ({
            harness: harness.name,
            workflow: workflow.id,
            age,
            means: meansOf(comparison, harness),
            not_offered: notOffered(comparison, harness),
        })),
    };
    const manifestText = `${JSON.stringify(manifest, null, 2)}\n`;
    writeFileSync(join(armRoot(dir, "records"), "manifest.json"), manifestText, { flag: "wx" });
    comparison.onManifest?.();
    const reports: ArmReport[] = [];
    for (const cell of cells) {
        for (const means of meansOf(comparison, cell.harness)) {
            reports.push(await runArm(comparison, cell, means, build));
            publishJsonAtomically(reports, join(dir, "work.json"));
        }
    }
    return reports;
}
