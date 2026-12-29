/**
 * The driver of a comparison of memory means: it lives one workflow on its fresh and its aged project through one
 * harness, once with each means, and leaves the records that `eval_runner compare-score` reads. The form of a record is
 * that of `crates/eval-core/src/compare.rs`. The driver reads no label and knows no right answer.
 */
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ConverseStreamCommand } from "@aws-sdk/client-bedrock-runtime";
import { canonicalJson } from "../canonical-json";
import { waitFor } from "../harness-primitives";
import { memoryBlock, storedStatements } from "../standing-rules";
import { type Arm, type ArmSpec, armRoot, keyedToolName, makeArm } from "./arms";
import {
    type CallRecord,
    converseRequest,
    PRODUCT_CALLERS,
    requestText,
    type Upstream,
} from "./gateway";
import { type KeyedRow, rowText } from "./keyed-log";
import { procStats } from "./procs";
import { readJsonl } from "./results";
import { claimRunDir } from "./run-dir";
import { assertRunRootMaskable, runsEidnara, sharedKeep } from "./sandbox";
import { digestsOf, sha256, type Workflow, type WorkflowTurn } from "./workflow";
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
        sandbox: "on" | "off";
        /** The tools that each means offers beside the harness's own. */
        tools: Partial<Record<Means, string[]>>;
    };
    /** The model of the harness's calls and of the product's own. */
    model: { identifier: string; output_tokens: number };
    /** The records state these. The driver stops a turn by none of them. */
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
    stages upkeep capture retrieval selection model_input final_action
    index store file wal shm processor_ms product_calls`.split(/\s+/);

/** `value` with its members in the order of the form, and those of a fixed input's `value` by their names. */
function inOrder(value: unknown, order: readonly string[] = ORDER): unknown {
    if (value === null || typeof value !== "object") return value;
    if (Array.isArray(value)) return value.map((entry) => inOrder(entry, order));
    const members = Object.entries(value).sort(
        ([a], [b]) => order.indexOf(a) - order.indexOf(b) || (a < b ? -1 : 1),
    );
    return Object.fromEntries(
        members.map(([name, member]) => [name, inOrder(member, name === "value" ? [] : order)]),
    );
}

/** The text of a record file: its head and then a line a task, in the order in which they were lived. */
export function recordText(head: RecordHead, rows: readonly RecordRow[]): string {
    return [head, ...rows].map((line) => `${JSON.stringify(inOrder(line))}\n`).join("");
}

const digest = (value: unknown): FixedInput => ({ digest: sha256(canonicalJson(value)), value });

/** The five fixed inputs, of one age for a record's head and of both for the manifest. */
function fixedInputs(
    { workflow, inputs }: Comparison,
    commitDate: unknown,
    project: unknown,
): FixedInputs {
    const { context_window_tokens, ...budgets } = inputs.budget;
    return {
        time: digest({ commit_date: commitDate, ...inputs.time }),
        permissions: digest({
            workspace: "a directory of the arm's own, which holds the project's files",
            principal: "the user that runs the driver",
            ...inputs.permissions,
        }),
        evidence: digest({ workflow: sha256(JSON.stringify(workflow)), project }),
        model: digest({ harness: inputs.model, product: inputs.model }),
        budget: {
            task_budgets: { ...budgets, hard_deadline_ms: inputs.time.task_deadline_ms },
            context_window_tokens,
        },
    };
}

/** How long the product may take over the work that a turn left it: a working value. */
const SETTLE_MS = 180_000;

/** An arm with what its gateways have recorded since the turn began. */
interface LivingArm {
    arm: Arm;
    calls: CallRecord[];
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
    const { completed, failed, pending } = await ask(arm, "memory.capture.status");
    return { done: Number(completed) + Number(failed), pending: Number(pending) };
}

/**
 * Waits until the work that a turn caused has ended: the calls at both gateways, the capture queue, which takes the
 * user's message of every turn while memory is on, and a summary under way.
 */
async function settled(arm: Arm, doneBefore: number): Promise<void> {
    await waitFor(
        "the end of the work that a turn left",
        async () => {
            if (arm.main.inFlight + arm.closure.inFlight > 0) return undefined;
            if (!runsEidnara(arm.spec)) return true;
            const { done, pending } = await captured(arm);
            const queued = arm.spec.memory === "eidnara_off" || done > doneBefore;
            if (pending !== 0 || !queued) return undefined;
            const { history_summarizer } = await ask(arm, "session.status");
            const { run_alive } = history_summarizer as { run_alive: boolean };
            return run_alive ? undefined : true;
        },
        SETTLE_MS,
        () => arm.host?.hostLog().slice(-6_000) ?? "",
    );
}

/** Lives one turn, with the wait for what it caused behind it and outside its time. */
async function live({ arm, calls }: LivingArm, key: string, turn: Turn, deadlineMs: number) {
    const doneBefore = arm.spec.memory === "eidnara" ? (await captured(arm)).done : 0;
    calls.length = 0;
    arm.setTurn({ key, turn, probe: null, deadlineAt: Date.now() + deadlineMs });
    const result = await arm.prompt(turn.user, deadlineMs);
    if (result.error === "timeout") arm.main.abandonCalls();
    arm.assertAlive(key, result.error);
    await settled(arm, doneBefore);
    return result;
}

function keyedState(arm: Arm): { rows: KeyedRow[]; answered: { rows: string[] }[] } {
    arm.saveCallLog();
    const lines = arm.keyedLog().toString("utf8").split("\n").filter(Boolean);
    return {
        rows: lines.map((line) => JSON.parse(line)),
        answered: readJsonl(join(arm.ctx.resultsDir, "keyed-calls.jsonl")),
    };
}

/** What stood at the stages ahead of the model under the turn `key`, whose keyed calls are those behind `before`. */
async function memoryStages(
    arm: Arm,
    key: string,
    before: number,
): Promise<Pick<RecordRow["stages"], "capture" | "retrieval" | "selection">> {
    const { spec, main } = arm;
    if (runsEidnara(spec)) {
        const { host, identity } = daemonOf(arm);
        const stored = await storedStatements(host, identity);
        const request = converseRequest(main.mainRequest(key) ?? {});
        return {
            capture: { text: [...stored.keys()].join("\n") },
            retrieval: { unseen: "no surface returns the candidates of a pass" },
            selection: { text: memoryBlock({ request }) },
        };
    }
    if (spec.memory !== "keyed") {
        return { capture: { text: "" }, retrieval: { text: "" }, selection: { text: "" } };
    }
    const { rows, answered } = keyedState(arm);
    const texts = new Map(rows.map((row) => [row.id, rowText(row)]));
    const returned = answered.slice(before).flatMap((call) => call.rows);
    const tools = [keyedToolName(spec.harness, "lookup"), keyedToolName(spec.harness, "search")];
    const exchanges = main.mainTurn(key)?.exchanges ?? [];
    const selected = exchanges.filter(({ name }) => tools.includes(name));
    return {
        capture: { text: [...texts.values()].join("\n") },
        retrieval: { text: returned.map((id) => texts.get(id) ?? "").join("\n") },
        selection: { text: selected.map(({ output }) => output).join("\n") },
    };
}

function modelCall({ role, caller, status, ms, ...call }: CallRecord): ModelCall {
    // The gateway records a zero where a call ended ahead of its usage.
    const figure = (tokens: number) => (status === 200 ? tokens : null);
    const isProduct = role === "closure" || PRODUCT_CALLERS.includes(caller);
    return {
        owner: isProduct ? "product" : "harness",
        tokens_in: figure(call.inputTokens),
        cache_read: figure(call.cacheReadTokens),
        cache_write: figure(call.cacheWriteTokens),
        tokens_out: figure(call.outputTokens),
        elapsed_ms: Math.round(ms),
    };
}

function upkeepOf(arm: Arm, modelCalls: readonly ModelCall[]): RecordRow["upkeep"] {
    if (arm.spec.memory === "none") return "none";
    if (arm.spec.memory === "keyed") return { log: { bytes: arm.diskBytes().keyedLog } };
    const processor = procStats(arm.hostPid());
    if (processor === null) throw new Error("the daemon's processor time cannot be read");
    return {
        index: {
            store: arm.storeBytes(),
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
    const before = spec.memory === "keyed" ? keyedState(arm).answered.length : 0;
    const turn: Turn = {
        index: at.turn,
        kind: "probe",
        user: task.prompt,
        steps: [],
        factIds: [],
    };
    const { answer, error, ms } = await live(living, at.id, turn, time.task_deadline_ms);
    const lived = main.mainTurn(at.id);
    const absent = (permissions.tools[spec.memory] ?? []).filter(
        (tool) => lived && !lived.offered.includes(tool),
    );
    if (absent.length > 0) throw new Error(`turn ${at.id} offered no ${absent.join(", ")}`);
    const stages = await memoryStages(arm, at.id, before);
    arm.logTurn({ ...at, user: task.prompt, answer });
    const isAnswered = error === undefined && answer !== "";
    const isCensored = error === "timeout";
    const request = main.mainRequest(at.id);
    const modelCalls = calls.map(modelCall);
    return {
        task: task.id,
        prompt_digest: sha256(task.prompt),
        answer: isAnswered ? answer : null,
        censored: isCensored ? "hard_deadline_ms" : null,
        elapsed_ms: isCensored ? time.task_deadline_ms : Math.round(ms),
        model_calls: modelCalls,
        tool_calls: (lived?.exchanges ?? []).map(({ name, input }) => ({
            name,
            key: sha256(canonicalJson([name, input])),
        })),
        stages: {
            ...stages,
            model_input: request
                ? { text: requestText(request) }
                : { unseen: "no request of the agent came" },
            final_action: isAnswered
                ? { text: answer }
                : { unseen: isCensored ? "stopped at the deadline" : "no answer came" },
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
}

/** What one arm of a run did, beside its record. */
export interface ArmReport {
    age: Age;
    means: Means;
    /** How many tasks got no answer. */
    unanswered: number;
    /** Whether the product held a memory behind the last task, or null where the means stores none. */
    stored: boolean | null;
    /** The state of the daemon's fused search route, or null where it reported none. */
    searchAdmission: unknown;
    /** For each call of the product's search in a task, whether a result came from the fused route. */
    fusedSearches: boolean[];
    workTurns: WorkTurn[];
}

function historyTurn(
    index: number,
    { user, steps }: Exclude<WorkflowTurn, { task: string }>,
): Turn {
    return {
        index,
        kind: "filler",
        user,
        steps: steps.map((step) =>
            "text" in step ? { kind: "text", ...step } : { kind: "tool", ...step },
        ),
        factIds: [],
    };
}

/** Lives the sessions of the arm's project and returns a row for each task it asks. */
async function livedSessions(
    living: LivingArm,
    { workflow, inputs }: Comparison,
    report: ArmReport,
): Promise<RecordRow[]> {
    const { arm, calls } = living;
    const { time } = inputs;
    const rows: RecordRow[] = [];
    for (const [session, turns] of workflow.projects[report.age].sessions.entries()) {
        await arm.openSession(session);
        for (const [index, turn] of turns.entries()) {
            const id = `${session}:${index}`;
            if ("task" in turn) {
                const task = workflow.tasks.find((task) => task.id === turn.task);
                if (!task) throw new Error(`the workflow holds no task ${turn.task}`);
                const row = await taskRow(living, { id, session, turn: index }, task, inputs);
                rows.push(row);
                const searches = arm.main.mainTurn(id)?.exchanges ?? [];
                for (const { name, output } of searches) {
                    if (name === "eidnara_search")
                        report.fusedSearches.push(output.includes("match=fused"));
                }
            } else {
                const scripted = historyTurn(index, turn);
                const { answer, error } = await live(
                    living,
                    id,
                    scripted,
                    time.history_deadline_ms,
                );
                // A turn that was not lived as written leaves another history than the workflow states.
                if (error !== undefined) throw new Error(`history turn ${id} ended in ${error}`);
                if (arm.main.scriptMismatches > 0) throw new Error(`turn ${id} left its script`);
                arm.logTurn({ id, session, turn: index, user: turn.user, answer });
                const sent = calls.filter(({ caller }) => caller === "main_scripted");
                const sum = (of: "requestBytes" | "estimatedInputTokens") =>
                    sent.reduce((total, call) => total + call[of], 0);
                report.workTurns.push({
                    turn: id,
                    requests: sent.length,
                    requestBytes: sum("requestBytes"),
                    estimatedInputTokens: sum("estimatedInputTokens"),
                });
            }
            await Bun.sleep(time.pace_ms);
        }
        if (runsEidnara(arm.spec)) {
            report.searchAdmission = (await ask(arm, "session.status")).search_admission ?? null;
        }
        arm.setTurn(null);
        await arm.closeSession();
        await Bun.sleep(time.session_gap_ms);
    }
    return rows;
}

/** The standing arm of a means. Its gateways forward the daemon's calls as they come. */
function armOf({ harness }: Comparison, memory: Means, name: string): ArmSpec {
    return { name, harness: harness.driver, memory, stripClosureTemperature: false };
}

/** Lives one means on the project of one age, writes its record once the arm has stopped, and says what it did. */
async function runArm(comparison: Comparison, age: Age, means: Means): Promise<ArmReport> {
    const { workflow, harness, inputs, dir } = comparison;
    const { sandbox } = inputs.permissions;
    const project = workflow.projects[age];
    const name = `${age}-${means}`;
    const root = armRoot(join(dir, "arms"), name);
    const workdir = join(root, "work");
    mkdirSync(workdir);
    writeRepo(project, workdir);
    initRepo(workdir, project.commit_date);
    const calls: CallRecord[] = [];
    const arm = makeArm(armOf(comparison, means, name), {
        root,
        resultsDir: armRoot(join(dir, "results"), name),
        workdir,
        sandboxDir: sandbox === "on" ? dir : "",
        model: {
            id: inputs.model.identifier,
            contextTokens: inputs.budget.context_window_tokens,
            outputTokens: inputs.model.output_tokens,
        },
        enforceWindow: true,
        onCall: (call) => calls.push(call),
        fixtureBin: comparison.fixtureBin,
        upstream: comparison.upstream,
    });
    const report: ArmReport = {
        age,
        means,
        unanswered: 0,
        stored: null,
        searchAdmission: null,
        fusedSearches: [],
        workTurns: [],
    };
    let rows: RecordRow[];
    try {
        await arm.start();
        rows = await livedSessions({ arm, calls }, comparison, report);
    } catch (error) {
        await arm.stop().catch(() => undefined);
        throw new Error(`the arm ${name}: ${error}`, { cause: error });
    }
    await arm.stop();
    report.unanswered = rows.filter((row) => row.answer === null).length;
    if (means === "eidnara") {
        const capture = rows.at(-1)?.stages.capture;
        report.stored = capture !== undefined && "text" in capture && capture.text !== "";
    }
    const fixed = fixedInputs(comparison, project.commit_date, digestsOf(workflow).projects[age]);
    const head: RecordHead = {
        schema: "eval-compare-record/v1",
        harness: harness.name,
        means,
        workflow: workflow.id,
        age,
        fixed,
        tasks: rows.length,
    };
    writeFileSync(join(dir, "records", `${name}.jsonl`), recordText(head, rows));
    return report;
}

/**
 * Lives the workflow once for each age and means, one arm after another. It leaves `records/`, which holds the manifest
 * and a record an arm, and `work.json` beside it, which holds the reports that it returns. It throws ahead of the first
 * arm where the model answers nothing, and at the first arm that does not live its sessions.
 */
export async function compare(comparison: Comparison): Promise<ArmReport[]> {
    const { workflow, harness, means, inputs, upstream, fixtureBin, dir } = comparison;
    claimRunDir(dir);
    if (inputs.permissions.sandbox === "on") {
        const specs = means.map((kind) => armOf(comparison, kind, kind));
        assertRunRootMaskable(realpathSync(dir), sharedKeep(specs));
    }
    const messages = [{ role: "user" as const, content: [{ text: "Answer with one word." }] }];
    await upstream(new ConverseStreamCommand({ modelId: inputs.model.identifier, messages }), {
        abortSignal: AbortSignal.timeout(inputs.time.task_deadline_ms),
    });
    const ages: Age[] = ["fresh", "aged"];
    const { fresh, aged } = workflow.projects;
    const dates = { fresh: fresh.commit_date, aged: aged.commit_date };
    const manifest = {
        schema: "eval-compare-manifest/v1",
        build: {
            kind: "present",
            sha256: createHash("sha256").update(readFileSync(fixtureBin)).digest("hex"),
        },
        fixed: inOrder(fixedInputs(comparison, dates, digestsOf(workflow).projects)),
        harnesses: [{ name: harness.name, version: harness.version }],
        workflows: [{ id: workflow.id, outcome: workflow.outcome }],
        asked: ages.map((age) => ({ harness: harness.name, workflow: workflow.id, age, means })),
    };
    mkdirSync(join(dir, "records"));
    writeFileSync(join(dir, "records", "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
    const reports: ArmReport[] = [];
    for (const age of ages) {
        for (const kind of means) reports.push(await runArm(comparison, age, kind));
    }
    writeFileSync(join(dir, "work.json"), `${JSON.stringify(reports, null, 2)}\n`);
    return reports;
}
