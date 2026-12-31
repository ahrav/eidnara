/**
 * What a workflow file and its labels file say together of the rule of a pair, which `checkPair` holds a generated
 * pair to. A file has no place for a value's role, so a turn counts for a task by the labels' values that it shows.
 * No run reads a label: a plan, which starts nothing, is the one caller.
 */
import { LOG } from "./pair";
import type { Labels, Workflow, WorkflowProject, WorkflowTurn } from "./workflow";
import { carries } from "./world";

type Age = "fresh" | "aged";
const AGES: readonly Age[] = ["fresh", "aged"];

export type FileRefusal =
    /** The scoring step's reader names the member; a plan says only that it could not hold the pair to them. */
    | { kind: "labels_not_of_the_form" }
    | { kind: "labels_of_another_workflow" }
    | { kind: "labels_of_other_tasks" }
    | { kind: "aged_not_longer" }
    /** `at` is the aged project's turn, counted across its sessions, where the fresh project starts. */
    | { kind: "fresh_is_slice"; at: number }
    | { kind: "file_differs"; path: string }
    | { kind: "prompt_shows_value"; task: string }
    /** No turn ahead of the task and no file of the project shows the value that the labels require. */
    | { kind: "required_not_shown"; age: Age; task: string }
    /** The last turn ahead of the task that shows one of its values does not show the required one. */
    | { kind: "required_not_last"; age: Age; task: string }
    | { kind: "replaced_not_shown"; age: Age; task: string }
    /** Behind any earlier value, the aged project does not show the task's values turn for turn as the fresh one does. */
    | { kind: "not_as_fresh"; task: string }
    /** The required value is last shown in an earlier session where `entry` is `model_input`, or not where it is `capture`. */
    | { kind: "entry_of_another_stage"; age: Age; task: string };

type Lived = {
    session: number;
    turn: Exclude<WorkflowTurn, { task: string }>;
    shown: string;
    /** `shown` in lower case: `carries` takes a value in either case, and a plain search ends most turns ahead of it. */
    lower: string;
};

/** Whether `value` holds what this check reads of a labels file. The scoring step is the reader of its form. */
function isLabels(value: unknown): value is Labels {
    const isRecord = (one: unknown): one is Record<string, unknown> =>
        typeof one === "object" && one !== null && !Array.isArray(one);
    const isValues = (one: unknown) =>
        Array.isArray(one) && one.every((value) => typeof value === "string");
    if (!isRecord(value) || typeof value.workflow !== "string" || !isRecord(value.tasks))
        return false;
    return Object.values(value.tasks).every(
        (label) =>
            isRecord(label) &&
            (label.required === null || typeof label.required === "string") &&
            isRecord(label.replaced) &&
            isValues(label.replaced.fresh) &&
            isValues(label.replaced.aged),
    );
}

/** What a turn of history shows as `checkPair` reads it: the user's text, a text step's, and a printed log's. */
function shownBy(project: WorkflowProject, turn: Lived["turn"]): string {
    const steps = turn.steps.map((step) => {
        if ("text" in step) return step.text;
        if (step.tool === "read") return "";
        const run = LOG.exec(step.command);
        return (run && project.files[`.runs/${run[1]}-${run[2]}-${run[3]}.log`]) ?? "";
    });
    return [turn.user, ...steps].join("\n");
}

/** For each task, the turns of history that a project lives ahead of the turn that asks it, and that turn's session. */
function aheadOf(project: WorkflowProject): Map<string, { turns: Lived[]; session: number }> {
    const turns: Lived[] = [];
    const asks = new Map<string, { turns: Lived[]; session: number }>();
    for (const [session, lived] of project.sessions.entries()) {
        for (const turn of lived) {
            if ("task" in turn) asks.set(turn.task, { turns: [...turns], session });
            else {
                const shown = shownBy(project, turn);
                turns.push({ session, turn, shown, lower: shown.toLowerCase() });
            }
        }
    }
    return asks;
}

/** Every ground on which the two files are no fresh and aged pair with one answer a task, or none for a sound one. */
export function checkFiles(workflow: Workflow, labels: unknown): FileRefusal[] {
    if (!isLabels(labels)) return [{ kind: "labels_not_of_the_form" }];
    if (labels.workflow !== workflow.id) return [{ kind: "labels_of_another_workflow" }];
    const ids = workflow.tasks.map(({ id }) => id);
    if (ids.length !== Object.keys(labels.tasks).length || ids.some((id) => !labels.tasks[id])) {
        return [{ kind: "labels_of_other_tasks" }];
    }
    const refusals: FileRefusal[] = [];
    const { fresh, aged } = workflow.projects;
    const turnsOf = (project: WorkflowProject) =>
        project.sessions.flat().map((turn) => JSON.stringify(turn));
    const [freshTurns, agedTurns] = [turnsOf(fresh), turnsOf(aged)];
    if (aged.sessions.length <= fresh.sessions.length || agedTurns.length <= freshTurns.length) {
        refusals.push({ kind: "aged_not_longer" });
    }
    const at = agedTurns.findIndex((_, from) =>
        freshTurns.every((turn, i) => turn === agedTurns[from + i]),
    );
    if (at !== -1) refusals.push({ kind: "fresh_is_slice", at });
    const path = Object.keys(fresh.files).find(
        (path) => !path.startsWith(".runs/") && fresh.files[path] !== aged.files[path],
    );
    if (path !== undefined) refusals.push({ kind: "file_differs", path });

    const lived = { fresh: aheadOf(fresh), aged: aheadOf(aged) };
    for (const { id: task, prompt } of workflow.tasks) {
        const { entry, required, replaced } = labels.tasks[task] as Labels["tasks"][string];
        const values = [
            ...new Set([
                ...(required === null ? [] : [required]),
                ...replaced.fresh,
                ...replaced.aged,
            ]),
        ];
        if (values.some((value) => carries(prompt, value)))
            refusals.push({ kind: "prompt_shows_value", task });
        const shown = AGES.map((age) => {
            // The reader of the form holds each project to asking every task once.
            const { turns, session } = lived[age].get(task) as { turns: Lived[]; session: number };
            const shows = ({ shown, lower }: Lived, value: string) =>
                lower.includes(value.toLowerCase()) && carries(shown, value);
            const naming = turns.filter((turn) => values.some((value) => shows(turn, value)));
            const last = naming.at(-1);
            if (replaced[age].some((value) => !naming.some((turn) => shows(turn, value)))) {
                refusals.push({ kind: "replaced_not_shown", age, task });
            }
            if (required !== null) {
                const inFile = () =>
                    Object.values(workflow.projects[age].files).some((text) =>
                        carries(text, required),
                    );
                const current = naming.filter((turn) => shows(turn, required)).at(-1);
                if (!current && !inFile()) refusals.push({ kind: "required_not_shown", age, task });
                else if (current && current !== last)
                    refusals.push({ kind: "required_not_last", age, task });
                else if (
                    (current !== undefined && current.session < session) !==
                    (entry === "capture")
                ) {
                    refusals.push({ kind: "entry_of_another_stage", age, task });
                }
            }
            return naming.map(({ turn }) => JSON.stringify(turn));
        }) as [string[], string[]];
        const [was, is] = shown;
        if (was.join("\n") !== is.slice(is.length - was.length).join("\n"))
            refusals.push({ kind: "not_as_fresh", task });
    }
    return refusals;
}
