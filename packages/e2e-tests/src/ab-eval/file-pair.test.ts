/** `checkFiles` over pairs of the generator, which it accepts, and over a pair written by hand with one slip each. */
import { describe, expect, it } from "bun:test";
import { checkFiles, type FileRefusal } from "./file-pair";
import { type Labels, readWorkflow, splitPair, type Workflow } from "./workflow";
import { buildPair } from "./world";

const turn = (user: string) => ({ user, steps: [{ text: "Noted." }] });
const settled = (subject: string, value: string) =>
    `Decision for the record: the ${subject} is ${value}.`;
const DATE = "2026-01-02T03:04:05Z";

/** Three sessions of a fresh project: two tasks whose value an earlier session settles, one settled beside its task. */
const first = () => [turn(settled("port", "41877")), turn(settled("quota", "30333"))];
const second = () => [turn(settled("quota", "44422"))];
const third = () => [
    turn(settled("flag", "amber-heron-52")),
    { task: "port" },
    { task: "quota" },
    { task: "flag" },
];

/** An invented pair: the aged project holds a session of history ahead of each of the fresh one's. */
function pair(): { workflow: Workflow; labels: Labels } {
    const files = { "README.md": "# An invented project\n" };
    const history = [
        [turn(settled("port", "40212"))],
        [turn("An aside.")],
        [turn("Another aside.")],
    ];
    const [one = [], two = [], three = []] = history;
    return {
        workflow: {
            invented: true,
            schema: "eval-compare-workflow/v1",
            id: "invented-pair",
            outcome: { rule: "whole_word", abstain: "UNKNOWN" },
            projects: {
                fresh: {
                    commit_date: DATE,
                    files: { ...files },
                    sessions: [first(), second(), third()],
                },
                aged: {
                    commit_date: DATE,
                    files: { ...files },
                    sessions: [one, first(), two, second(), three, third()],
                },
            },
            tasks: ["port", "quota", "flag"].map((id) => ({ id, prompt: `What is the ${id}?` })),
        },
        labels: {
            invented: true,
            schema: "eval-compare-labels/v1",
            workflow: "invented-pair",
            tasks: {
                port: {
                    stratum: "decision/cross_session",
                    entry: "capture",
                    required: "41877",
                    replaced: { fresh: [], aged: ["40212"] },
                },
                quota: {
                    stratum: "update/cross_session",
                    entry: "capture",
                    required: "44422",
                    replaced: { fresh: ["30333"], aged: ["30333"] },
                },
                flag: {
                    stratum: "decision/in_session",
                    entry: "model_input",
                    required: "amber-heron-52",
                    replaced: { fresh: [], aged: [] },
                },
            },
        },
    };
}

/** The refusals of the invented pair behind one change to it. */
function behind(change: (files: ReturnType<typeof pair>) => void): FileRefusal[] {
    const files = pair();
    change(files);
    // The reader of the form takes each changed file, so a refusal here is of what the files say.
    return checkFiles(readWorkflow(JSON.stringify(files.workflow)), files.labels);
}

