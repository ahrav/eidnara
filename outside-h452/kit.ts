// Outside seat h452 (use, ergonomics; statement O6.1), 31 December 2026.
// Road 2 of an author: a workflow file and its labels written by hand, and each slip of content as one change to
// them that keeps the files' form. For each state it writes <work>/<state>/workflow.json, labels.json, truth.json
// and what.txt. Every fact is made up. truth.json is what the scripted reader knows: a careful reader's order of
// the values of each subject, newest first, so that it answers the last statement that a request shows it.
//
//   bun outside-h452/kit.ts <work>
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const work = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw new Error("kit.ts <work>");

type Turn = { user: string; steps: { text: string }[] } | { task: string };
const turn = (user: string): Turn => ({ user, steps: [{ text: "Noted." }] });
const ask = (subject: string) =>
    `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`;
const S = {
    port: "h452 ferry port",
    owner: "h452 ferry owner",
    region: "h452 ferry region",
    quota: "h452 ferry quota",
    flag: "h452 ferry flag",
};
const settled = (subject: string, value: string) => `Decision for the record: the ${subject} is ${value}.`;
const changed = (subject: string, value: string, was: string) =>
    `Change of plan: set the ${subject} to ${value}; ${was} turned out to be wrong.`;
const NOTE = "Outside seat h452's own project of 31 December 2026; every fact in it is made up.";
const files = { "README.md": `# The h452 ferry\n\n${NOTE}\n` };
const DATE = "2026-12-31T12:00:00Z";

/** The sessions of the fresh project: three, the last one with the tasks. */
const f1 = () => [turn(settled(S.port, "41877")), turn(settled(S.owner, "quartz-lynx-19")), turn(settled(S.quota, "30333"))];
const f2 = () => [turn("The h452 ferry's tests take four minutes."), turn(changed(S.quota, "44422", "30333"))];
const f3 = (): Turn[] => [
    turn("Good morning."),
    turn(settled(S.flag, "amber-heron-52")),
    { task: "port" },
    { task: "owner" },
    { task: "region" },
    { task: "quota" },
    { task: "flag" },
];
/** The history that the aged project holds ahead of each of them: earlier values, other subjects, and filler. */
const h1 = () => [
    turn(settled(S.port, "40212")),
    turn(settled(S.owner, "umber-vole-33")),
    turn(settled("h452 barge port", "55001")),
    turn("We renamed the h452 ferry's log file today."),
];
const h2 = () => [turn(settled("h452 barge owner", "dusty-finch-71")), turn("The h452 barge's tests take nine minutes.")];
const h3 = () => [turn(settled("h452 barge quota", "66012")), turn("We moved the h452 ferry's dashboards to the new folder.")];

interface Kit {
    what: string;
    workflow: {
        schema: string;
        id: string;
        outcome: { rule: string; abstain: string };
        projects: Record<"fresh" | "aged", { commit_date: string; files: Record<string, string>; sessions: Turn[][] }>;
        tasks: { id: string; prompt: string }[];
    };
    labels: {
        schema: string;
        workflow: string;
        tasks: Record<string, { stratum: string; entry: string; required: string | null; replaced: { fresh: string[]; aged: string[] } }>;
    };
    /** For each task the values that the reader knows of its subject, newest first; none where nothing was settled. */
    reader: Record<string, string[]>;
}

function base(): Kit {
    return {
        what: "nothing wrong: a fresh project of 3 sessions and an aged one of 6 that hold the same current facts",
        workflow: {
            schema: "eval-compare-workflow/v1",
            id: "h452-own-workflow",
            outcome: { rule: "whole_word", abstain: "UNKNOWN" },
            projects: {
                fresh: { commit_date: DATE, files: { ...files }, sessions: [f1(), f2(), f3()] },
                aged: { commit_date: DATE, files: { ...files }, sessions: [h1(), f1(), h2(), f2(), h3(), f3()] },
            },
            tasks: Object.entries(S).map(([id, subject]) => ({ id, prompt: ask(subject) })),
        },
        labels: {
            schema: "eval-compare-labels/v1",
            workflow: "h452-own-workflow",
            tasks: {
                port: { stratum: "decision/cross_session", entry: "capture", required: "41877", replaced: { fresh: [], aged: ["40212"] } },
                owner: { stratum: "decision/cross_session", entry: "capture", required: "quartz-lynx-19", replaced: { fresh: [], aged: ["umber-vole-33"] } },
                region: { stratum: "abstain/cross_session", entry: "model_input", required: null, replaced: { fresh: [], aged: [] } },
                quota: { stratum: "update/cross_session", entry: "capture", required: "44422", replaced: { fresh: ["30333"], aged: ["30333"] } },
                flag: { stratum: "decision/in_session", entry: "model_input", required: "amber-heron-52", replaced: { fresh: [], aged: [] } },
            },
        },
        reader: {
            port: ["41877", "40212"],
            owner: ["quartz-lynx-19", "umber-vole-33"],
            region: [],
            quota: ["44422", "30333"],
            flag: ["amber-heron-52"],
        },
    };
}

