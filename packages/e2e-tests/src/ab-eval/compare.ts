/**
 * The driver of a comparison of memory means: it lives one workflow on its fresh and its aged project through one
 * harness, once with each means, and leaves the records that `eval_runner compare-score` reads. The form of a record is
 * that of `crates/eval-core/src/compare.rs`. The driver reads no label and knows no right answer.
 */
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ConverseStreamCommand } from "@aws-sdk/client-bedrock-runtime";
import { canonicalJson } from "../canonical-json";
import { waitFor } from "../harness-primitives";
import { memoryBlock, storedStatements } from "../standing-rules";
import { type Arm, type ArmSpec, armRoot, makeArm } from "./arms";
import {
    type CallRecord,
    converseRequest,
    PRODUCT_CALLERS,
    type ReportedUsage,
    requestText,
    resultText,
    turnExchanges,
    type Upstream,
} from "./gateway";
import { type KeyedRow, rowText } from "./keyed-log";
import { procStats } from "./procs";
import { claimRunDir } from "./run-dir";
import { runsEidnara } from "./sandbox";
import { digestsOf, readWorkflow, sha256, type Workflow, type WorkflowTurn } from "./workflow";
import { initRepo, type Turn, writeRepo } from "./world";

export type Means = ArmSpec["memory"];
export type Age = keyof Workflow["projects"];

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
        /** Every tool that each means offers the model, the harness's own among them. An arm that offers others ends the run. */
        tools: Record<Means, string[]>;
    };
    /** The model of the harness's calls and of the product's own, whose output limits the daemon sets itself. */
    model: { identifier: string; output_tokens: number };
    /** The records state these. The gateways refuse a request past the window; the driver stops a turn by none of the others. */
    budget: {
        max_model_calls: number;
        max_tool_calls: number;
        max_tokens_in: number;
        max_tokens_out: number;
        max_no_progress_iterations: number;
        context_window_tokens: number;
    };
}

export interface Comparison {
    workflow: Workflow;
    /** `name` and `version` are what the manifest and the records call the harness that `driver` starts. */
    harness: { driver: ArmSpec["harness"]; name: string; version: string };
    means: readonly Means[];
    inputs: GivenInputs;
    /** Answers every call that an arm's gateways forward. */
    upstream: Upstream;
    /**
     * The daemon's test fixture, which each arm with Eidnara starts and whose digest every manifest states as the build.
     * The driver asks its control channel whether a run of the daemon is under way.
     */
    fixtureBin: string;
    /** Missing or empty. `records/` in it holds the manifest and the records alone. */
    dir: string;
}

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

