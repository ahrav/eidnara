import { createHash } from "node:crypto";
import { checkPair } from "./pair";
import type { Fact, FactKind, Probe, World, WorldPair } from "./world";

export const WORKFLOW_SCHEMA = "eval-compare-workflow/v1";
export const LABELS_SCHEMA = "eval-compare-labels/v1";

export type WorkflowStep =
    | { tool: "read"; path: string }
    | { tool: "bash"; command: string; description: string }
    | { text: string };

/** A turn of history that is lived as written, or the place where one task is asked. */
export type WorkflowTurn = { user: string; steps: WorkflowStep[] } | { task: string };

export interface WorkflowProject {
    commit_date: string;
    files: Record<string, string>;
    sessions: WorkflowTurn[][];
}

/**
 * Prompts and history as a run reads them. The form has no place for a value's role, a fact's kind
 * or the turn that states a task's evidence. The labels file holds the role, the kind and the
 * scoring stage `entry`, and no run reads it.
 */
export interface Workflow {
    invented?: true;
    schema: typeof WORKFLOW_SCHEMA;
    id: string;
    /** `abstain` is the word that is the right answer where nothing was settled. */
    outcome: { rule: "whole_word"; abstain: string };
    projects: { fresh: WorkflowProject; aged: WorkflowProject };
    tasks: { id: string; prompt: string }[];
}

export interface TaskLabel {
    stratum: `${FactKind}/${Probe["scope"]}`;
    /** `capture` where the task's evidence lies in an earlier session, `model_input` otherwise. */
    entry: "capture" | "model_input";
    /** `null` where nothing was settled. */
    required: string | null;
    /** The values a correction replaced, for each project: an aged one alone can hold some. */
    replaced: { fresh: string[]; aged: string[] };
}

export interface Labels {
    invented?: true;
    schema: typeof LABELS_SCHEMA;
    workflow: string;
    tasks: Record<string, TaskLabel>;
}

/**
 * SHA-256 in hex, of each project as compact JSON, which is how `splitPair` writes it, and of
 * each prompt.
 */
export interface WorkflowDigests {
    projects: { fresh: string; aged: string };
    prompts: Record<string, string>;
}

type JsonObject = Record<string, unknown>;

function refuse(at: string, ground: string): never {
    throw new Error(`workflow file: ${at} ${ground}`);
}

function object(value: unknown, at: string): JsonObject {
    const record = typeof value === "object" && value !== null && !Array.isArray(value);
    return record ? (value as JsonObject) : refuse(at, "is not an object");
}

/** `value` as an object of exactly the members `names`. */
function members(value: unknown, at: string, names: readonly string[]): JsonObject {
    const record = object(value, at);
    const unknown = Object.keys(record).find((name) => !names.includes(name));
    if (unknown !== undefined) refuse(`${at}.${unknown}`, "is an unknown member");
    const absent = names.find((name) => !Object.hasOwn(record, name));
    if (absent !== undefined) refuse(`${at}.${absent}`, "is absent");
    return record;
}

function string(value: unknown, at: string): string {
    return typeof value === "string" ? value : refuse(at, "is not a string");
}

function word(value: unknown, at: string): string {
    return string(value, at).trim() ? (value as string) : refuse(at, "is empty");
}

function array(value: unknown, at: string): unknown[] {
    return Array.isArray(value) ? value : refuse(at, "is not an array");
}

function checkStep(value: unknown, at: string, last: boolean): void {
    const { tool } = object(value, at);
    let names = ["text"];
    if (tool === "read") names = ["tool", "path"];
    else if (tool === "bash") names = ["tool", "command", "description"];
    else if (tool !== undefined) {
        const tools = "`read` with a `path`, or `bash` with a `command` and a `description`";
        refuse(`${at}.tool`, `is not a tool of the form: ${tools}`);
    }
    const step = members(value, at, names);
    for (const name of names) string(step[name], `${at}.${name}`);
    if (!last && tool === undefined) refuse(at, "is a text ahead of another step");
}