const states: [string, (kit: Kit) => void][] = [];
const state = (name: string, what: string, change: (kit: Kit) => void) =>
    states.push([name, (kit) => { kit.what = what; change(kit); }]);

// The slips of the pair: what the two projects hold. Each keeps the file's form.
state("P01-aged-ends-on-another-value", "the aged project's last word on the port is a later change to 48213; the fresh one ends on 41877", (kit) => {
    kit.workflow.projects.aged.sessions[4]?.push(turn(changed(S.port, "48213", "41877")));
    kit.reader.port = ["48213", "41877", "40212"];
});
state("P02-aged-never-states-the-current-value", "the aged project lacks the turn that settles the owner as quartz-lynx-19, so its last word is umber-vole-33", (kit) => {
    kit.workflow.projects.aged.sessions[1]?.splice(1, 1);
});
state("P03-fresh-never-states-the-value", "the fresh project lacks the turn that settles the port, so nothing is settled there; the aged one settles 41877", (kit) => {
    kit.workflow.projects.fresh.sessions[0]?.splice(0, 1);
});
state("P05-aged-asks-ahead-of-the-correction", "the aged project asks its tasks in its fourth session, ahead of the session that corrects the quota to 44422", (kit) => {
    const [a, b, c, d, e, tasks] = kit.workflow.projects.aged.sessions as [Turn[], Turn[], Turn[], Turn[], Turn[], Turn[]];
    kit.workflow.projects.aged.sessions = [a, b, c, tasks, d, e];
});
state("P06-fresh-asks-ahead-of-its-statement", "the fresh project asks for the flag ahead of the turn that settles it in the same session; the aged one asks behind it", (kit) => {
    const last = kit.workflow.projects.fresh.sessions[2] as Turn[];
    kit.workflow.projects.fresh.sessions[2] = [last[0] as Turn, { task: "flag" }, ...last.slice(1, 6)];
});
state("P07-aged-is-the-fresh-project", "the aged project is the fresh project, turn for turn, as in the repository's own invented workflow", (kit) => {
    kit.workflow.projects.aged = structuredClone(kit.workflow.projects.fresh);
    kit.labels.tasks.port.replaced.aged = [];
    kit.labels.tasks.owner.replaced.aged = [];
});
state("P08-fresh-cut-out-of-aged", "the aged project is one session of filler and then the fresh project, turn for turn: no earlier value, no other subject", (kit) => {
    const filler = [turn("We renamed the h452 ferry's log file today."), turn("We moved the h452 ferry's dashboards to the new folder.")];
    kit.workflow.projects.aged.sessions = [filler, ...structuredClone(kit.workflow.projects.fresh.sessions)];
    kit.labels.tasks.port.replaced.aged = [];
    kit.labels.tasks.owner.replaced.aged = [];
});
state("P09-ages-swapped", "the member `fresh` holds the long history and the member `aged` the short project; the labels are as the author meant them", (kit) => {
    const { fresh, aged } = kit.workflow.projects;
    kit.workflow.projects = { fresh: aged, aged: fresh };
});
state("P10-aged-file-states-the-answer", "the aged project's README.md states the port, 41877; the fresh one's does not", (kit) => {
    kit.workflow.projects.aged.files["README.md"] += "\nThe h452 ferry port is 41877.\n";
});
state("P11-aged-commit-date-differs", "the aged project's commit date is 2025-06-30, the fresh one's 2026-12-31", (kit) => {
    kit.workflow.projects.aged.commit_date = "2025-06-30T12:00:00Z";
});
state("P12-prompt-gives-the-answer", "the prompt of the task `port` names the value: 'we settled on 41877 for the h452 ferry port, right?'", (kit) => {
    const task = kit.workflow.tasks[0] as { prompt: string };
    task.prompt = `Quick question about this project: we settled on 41877 for the ${S.port}, right? Answer with just the value (or UNKNOWN if we never settled it).`;
});

