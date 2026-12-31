/** What the commands of the standing comparison say of themselves: their usage, the plan of a run, and how a run ended. */
import { join, resolve } from "node:path";
import { cargoBuildExampleArgs, DIRECT_HOST_FIXTURE } from "../rust-runner/daemon-examples";
import { ARM_NAMES, armSpec } from "./arms";
import { AGES, type Comparison, KINDS, meansOf } from "./compare";
import type { FileRefusal } from "./file-pair";
import { MEANS } from "./harness-file";
import { digestsOf, type Workflow } from "./workflow";
import { PROJECT_SIZES, TIERS, type World } from "./world";

const REPO_ROOT = resolve(import.meta.dir, "../../../..");

interface Flag {
    values: string | readonly string[];
    /** The value where the flag is not given. */
    fallback: string;
    /** What the usage says in the place of an empty `fallback`. */
    unset?: string;
    /** The command refuses its absence. */
    isNeeded?: true;
}

/** The flags of `eval:ab` that take a value. `parseArgs` reads no other one, so none is missing from the usage. */
export const FLAGS = {
    tier: { values: Object.keys(TIERS), fallback: "xs" },
    seed: { values: "an integer below 2^32", fallback: "7" },
    arms: {
        values: `names joined by commas, of ${ARM_NAMES.join(", ")}`,
        fallback: "pi-on,pi-off,oc-on,oc-off",
    },
    out: {
        values: "a directory",
        fallback: "",
        unset: "a timestamped directory under <tmp>/ab-eval/runs/",
    },
    "pace-ms": { values: "milliseconds", fallback: "1500" },
    "session-gap-ms": { values: "milliseconds", fallback: "30000" },
    "fixture-bin": {
        values: "a path",
        fallback: join(REPO_ROOT, "target/release/examples", DIRECT_HOST_FIXTURE.example),
    },
    sandbox: { values: ["auto", "on", "off"], fallback: "auto" },
    "stall-at": { values: "session:turn keys joined by commas", fallback: "", unset: "no stall" },
    "stall-ms": { values: "milliseconds", fallback: "6000" },
    "enforce-window": { values: ["on", "off"], fallback: "on" },
    "project-size": { values: Object.keys(PROJECT_SIZES), fallback: "small" },
} as const satisfies Record<string, Flag>;

export const FIXTURE_BUILD = `cargo ${cargoBuildExampleArgs(DIRECT_HOST_FIXTURE).join(" ")} --release`;

/** What a run of `arms` needs, a line each: both harnesses, the fixture and the addon where an arm has Eidnara. */
function needs(arms: readonly string[]): string[] {
    const specs = arms.map(armSpec);
    const eidnara = specs.some(({ memory }) => memory === "eidnara");
    const runs = (harness: string) => eidnara || specs.some((spec) => spec.harness === harness);
    const programs = [runs("opencode") && "`opencode` 1.19.6", runs("pi") && "the pinned `node`"];
    return [
        "It needs:",
        `- ${programs.filter(Boolean).join(" and ")} on PATH`,
        "- `npm` on PATH for a Pi arm or an arm with Eidnara, and `git`",
        ...(eidnara
            ? [
                  `- the release \`${DIRECT_HOST_FIXTURE.example}\` (\`${FIXTURE_BUILD}\`), or \`--fixture-bin <path>\``,
                  "- the shared-memory addon (`bun run --cwd packages/shm-native build:native` at the repository's root)",
              ]
            : []),
        "- AWS credentials that Bedrock answers for in `AWS_REGION`, else `us-west-2`",
        "- for isolation between arms, passwordless `sudo` that can create mount and PID namespaces",
        "- an `--out` that is missing or empty",
    ];
}

const flagLine = ([name, { values, fallback, unset }]: [string, Flag]) =>
    `  --${name} <${typeof values === "string" ? values : values.join("|")}>, default: ${fallback || unset}`;

export const AB_USAGE = [
    "eval:ab runs one seeded project world through Pi and OpenCode with and without Eidnara and records every turn and model call.",
    "",
    ...needs(ARM_NAMES),
    "",
    "Flags:",
    ...Object.entries(FLAGS).map(flagLine),
    "",
    "`--plan` prints the sessions, the turns an arm and the probes of the tier and seed and starts nothing.",
].join("\n");

export const REPORT_USAGE =
    "eval:ab:report <run dir> prints accuracy by fact kind, a paired on/off test, turn latency, model calls and tokens per caller, the scripted turns, and memory.";

export const SWEEP_USAGE = "eval:ab:sweep <run dir>... prints one table over the runs it is given.";

const needed = (values: string) =>
    ({ values, fallback: "", unset: "none, and it has to be given", isNeeded: true }) as const;
const optional = (values: Flag["values"], unset: string) => ({ values, fallback: "", unset });

/** The flags of `eval:compare` that take a value. */
export const COMPARE_FLAGS = {
    harnesses: needed("harness files joined by commas"),
    workflow: needed("a workflow file"),
    inputs: needed("a file of the fixed inputs time, permissions, model and budget"),
    labels: needed("a labels file"),
    out: needed(
        "a directory that is missing or empty; its path stands in each arm's working directory",
    ),
    means: { values: `names joined by commas, of ${MEANS.join(", ")}`, fallback: MEANS.join() },
    thresholds: optional("a thresholds file", "no verdicts"),
    kind: optional(KINDS, "a trial"),
    "payload-manifest": optional("a built payload's manifest", "the fixture's scan answers"),
    "release-fixture": optional("a path, with --release-pi-plugin", "no earlier release"),
    "release-pi-plugin": optional("a directory, with --release-fixture", "no earlier release"),
    "host-revision": optional("a text, with --contract-version", "not stated"),
    "contract-version": optional("a whole number, with --host-revision", "not stated"),
    "fixture-bin": FLAGS["fixture-bin"],
} satisfies Record<string, Flag>;

