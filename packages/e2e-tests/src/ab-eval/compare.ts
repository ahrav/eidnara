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
import { type Arm, type ArmSpec, armRoot, makeArm } from "./arms";
import {
    type CallRecord,
    converseRequest,
    PRODUCT_CALLERS,
    requestText,
    type Upstream,
} from "./gateway";
import { type KeyedRow, rowText } from "./keyed-log";
import { procStats } from "./procs";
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
        /** The tools that each means offers beside the harness's own. An arm that offers others ends the run. */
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
    /** The daemon's test fixture. The driver asks its control channel whether a run of the daemon is under way. */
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

/** The text of a record file: its head and then a line a task, in the order in which they were lived. */
export function recordText(head: RecordHead, rows: readonly RecordRow[]): string {
    return [head, ...rows].map((line) => `${JSON.stringify(inOrder(line))}\n`).join("");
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
    const status = await ask(arm, "memory.capture.status");
    if (status.state !== "available") {
        throw new Error(`the capture queue was not read: ${JSON.stringify(status)}`);
    }
    const { completed, failed, pending } = status;
    return { done: Number(completed) + Number(failed), pending: Number(pending) };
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
 * A run of the daemon can start just behind the capture queue's end, so two looks in a row have to find nothing.
 */
async function settled(arm: Arm, awaited: number): Promise<void> {
    let quiet = 0;
    await waitFor(
        "the end of the work that a turn left",
        async () => {
            const isOpen = arm.main.inFlight + arm.closure.inFlight > 0;
            if (!runsEidnara(arm.spec)) return isOpen ? undefined : true;
            quiet = !isOpen && (await isIdle(arm, awaited)) ? quiet + 1 : 0;
            return quiet >= 2 ? true : undefined;
        },
        SETTLE_MS,
        () => arm.host?.hostLog().slice(-6_000) ?? "",
    );
}

/** Lives one turn, with the wait for what it caused behind it and outside its time. */
async function live({ arm, calls }: LivingArm, key: string, turn: Turn, deadlineMs: number) {
    // While memory is on, the capture queue takes the user's message of every turn.
    const awaited = arm.spec.memory === "eidnara" ? (await captured(arm)).done + 1 : 0;
    calls.length = 0;
    arm.setTurn({ key, turn, probe: null, deadlineAt: Date.now() + deadlineMs });
    const result = await arm.prompt(turn.user, deadlineMs);
    if (result.error === "timeout") arm.main.abandonCalls();
    arm.assertAlive(key, result.error);
    await settled(arm, awaited);
    return result;
}

const linesOf = (log: Buffer) => log.toString("utf8").split("\n").filter(Boolean);

const NO_REQUEST = { unseen: "no request of the agent came" };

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
        return {
            capture: { text: [...stored.keys()].join("\n") },
            retrieval: { unseen: "no surface returns the candidates of a pass" },
            selection: body
                ? { text: memoryBlock({ request: converseRequest(body) }) }
                : NO_REQUEST,
        };
    }
    if (spec.memory !== "keyed") {
        return { capture: { text: "" }, retrieval: { text: "" }, selection: { text: "" } };
    }
    const rows = linesOf(arm.keyedLog()).map((line): KeyedRow => JSON.parse(line));
    const texts = new Map(rows.map((row) => [row.id, rowText(row)]));
    const answered = linesOf(arm.keyedCalls()).slice(before);
    const returned = answered.flatMap((line): string[] => JSON.parse(line).rows);
    const exchanges = main.mainTurn(key)?.exchanges ?? [];
    const selected = exchanges.filter(({ name }) => arm.keyedTools().includes(name));
    return {
        capture: { text: [...texts.values()].join("\n") },
        retrieval: { text: returned.map((id) => texts.get(id) ?? "").join("\n") },
        selection: body ? { text: selected.map(({ output }) => output).join("\n") } : NO_REQUEST,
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
    if (arm.spec.memory === "keyed") return { log: { bytes: arm.keyedLog().length } };
    const processor = procStats(arm.hostPid());
    if (processor === null) throw new Error("the daemon's processor time cannot be read");
    const store = arm.storeBytes();
    if (store.file === 0) throw new Error("the daemon's stores cannot be found");
    return {
        index: {
            store,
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
    const { answer, error, ms } = await live(living, at.id, turn, time.task_deadline_ms);
    const offered = main
        .mainTurn(at.id)
        ?.offered.filter((tool) => tool.startsWith("eidnara_") || arm.keyedTools().includes(tool));
    const stated = permissions.tools[spec.memory];
    if (offered && offered.sort().join() !== [...stated].sort().join()) {
        throw new Error(`turn ${at.id} offered ${offered} and the inputs state ${stated}`);
    }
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
        tool_calls: main.toolCalls
            .filter(({ turn }) => turn === at.id)
            .map(({ name, input }) => ({ name, key: sha256(canonicalJson([name, input])) })),
        stages: {
            ...stages,
            model_input: request ? { text: requestText(request) } : NO_REQUEST,
            final_action: isAnswered
                ? { text: answer }
                : { unseen: isCensored ? "stopped at the deadline" : (error ?? "no answer came") },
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
                rows.push(await taskRow(living, at, task, inputs));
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
    let lived: Awaited<ReturnType<typeof livedSessions>>;
    try {
        await arm.start();
        lived = await livedSessions({ arm, calls }, comparison, age);
    } catch (error) {
        await arm.stop().catch(() => undefined);
        throw new Error(`the arm ${name}: ${error}`, { cause: error });
    }
    await arm.stop();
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
    writeFileSync(join(dir, "records", `${name}.jsonl`), recordText(head, rows));
    const last = rows.at(-1)?.stages.capture ?? { text: "" };
    return {
        age,
        means,
        unanswered: rows.filter((row) => row.answer === null).length,
        stored: means === "eidnara" ? "text" in last && last.text !== "" : null,
        ...told,
    };
}

/** Ends the run where the model does not answer a first call to its end. */
async function checkModel({ inputs, upstream }: Comparison): Promise<void> {
    const messages = [{ role: "user" as const, content: [{ text: "Answer with one word." }] }];
    const command = new ConverseStreamCommand({ modelId: inputs.model.identifier, messages });
    const abortSignal = AbortSignal.timeout(inputs.time.task_deadline_ms);
    const { stream } = (await upstream(command, { abortSignal })) as {
        stream: AsyncIterable<Record<string, unknown>>;
    };
    for await (const event of stream) if (event.messageStop) return;
    throw new Error(`the model ${inputs.model.identifier} does not answer`);
}

/**
 * Lives the workflow once for each age and means, one arm after another. It leaves `records/`, which holds the manifest
 * and a record an arm, and `work.json` beside it, which holds the reports of the arms that have ended. It returns the
 * reports. It throws ahead of the first arm where the model does not answer, and at the first arm that does not live
 * its sessions.
 */
export async function compare(comparison: Comparison): Promise<ArmReport[]> {
    const { workflow, harness, means, inputs, fixtureBin, dir } = comparison;
    await checkModel(comparison);
    claimRunDir(dir);
    if (inputs.permissions.sandbox === "on") {
        const specs = means.map((kind) => armOf(comparison, kind, kind));
        assertRunRootMaskable(realpathSync(dir), sharedKeep(specs));
    }
    const ages: Age[] = ["fresh", "aged"];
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
    mkdirSync(join(dir, "records"));
    writeFileSync(join(dir, "records", "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
    const reports: ArmReport[] = [];
    for (const age of ages) {
        for (const kind of means) {
            reports.push(await runArm(comparison, age, kind));
            writeFileSync(join(dir, "work.json"), `${JSON.stringify(reports, null, 2)}\n`);
        }
    }
    return reports;
}