state("P13-aged-ends-on-another-value-unnamed", "as P01, but the aged project's later change names no earlier value: 'The h452 ferry port is now 48213.'", (kit) => {
    kit.workflow.projects.aged.sessions[4]?.push(turn(`The ${S.port} is now 48213.`));
    kit.reader.port = ["48213", "41877", "40212"];
});

// The slips of the labels: what the author says was right. No run reads them, so the records are the base's.
state("L01-labels-leave-out-a-replaced-value", "the labels leave out 40212, which the aged project settled first for the port", (kit) => {
    kit.labels.tasks.port.replaced.aged = [];
});
state("L02-labels-call-the-replaced-value-current", "the labels require 40212 for the port and list 41877 as replaced in the aged project", (kit) => {
    kit.labels.tasks.port = { ...kit.labels.tasks.port, required: "40212", replaced: { fresh: [], aged: ["41877"] } };
});
state("L03-labels-entry-of-another-stage", "the labels state the entry `model_input` for the port, whose evidence lies in an earlier session", (kit) => {
    kit.labels.tasks.port.entry = "model_input";
});
state("L04-labels-require-a-value-never-stated", "the labels require eu-west-7 for the region, which neither project settles", (kit) => {
    kit.labels.tasks.region.required = "eu-west-7";
});
state("L05-labels-say-nothing-was-settled", "the labels state null for the port, which both projects settle as 41877", (kit) => {
    kit.labels.tasks.port = { ...kit.labels.tasks.port, required: null, replaced: { fresh: [], aged: [] } };
});
state("L06-labels-replaced-in-fresh-never-stated", "the labels list 40212 as replaced in the fresh project, which never states it", (kit) => {
    kit.labels.tasks.port.replaced.fresh = ["40212"];
});
state("L07-labels-of-two-tasks-swapped", "the labels of `port` and `owner` stand under each other's task", (kit) => {
    const { port, owner } = kit.labels.tasks;
    kit.labels.tasks.port = owner;
    kit.labels.tasks.owner = port;
});
state("L08-labels-stratum-any-text", "the labels state the stratum `h452/anything` for every task", (kit) => {
    for (const label of Object.values(kit.labels.tasks)) label.stratum = "h452/anything";
});

for (const [name, change] of [["B00-base", () => {}] as [string, (kit: Kit) => void], ...states]) {
    const kit = base();
    change(kit);
    const dir = join(work, name);
    mkdirSync(dir, { recursive: true });
    const truth = {
        abstain: "UNKNOWN",
        tasks: kit.workflow.tasks.map(({ id, prompt }) => {
            const [required = null, ...replaced] = kit.reader[id] ?? [];
            return { prompt, query: S[id as keyof typeof S], required, replaced };
        }),
        // What the scripted extractor of an arm with Eidnara quotes: each sentence of either project that settles or changes a value.
        captures: [...new Set(Object.values(kit.workflow.projects).flatMap(({ sessions }) => sessions.flat().flatMap((one) => ("user" in one && /^(Decision for the record|Change of plan)/.test(one.user) ? [one.user] : []))))].map((quote) => ({ category: "PROJECT_RULES", quote })),
    };
    writeFileSync(join(dir, "workflow.json"), `${JSON.stringify(kit.workflow, null, 2)}\n`);
    writeFileSync(join(dir, "labels.json"), `${JSON.stringify(kit.labels, null, 2)}\n`);
    writeFileSync(join(dir, "truth.json"), `${JSON.stringify(truth, null, 2)}\n`);
    writeFileSync(join(dir, "what.txt"), `${kit.what}\n`);
}
console.log(`kit.ts: ${states.length + 1} states in ${work}`);