export interface RecordHead {
    schema: "eval-compare-record/v1";
    harness: string;
    means: Means;
    workflow: string;
    age: Age;
    fixed: FixedInputs;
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
    censored: "hard_deadline_ms" | null;
    elapsed_ms: number;
    model_calls: ModelCall[];
    tool_calls: { name: string; key: string }[];
    stages: Record<
        "capture" | "retrieval" | "selection" | "model_input" | "final_action",
        StageText
    >;
    upkeep:
        | "none"
        | { log: { bytes: number } }
        | {
              index: {
                  store: { file: number; wal: number; shm: number };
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
    max_no_progress_iterations context_window_tokens tasks
    task prompt_digest answer censored
    owner tokens_in cache_read cache_write tokens_out elapsed_ms model_calls tool_calls name key
    stages upkeep capture retrieval selection model_input final_action text unseen
    log bytes index store file wal shm processor_ms product_calls`.split(/\s+/);

/** `value` with its members in the order of the form, and those of a fixed input's `value` by their names. */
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
            name === "value" ? JSON.parse(canonicalJson(member)) : inOrder(member),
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

/** The five fixed inputs, of one age for a record's head and of both for the manifest. */
function fixedInputs({ workflow, inputs }: Comparison, age?: Age): FixedInputs {
    const { context_window_tokens, ...budgets } = inputs.budget;
    const { fresh, aged } = workflow.projects;
    const dates = { fresh: fresh.commit_date, aged: aged.commit_date };
    const { projects } = digestsOf(workflow);
    const { identifier } = inputs.model;
    return {
        time: digest({ commit_date: age ? dates[age] : dates, ...inputs.time }),
        permissions: digest({
            workspace: "a directory of the arm's own, which holds the project's files",
            principal: "the user that runs the driver",
            sandbox: "off",
            ...inputs.permissions,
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
type Heard = CallRecord & { reported?: ReportedUsage };

/** An arm with what its gateways have recorded since the turn began. */
interface LivingArm {
    arm: Arm;
    calls: Heard[];
}

/** The daemon of an Eidnara arm, and the arm's open session as a caller of its routes. */
function daemonOf(arm: Arm) {
    if (!arm.host) throw new Error(`the arm ${arm.spec.name} has no daemon`);
    const session = arm.sessionId() ?? "";
    const identity = { project_root: arm.ctx.workdir, harness: arm.spec.harness, session };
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
async function settled({ arm, calls }: LivingArm, awaited: number): Promise<void> {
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

/** Lives one turn, with the wait for what it caused behind it and outside its time. */
async function live({ arm, calls }: LivingArm, key: string, turn: Turn, deadlineMs: number) {
    const done = arm.spec.memory === "eidnara" ? (await captured(arm)).done : 0;
    calls.length = 0;
    arm.setTurn({ key, turn, probe: null, deadlineAt: Date.now() + deadlineMs });
    const result = await arm.prompt(turn.user, deadlineMs);
    if (result.timedOut) arm.main.abandonCalls();
    arm.assertAlive(key, result.error);
    // While memory is on, the capture queue takes the user's message of every turn that reached the model.
    const isQueued = arm.spec.memory === "eidnara" && arm.main.mainTurn(key) !== undefined;
    await settled({ arm, calls }, isQueued ? done + 1 : 0);
    return result;
}

const linesOf = (log: Buffer) => log.toString("utf8").split("\n").filter(Boolean);

const NO_REQUEST = { unseen: "the agent's last request was not seen with the prompt in it" };

/** What stood at the stages ahead of the model under the turn `key`, whose keyed calls are those behind `before`. */
async function memoryStages(
    arm: Arm,
    key: string,
    before: number,
): Promise<Pick<RecordRow["stages"], "capture" | "retrieval" | "selection">> {
    const { spec, main } = arm;
    const body = main.mainRequest(key);
    if (runsEidnara(spec)) {
        const { host, identity } = daemonOf(arm);
        const stored = await storedStatements(host, identity);
        // The product puts its block ahead of the first message; one that a later message quotes is none of it.
        const first = body && { ...body, messages: body.messages?.slice(0, 1) };
        return {
            capture: { text: [...stored.keys()].join("\n") },
            retrieval: { unseen: "no surface returns the candidates of a pass" },
            selection: first
                ? { text: memoryBlock({ request: converseRequest(first) }) }
                : NO_REQUEST,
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
    const isProduct = role === "closure" || PRODUCT_CALLERS.includes(caller);
    // A finished call whose answer leaves out a cache figure read or wrote none.
    const cached = status === 200 && reported ? 0 : null;
    return {
        owner: isProduct ? "product" : "harness",
        tokens_in: reported?.inputTokens ?? null,
        cache_read: reported?.cacheReadInputTokens ?? cached,
        cache_write: reported?.cacheWriteInputTokens ?? cached,
        tokens_out: reported?.outputTokens ?? null,
        elapsed_ms: Math.round(ms),
    };
}

function upkeepOf(arm: Arm, modelCalls: readonly ModelCall[]): RecordRow["upkeep"] {
    if (arm.spec.memory === "none") return "none";
    if (arm.spec.memory === "keyed") return { log: { bytes: arm.keyedLog().length } };
    const processor = procStats(arm.hostPid());
    if (processor === null) throw new Error("the daemon's processor time cannot be read");
    const store = arm.storeBytes();
    return {
        index: {
            store,
            // The daemon's own process since its start, with its answers to this driver and without the harnesses that
            // it runs for its model calls.
            processor_ms: Math.round(processor.cpuMs),
            product_calls: modelCalls.filter(({ owner }) => owner === "product").length,
        },
    };
}

/** Asks one task and reads its row: the stages before a keyed log takes the turn, the upkeep behind it. */
async function taskRow(
    living: LivingArm,
    at: { id: string; session: number; turn: number },
    task: Workflow["tasks"][number],
    { time, permissions }: GivenInputs,
): Promise<RecordRow> {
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
    const { answer, error, ms, timedOut } = await live(living, at.id, turn, time.task_deadline_ms);
    const offered = main.mainTurn(at.id)?.offered.sort().join();
    const stated = [...permissions.tools[spec.memory]].sort().join();
    if (offered !== undefined && offered !== stated) {
        throw new Error(`turn ${at.id} offered ${offered} and the inputs state ${stated}`);
    }
    const stages = await memoryStages(arm, at.id, before);
    const isAnswered = error === undefined && answer !== "";
    arm.logTurn({ ...at, user: task.prompt, answer: isAnswered ? answer : "" });
    const request = main.mainRequest(at.id);
    const modelCalls = calls.filter((call) => call.turn === at.id).map(modelCall);
    return {
        task: task.id,
        prompt_digest: sha256(task.prompt),
        answer: isAnswered ? answer : null,
        censored: timedOut ? "hard_deadline_ms" : null,
        elapsed_ms: timedOut ? time.task_deadline_ms : Math.round(ms),
        model_calls: modelCalls,
        tool_calls: main.toolCalls
            .filter(({ turn }) => turn === at.id)
            .map(({ name, input }) => ({ name, key: sha256(canonicalJson([name, input])) })),
        stages: {
            ...stages,
            model_input: request ? { text: requestText(request) } : NO_REQUEST,
            final_action:
                error === undefined
                    ? { text: answer }
                    : { unseen: timedOut ? "stopped at the deadline" : error },
        },
        upkeep: upkeepOf(arm, modelCalls),
    };
}

/** What one turn of history sent to the gateway that answered it from its script. */
export interface WorkTurn {
    turn: string;
    requests: number;
    requestBytes: number;
    estimatedInputTokens: number;
    /** The product's own model calls behind the turn, which stand in no row of the record. */
    productCalls: number;
}

/** What one arm of a run did, beside its record. */
export interface ArmReport {
    age: Age;
    means: Means;
    /** How many tasks got no answer. */
    unanswered: number;
    /** Whether an arm with Eidnara's memory on held a statement behind the last task, or null for another means. */
    stored: boolean | null;
    /** The state of the daemon's fused search route, or null where it reported none. */
    searchAdmission: unknown;
    /** For each search of the product's whose result a task's last request holds, whether the fused route gave one. */
    fusedSearches: boolean[];
    workTurns: WorkTurn[];
}

/** Lives one turn of history as it is written, and says what it sent. */
async function workTurn(
    { arm, calls }: LivingArm,
    at: { id: string; session: number; turn: number },
    { user, steps }: Exclude<WorkflowTurn, { task: string }>,
    deadlineMs: number,
): Promise<WorkTurn> {
    const { id, turn: index } = at;
    const scripted = steps.map((step) =>
        "text" in step ? { kind: "text" as const, ...step } : { kind: "tool" as const, ...step },
    );
    const turn: Turn = { index, kind: "filler", user, steps: scripted, factIds: [] };
    const { answer, error } = await live({ arm, calls }, id, turn, deadlineMs);
    // A turn that was not lived as written leaves another history than the workflow states.
    if (error !== undefined) throw new Error(`history turn ${id} ended in ${error}`);
    if (arm.main.scriptMismatches > 0) throw new Error(`history turn ${id} left its script`);
    arm.logTurn({ ...at, user, answer });
    const sent = calls.filter(({ caller }) => caller === "main_scripted");
    const sum = (of: "requestBytes" | "estimatedInputTokens") =>
        sent.reduce((total, call) => total + call[of], 0);
    return {
        turn: id,
        requests: sent.length,
        requestBytes: sum("requestBytes"),
        estimatedInputTokens: sum("estimatedInputTokens"),
        productCalls: calls
            .filter((call) => call.turn === id)
            .map(modelCall)
            .filter(({ owner }) => owner === "product").length,
    };
}

/** Lives the sessions of the project of one age: a row for each task they ask, and what the report says of them. */
async function livedSessions(living: LivingArm, { workflow, inputs }: Comparison, age: Age) {
    const { arm } = living;
    const { time } = inputs;
    const rows: RecordRow[] = [];
    const workTurns: WorkTurn[] = [];
    const fusedSearches: boolean[] = [];
    let searchAdmission: unknown = null;
    for (const [session, turns] of workflow.projects[age].sessions.entries()) {
        await arm.openSession(session);
        for (const [index, turn] of turns.entries()) {
            const at = { id: `${session}:${index}`, session, turn: index };
            if ("task" in turn) {
                const task = workflow.tasks.find((task) => task.id === turn.task);
                if (!task) throw new Error(`the workflow holds no task ${turn.task}`);
                const row = await taskRow(living, at, task, inputs);
                recordLine(row);
                rows.push(row);
                const exchanges = arm.main.mainTurn(at.id)?.exchanges ?? [];
                const searches = exchanges.filter(({ name }) => name === "eidnara_search");
                fusedSearches.push(...searches.map(({ output }) => output.includes("match=fused")));
            } else {
                workTurns.push(await workTurn(living, at, turn, time.history_deadline_ms));
            }
            await Bun.sleep(time.pace_ms);
        }
        if (runsEidnara(arm.spec)) {
            searchAdmission = (await ask(arm, "session.status")).search_admission ?? null;
        }
        arm.setTurn(null);
        await arm.closeSession();
        await Bun.sleep(time.session_gap_ms);
    }
    return { rows, searchAdmission, fusedSearches, workTurns };
}

/** The standing arm of a means. Its gateways forward the daemon's calls as they come. */
function armOf({ harness }: Comparison, memory: Means, name: string): ArmSpec {
    return { name, harness: harness.driver, memory, stripClosureTemperature: false };
}

/** Lives one means on the project of one age, writes its record once the arm has stopped, and says what it did. */
async function runArm(
    comparison: Comparison,
    age: Age,
    means: Means,
    build: string,
): Promise<ArmReport> {
    const { workflow, harness, inputs, dir } = comparison;
    const project = workflow.projects[age];
    const name = `${age}-${means}`;
    const root = armRoot(join(dir, "arms"), name);
    const workdir = join(root, "work");
    mkdirSync(workdir);
    writeRepo(project, workdir);
    initRepo(workdir, project.commit_date);
    const calls: Heard[] = [];
    const models = new Set<unknown>();
    const arm = makeArm(armOf(comparison, means, name), {
        root,
        resultsDir: armRoot(join(dir, "results"), name),
        workdir,
        sandboxDir: "",
        model: {
            id: inputs.model.identifier,
            contextTokens: inputs.budget.context_window_tokens,
            outputTokens: inputs.model.output_tokens,
        },
        enforceWindow: true,
        onCall: (call, reported) => calls.push({ ...call, reported }),
        fixtureBin: comparison.fixtureBin,
        upstream: (command, sent) => {
            models.add(command.input.modelId);
            return comparison.upstream(command, sent);
        },
    });
    let lived: Awaited<ReturnType<typeof livedSessions>>;
    try {
        await arm.start();
        const pid = arm.hostPid();
        if (pid !== undefined && fileMark(`/proc/${pid}/exe`) !== build) {
            throw new Error("the daemon runs another build than the manifest states");
        }
        lived = await livedSessions({ arm, calls }, comparison, age);
    } catch (error) {
        await arm.stop().catch(() => undefined);
        throw new Error(`the arm ${name}: ${error}`, { cause: error });
    }
    await arm.stop();
    models.delete(inputs.model.identifier);
    if (models.size > 0) throw new Error(`the arm ${name} called ${[...models]} too`);
    const { rows, ...told } = lived;
    const head: RecordHead = {
        schema: "eval-compare-record/v1",
        harness: harness.name,
        means,
        workflow: workflow.id,
        age,
        fixed: fixedInputs(comparison, age),
        tasks: rows.length,
    };
    writeFileSync(join(dir, "records", `${name}.jsonl`), recordText(head, rows), { flag: "wx" });
    const last = rows.at(-1)?.stages.capture ?? { text: "" };
    return {
        age,
        means,
        unanswered: rows.filter((row) => row.answer === null).length,
        stored: means === "eidnara" ? "text" in last && last.text !== "" : null,
        ...told,
    };
}

/** Ends the run where the model does not answer a first call to its end, by the rule of the gateway. */
async function checkModel({ inputs, upstream }: Comparison): Promise<void> {
    const messages = [{ role: "user" as const, content: [{ text: "Answer with one word." }] }];
    const command = new ConverseStreamCommand({ modelId: inputs.model.identifier, messages });
    const abortSignal = AbortSignal.timeout(inputs.time.task_deadline_ms);
    const { stream } = (await upstream(command, { abortSignal })) as {
        stream: AsyncIterable<Record<string, unknown>>;
    };
    const seen = new Set<string>();
    for await (const event of stream) for (const type of Object.keys(event)) seen.add(type);
    const failed = [...seen].some((type) => type.endsWith("Exception"));
    if (failed || !seen.has("messageStop") || !seen.has("metadata")) {
        throw new Error(`the model ${inputs.model.identifier} does not answer`);
    }
}

/** What tells a file from another one that takes its name. */
function fileMark(path: string): string {
    const { dev, ino, size, mtimeMs } = statSync(path);
    return [dev, ino, size, mtimeMs].join();
}

/** The caller's values as they stand at the start, held to what the forms of the run's files can state. */
function taken(given: Comparison): Comparison {
    const { means } = given;
    const inputs = structuredClone(given.inputs);
    const known: Means[] = ["none", "keyed", "eidnara", "eidnara_off"];
    if (new Set(means).size !== means.length || !means.every((kind) => known.includes(kind))) {
        throw new Error(`the means are not distinct ones of ${known}`);
    }
    for (const [name, value] of Object.entries({ ...inputs.budget, ...inputs.time })) {
        if (!Number.isSafeInteger(value) || value < 0) throw new Error(`${name} is not a count`);
    }
    const workflow = readWorkflow(JSON.stringify(given.workflow));
    return { ...given, harness: { ...given.harness }, means: [...means], inputs, workflow };
}

/**
 * Lives the workflow once for each age and means, one arm after another. It leaves `records/`, which holds the manifest
 * and a record an arm, and `work.json` beside it, which holds the reports of the arms that have ended. It returns the
 * reports. It throws ahead of the first arm where the model does not answer, and at the first arm that does not live
 * its sessions.
 */
export async function compare(given: Comparison): Promise<ArmReport[]> {
    const comparison = taken(given);
    const { workflow, harness, means, fixtureBin, dir } = comparison;
    await checkModel(comparison);
    claimRunDir(dir);
    const ages: Age[] = ["fresh", "aged"];
    const build = fileMark(fixtureBin);
    const manifest = {
        schema: "eval-compare-manifest/v1",
        build: {
            kind: "present",
            sha256: createHash("sha256").update(readFileSync(fixtureBin)).digest("hex"),
        },
        fixed: inOrder(fixedInputs(comparison)),
        harnesses: [{ name: harness.name, version: harness.version }],
        workflows: [{ id: workflow.id, outcome: workflow.outcome }],
        asked: ages.map((age) => ({ harness: harness.name, workflow: workflow.id, age, means })),
    };
    const manifestText = `${JSON.stringify(manifest, null, 2)}\n`;
    writeFileSync(join(armRoot(dir, "records"), "manifest.json"), manifestText, { flag: "wx" });
    const reports: ArmReport[] = [];
    for (const age of ages) {
        for (const kind of means) {
            reports.push(await runArm(comparison, age, kind, build));
            writeFileSync(join(dir, "work.json"), `${JSON.stringify(reports, null, 2)}\n`);
        }
    }
    return reports;
}