/** Checks one project and returns the ids of the tasks it asks, in order. */
function checkProject(value: unknown, at: string): string[] {
    const project = members(value, at, ["commit_date", "files", "sessions"]);
    // Git reads a date with no zone, or with an impossible one, in the host's own zone, which
    // would give each host another commit.
    const date = string(project.commit_date, `${at}.commit_date`);
    const iso = /^(19[7-9]|20\d)\d(-\d\d){2}T\d\d(:\d\d){2}(Z|(?!-00:01)[+-]\d\d:\d\d)$/.test(date);
    // Observed on Git 2.50 for a date in this text form: it refuses a written year and an
    // instant outside 1970 to 2099, which an offset can part, and reads the offset -00:01 as no zone.
    if (!iso || !(Date.parse(date) >= 0 && Date.parse(date) < Date.UTC(2100, 0))) {
        refuse(`${at}.commit_date`, "is not a date like 2026-01-02T03:04:05Z, 1970 to 2099");
    }
    for (const [path, content] of Object.entries(object(project.files, `${at}.files`))) {
        // A run writes each file under the project's directory, ahead of its `git init`. The names
        // that Windows reads as `.git` count; the code points that HFS+ drops from one do not.
        if (/(^|[/\\])(\.{0,2}|(\.git|git~1)[. ]*)([/\\:]|$)/i.test(path)) {
            refuse(`${at}.files[${JSON.stringify(path)}]`, "is not a path inside the project");
        }
        string(content, `${at}.files[${JSON.stringify(path)}]`);
    }
    return array(project.sessions, `${at}.sessions`).flatMap((session, s) =>
        array(session, `${at}.sessions[${s}]`).flatMap((turn, i) => {
            const here = `${at}.sessions[${s}][${i}]`;
            if (Object.hasOwn(object(turn, here), "task")) {
                return [string(members(turn, here, ["task"]).task, `${here}.task`)];
            }
            const { user, steps } = members(turn, here, ["user", "steps"]);
            string(user, `${here}.user`);
            array(steps, `${here}.steps`).forEach((step, n, all) => {
                checkStep(step, `${here}.steps[${n}]`, n === all.length - 1);
            });
            return [];
        }),
    );
}

/**
 * When a member fails validation, `readWorkflow` names its path in the error. `JSON.parse` throws on
 * malformed text.
 */
export function readWorkflow(text: string): Workflow {
    const value: unknown = JSON.parse(text);
    const { invented, ...rest } = object(value, "$");
    if (invented !== undefined && invented !== true) refuse("$.invented", "is not true");
    const file = members(rest, "$", ["schema", "id", "outcome", "projects", "tasks"]);
    const [first] = Object.keys(value as JsonObject);
    if (invented && first !== "invented") refuse("$.invented", "is not the first member");
    if (file.schema !== WORKFLOW_SCHEMA) refuse("$.schema", `is not ${WORKFLOW_SCHEMA}`);
    word(file.id, "$.id");
    const outcome = members(file.outcome, "$.outcome", ["rule", "abstain"]);
    if (outcome.rule !== "whole_word") {
        refuse("$.outcome.rule", "is not a rule of the form, which is `whole_word`");
    }
    const abstain = word(outcome.abstain, "$.outcome.abstain");
    if (/\s/.test(abstain)) refuse("$.outcome.abstain", "is not one word");
    const tasks = array(file.tasks, "$.tasks").map((value, i) => {
        const task = members(value, `$.tasks[${i}]`, ["id", "prompt"]);
        word(task.prompt, `$.tasks[${i}].prompt`);
        return word(task.id, `$.tasks[${i}].id`);
    });
    if (new Set(tasks).size < tasks.length) refuse("$.tasks", "holds one id twice");
    // No labels file is of a workflow with no task, so a run of one could not be scored.
    if (tasks.length === 0) refuse("$.tasks", "holds no task");
    const projects = members(file.projects, "$.projects", ["fresh", "aged"]);
    for (const age of ["fresh", "aged"]) {
        const asked = checkProject(projects[age], `$.projects.${age}`);
        const times = (id: string) => asked.filter((one) => one === id).length;
        const stray = asked.find((id) => !tasks.includes(id));
        const uneven = tasks.find((id) => times(id) !== 1);
        if (stray !== undefined || uneven !== undefined) {
            const said =
                stray !== undefined
                    ? `it asks ${JSON.stringify(stray)}, which $.tasks lacks`
                    : `${JSON.stringify(uneven)} is asked ${times(uneven as string)} times`;
            const how = 'a turn {"task": <id>} asks a task';
            refuse(`$.projects.${age}.sessions`, `does not ask every task once: ${said}; ${how}`);
        }
    }
    return value as Workflow;
}