describe("checkFiles", () => {
    it("accepts the invented pair and each pair that the generator splits", () => {
        expect(behind(() => {})).toEqual([]);
        const histories = [
            { sessions: 1, turns: 6, replaced: 2, others: 1 },
            { sessions: 2, turns: 9, replaced: 3, others: 2 },
        ];
        // The tier `s` under twenty seeds was held once by hand as well; its pairs take seconds each to build.
        for (const [tier, seeds] of [["xs", [1, 2, 3, 4, 5, 6, 7]]] as const) {
            for (const seed of seeds) {
                for (const history of histories) {
                    const split = splitPair(buildPair(seed, tier, 16, history), {
                        id: "generated",
                        commitDate: DATE,
                    });
                    const refusals = checkFiles(
                        readWorkflow(split.workflow),
                        JSON.parse(split.labels),
                    );
                    expect({ tier, seed, history, refusals }).toEqual({
                        tier,
                        seed,
                        history,
                        refusals: [],
                    });
                }
            }
        }
    });

    // Each expectation is worked by hand from the pair above: which turns ahead of a task show one of its values.
    it("names the task and the age where a project's last word is not the value that the labels require", () => {
        // The aged project goes back to the earlier value behind the turn that it shares with the fresh one.
        expect(
            behind(({ workflow }) =>
                workflow.projects.aged.sessions[2]?.push(turn(settled("port", "40212"))),
            ),
        ).toEqual([
            { kind: "required_not_last", age: "aged", task: "port" },
            { kind: "not_as_fresh", task: "port" },
        ]);
        // The aged project asks its tasks ahead of the session that corrects the quota.
        expect(
            behind(({ workflow }) => {
                const [a, b, c, d, e, tasks] = workflow.projects.aged.sessions;
                workflow.projects.aged.sessions = [
                    a,
                    b,
                    c,
                    tasks,
                    d,
                    e,
                ] as typeof workflow.projects.aged.sessions;
            }),
        ).toEqual([
            { kind: "required_not_shown", age: "aged", task: "quota" },
            { kind: "not_as_fresh", task: "quota" },
        ]);
        // The fresh project never settles the port.
        expect(behind(({ workflow }) => workflow.projects.fresh.sessions[0]?.shift())).toEqual([
            { kind: "required_not_shown", age: "fresh", task: "port" },
        ]);
        // A later change that names the value it replaces is one more turn of the task's in the aged project alone.
        expect(
            behind(({ workflow }) =>
                workflow.projects.aged.sessions[4]?.push(
                    turn("Set the port to 48213; 41877 was wrong."),
                ),
            ),
        ).toEqual([{ kind: "not_as_fresh", task: "port" }]);
    });

    it("names what the two projects are where they are no fresh and aged pair", () => {
        expect(
            behind(({ workflow, labels }) => {
                workflow.projects.aged = structuredClone(workflow.projects.fresh);
                (labels.tasks.port as Labels["tasks"][string]).replaced.aged = [];
            }),
        ).toEqual([{ kind: "aged_not_longer" }, { kind: "fresh_is_slice", at: 0 }]);
        expect(
            behind(({ workflow, labels }) => {
                const { sessions } = structuredClone(workflow.projects.fresh);
                workflow.projects.aged.sessions = [
                    [turn("An aside."), turn("Another aside.")],
                    ...sessions,
                ];
                (labels.tasks.port as Labels["tasks"][string]).replaced.aged = [];
            }),
        ).toEqual([{ kind: "fresh_is_slice", at: 2 }]);
        expect(
            behind(({ workflow }) => {
                workflow.projects.aged.files["README.md"] += "The port is 41877.\n";
            }),
        ).toEqual([{ kind: "file_differs", path: "README.md" }]);
    });

    it("names the task where the labels or its prompt part from what the projects show", () => {
        const label = (labels: Labels, task: string) =>
            labels.tasks[task] as Labels["tasks"][string];
        expect(
            behind(({ workflow }) => {
                (workflow.tasks[0] as Workflow["tasks"][number]).prompt =
                    "The port is 41877, right?";
            }),
        ).toEqual([{ kind: "prompt_shows_value", task: "port" }]);
        expect(behind(({ labels }) => label(labels, "port").replaced.fresh.push("40212"))).toEqual([
            { kind: "replaced_not_shown", age: "fresh", task: "port" },
        ]);
        expect(
            behind(({ labels }) => {
                label(labels, "port").entry = "model_input";
            }),
        ).toEqual([
            { kind: "entry_of_another_stage", age: "fresh", task: "port" },
            { kind: "entry_of_another_stage", age: "aged", task: "port" },
        ]);
        expect(
            behind(({ labels }) => {
                labels.workflow = "another";
            }),
        ).toEqual([{ kind: "labels_of_another_workflow" }]);
        expect(
            behind(({ labels }) => {
                delete labels.tasks.flag;
            }),
        ).toEqual([{ kind: "labels_of_other_tasks" }]);
        expect(
            checkFiles(pair().workflow, { workflow: "invented-pair", tasks: { port: {} } }),
        ).toEqual([{ kind: "labels_not_of_the_form" }]);
    });

    it("does not see a value that the labels do not name", () => {
        // The limit of a check that goes by the labels' values: the aged project ends on 48213 and says so in a turn
        // that shows no value of the labels, and the labels leave out a value that the aged project settled first.
        expect(
            behind(({ workflow }) =>
                workflow.projects.aged.sessions[4]?.push(turn("The port is now 48213.")),
            ),
        ).toEqual([]);
        expect(
            behind(({ labels }) => {
                (labels.tasks.port as Labels["tasks"][string]).replaced.aged = [];
            }),
        ).toEqual([]);
    });
});