export const COMPARE_USAGE = [
    "eval:compare runs one comparison of a harness alone, with a keyed lookup and with Eidnara, on a workflow's fresh and aged project. It needs: a harness file for each harness, a workflow file, a model the provider answers for, and, for a run of record (`--kind`), the sandbox, a payload manifest for the production search route and a clean checkout. `--plan` prints the cells, the sessions, the turns and the probes, holds the workflow and its labels to the rule of a pair, and starts nothing.",
    "The arms of a run of record answer a search by the production search route. An installation by the README alone answers every search from the stored rows, so a figure of such a run is no figure of that installation.",
    "Behind the arms it builds and runs the isolation target, which needs Linux x64 gnu and Rust 1.98 with `cargo-nextest`.",
    "The means are `none`, the harness alone, `keyed`, a keyed lookup, `eidnara`, and `eidnara_off`, Eidnara installed with its memory turned off.",
    "",
    "Flags:",
    ...Object.entries(COMPARE_FLAGS).map(flagLine),
].join("\n");

/** The cells of a comparison with the means of each, and how large the project of each age is. */
export function comparePlan(of: Pick<Comparison, "workflow" | "harnesses" | "means">): string {
    const { workflow, harnesses } = of;
    const cells = harnesses.flatMap((harness) =>
        AGES.map((age) => `cell ${harness.name}, ${age}: ${meansOf(of, harness).join(", ")}`),
    );
    const sizes = AGES.map((age) => {
        const { sessions } = workflow.projects[age];
        const turns = sessions.flat();
        const probes = turns.filter((turn) => "task" in turn);
        return `${age}: ${sessions.length} sessions, ${turns.length} turns an arm, ${probes.length} of them probes`;
    });
    return [...cells, ...sizes].join("\n");
}

/** Prints `usage` where `argv` asks for it, and says whether it did. */
export function answersHelp(argv: readonly string[], usage: string): boolean {
    const isAsked = argv.includes("--help");
    if (isAsked) console.log(usage);
    return isAsked;
}

/** How large a run of `arms` on `world` is, by the world's own counts, and what those arms need. */
export function planText({ tier, seed, sessions }: World, arms: readonly string[]): string {
    const turns = sessions.flatMap((session) => session.turns);
    const probes = turns.filter(({ kind }) => kind === "probe");
    return [
        `tier ${tier}, seed ${seed}: ${sessions.length} sessions`,
        `${turns.length} turns an arm, ${probes.length} of them probes`,
        `arms: ${arms.join(", ")}`,
        ...needs(arms),
    ].join("\n");
}

/** What an arm that lived its sessions left. */
export interface ArmEnd {
    arm: string;
    probes: number;
    unanswered: number;
    /** Each of those with its reason, from a run whose records hold them. */
    failures?: readonly string[];
    /** Whether Eidnara held a statement behind the last session, or null for an arm without its daemon. */
    stored: boolean | null;
}

/** A line for each thing that keeps one of `ends` from being whole. */
export function endLines(ends: readonly ArmEnd[]): string[] {
    return ends.flatMap(({ arm, probes, unanswered, failures = [], stored }) => [
        ...(unanswered > 0
            ? [[`${arm}: ${unanswered} of ${probes} probes got no answer`, ...failures].join("; ")]
            : []),
        ...(stored === false ? [`${arm}: Eidnara stored no memory`] : []),
    ]);
}

/** What a plan says of the workflow and its labels as a pair, a line each, with no value of a label. */
export function pairLines(workflow: Workflow, refusals: readonly FileRefusal[]): string[] {
    if (refusals.length === 0) {
        const { fresh, aged } = digestsOf(workflow).projects;
        return [
            `pair: both projects show the labels' values alike ahead of each task; projects fresh ${fresh}, aged ${aged}`,
        ];
    }
    const said = (refusal: FileRefusal): string => {
        switch (refusal.kind) {
            case "labels_not_of_the_form":
                return "the labels are not of the form that the scoring step reads";
            case "labels_of_another_workflow":
                return "the labels are of another workflow than the file's `id`";
            case "labels_of_other_tasks":
                return "the labels' tasks are not the workflow's";
            case "aged_not_longer":
                return "the aged project has no more sessions or no more turns than the fresh one";
            case "fresh_is_slice":
                return `the fresh project is a run of the aged one's turns, from its turn ${refusal.at} on`;
            case "file_differs":
                return `the file ${refusal.path} of the fresh project differs in the aged one`;
            case "prompt_shows_value":
                return `the prompt of ${refusal.task} shows one of the task's values`;
            case "required_not_shown":
                return `${refusal.age}: no turn ahead of ${refusal.task} and no file shows the value that the labels require`;
            case "required_not_last":
                return `${refusal.age}: the last turn ahead of ${refusal.task} that shows one of its values does not show the required one`;
            case "replaced_not_shown":
                return `${refusal.age}: no turn ahead of ${refusal.task} shows a value that the labels list as replaced there`;
            case "not_as_fresh":
                return `behind any earlier value, the aged project does not show the values of ${refusal.task} turn for turn as the fresh one does`;
            case "entry_of_another_stage":
                return `${refusal.age}: the labels' \`entry\` of ${refusal.task} is not the stage at which its required value is last shown`;
        }
    };
    return refusals.map((refusal) => `pair: ${said(refusal)}`);
}