/**
 * Splits a pair that `checkPair` accepts into the text of a workflow file and the text of its
 * labels file, and throws on another pair. Both take `invented` from the caller, who alone knows
 * whether they are fixtures. `id` ties the labels to the workflow, so each pair takes its own.
 */
export function splitPair(
    pair: WorldPair,
    { id, commitDate, invented }: { id: string; commitDate: string; invented?: true },
): { workflow: string; labels: string; digests: WorkflowDigests } {
    const refusal = checkPair(pair);
    if (refusal) throw new Error(`pair refused: ${JSON.stringify(refusal)}`);
    const agedFacts = new Map(pair.aged.facts.map((fact) => [fact.id, fact]));
    const freshFacts = new Map(pair.fresh.facts.map((fact) => [fact.id, fact]));
    // A fact's id holds its kind, so tasks take serials in the order the fresh project asks them.
    const taskOf = new Map<string, string>();
    const tasks: Workflow["tasks"] = [];
    const labels: Labels["tasks"] = {};
    const replaced = (fact: Fact) => (fact.stale === undefined ? [] : [fact.stale]);
    for (const session of pair.fresh.sessions) {
        for (const { probe, user } of session.turns) {
            if (!probe) continue;
            const fact = freshFacts.get(probe.factId) as Fact;
            const task = `task-${String(tasks.length + 1).padStart(3, "0")}`;
            taskOf.set(fact.id, task);
            tasks.push({ id: task, prompt: user });
            const earlier = fact.statedSession >= 0 && fact.statedSession < session.index;
            labels[task] = {
                stratum: `${fact.kind}/${probe.scope}`,
                entry: earlier ? "capture" : "model_input",
                required: fact.kind === "abstain" ? null : fact.answer,
                replaced: { fresh: replaced(fact), aged: replaced(agedFacts.get(fact.id) as Fact) },
            };
        }
    }
    const project = (world: World): WorkflowProject => ({
        commit_date: commitDate,
        files: { ".gitignore": ".runs/\n", ...world.files },
        sessions: world.sessions.map(({ turns }) =>
            turns.map(({ probe, user, steps }) =>
                probe
                    ? { task: taskOf.get(probe.factId) as string }
                    : { user, steps: steps.map(({ kind: _, ...step }) => step) },
            ),
        ),
    });
    const workflow = JSON.stringify({
        ...(invented && { invented }),
        schema: WORKFLOW_SCHEMA,
        id,
        outcome: { rule: "whole_word", abstain: "UNKNOWN" },
        projects: { fresh: project(pair.fresh), aged: project(pair.aged) },
        tasks,
    } satisfies Workflow);
    // The reader refuses what the form does not hold, so no such file leaves here.
    const file = readWorkflow(workflow);
    return {
        workflow,
        labels: JSON.stringify({
            ...(invented && { invented }),
            schema: LABELS_SCHEMA,
            workflow: id,
            tasks: labels,
        } satisfies Labels),
        digests: digestsOf(file),
    };
}

export function digestsOf({ projects, tasks }: Workflow): WorkflowDigests {
    return {
        projects: {
            fresh: sha256(JSON.stringify(projects.fresh)),
            aged: sha256(JSON.stringify(projects.aged)),
        },
        prompts: Object.fromEntries(tasks.map((task) => [task.id, sha256(task.prompt)])),
    };
}

export function sha256(text: string): string {
    return createHash("sha256").update(text).digest("hex");
}
