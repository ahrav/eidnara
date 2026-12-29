/** What the commands of the standing comparison say of themselves: their usage, the plan of a run, and how a run ended. */
import { join, resolve } from "node:path";
import { cargoBuildExampleArgs, DIRECT_HOST_FIXTURE } from "../rust-runner/daemon-examples";
import { ARM_NAMES, armSpec } from "./arms";
import { PROJECT_SIZES, TIERS, type World } from "./world";

const REPO_ROOT = resolve(import.meta.dir, "../../../..");

interface Flag {
    values: string | readonly string[];
    /** The value where the flag is not given. */
    fallback: string;
    /** What the usage says in the place of an empty `fallback`. */
    unset?: string;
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
    /** Whether Eidnara held a statement behind the last session, or null for an arm without its daemon. */
    stored: boolean | null;
}

/** A line for each thing that keeps one of `ends` from being whole. */
export function endLines(ends: readonly ArmEnd[]): string[] {
    return ends.flatMap(({ arm, probes, unanswered, stored }) => [
        ...(unanswered > 0 ? [`${arm}: ${unanswered} of ${probes} probes got no answer`] : []),
        ...(stored === false ? [`${arm}: Eidnara stored no memory`] : []),
    ]);
}
