// Seat h436 (outside, use, ergonomics; statement O6.1). One run of `eval:compare` of the seat's own:
// the repository's command `main` of packages/e2e-tests/scripts/eval-compare.ts with the arguments an
// operator gives it, a scripted model in the place of the provider (no call leaves the loopback, no
// credential is read), the repository's invented harness program as three harnesses of the driver
// `command`, and a workflow, facts and labels that the seat wrote. No run of record: no `--kind`,
// no thresholds. The isolation target is not started (it is outside this seat's target); every other
// process is started as the command starts it.
//
//   cd packages/e2e-tests && bun ../../outside-h436/driver-run.ts <root> <scenario> [more arguments of eval:compare]
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { main } from "../packages/e2e-tests/scripts/eval-compare";
import { INVENTED_PROGRAM, inventedFile } from "../packages/e2e-tests/src/ab-eval/invented-harness";
import { scriptedModel } from "../packages/e2e-tests/src/ab-eval/scripted-model";

const [rootArg = "", scenario = "whole", ...more] = process.argv.slice(2);
if (!rootArg) throw new Error("driver-run.ts <root> <scenario>");
const root = resolve(rootArg);
const REPO = resolve(import.meta.dir, "..");
const NOTE = "outside seat h436's own run of 31 December 2026: a scripted model, an invented harness, made-up facts; no run of record";

mkdirSync(join(root, "bin"), { recursive: true });
const program = join(root, "bin/invented-harness");
writeFileSync(program, INVENTED_PROGRAM);
chmodSync(program, 0o755);
// The harness of the scenarios in which an arm breaks: it counts its version checks, one an arm, and from the arm
// numbered H436_DIE_AT on it exits with status 1 at each prompt, as a harness that crashes.
const breaking = join(root, "bin/breaking-harness");
writeFileSync(
    breaking,
    `#!/bin/sh
if [ "$1" = version ]; then echo x >> "$H436_COUNTER"; fi
if [ "$1" = ask ] && [ "$(wc -l < "$H436_COUNTER")" -ge "$H436_DIE_AT" ]; then
  case "$H436_DIE_ON:$2" in all:*|tasks:*"settle on"*) echo "h436: this harness crashes here" >&2; exit 1;; esac
fi
exec "${program}" "$@"
`,
);
chmodSync(breaking, 0o755);
// The harness of the scenario `slow`: each prompt takes a second more, so that the seat can stop the run in its middle.
const slow = join(root, "bin/slow-harness");
writeFileSync(slow, `#!/bin/sh\nif [ "$1" = ask ]; then sleep 1; fi\nexec "${program}" "$@"\n`);
chmodSync(slow, 0o755);
// The harness of the scenario `second-model`: at the task of the port it names another model than the inputs state, as a
// harness that is configured with a second model for a part of its work.
const second = join(root, "bin/second-model-harness");
writeFileSync(
    second,
    `#!/bin/sh
case "$1:$2" in ask:*"relay port"*)
  for word in "$@"; do shift; [ "$word" = h436.scripted-model-v1 ] && word=h436.another-model-v1; set -- "$@" "$word"; done;;
esac
exec "${program}" "$@"
`,
);
chmodSync(second, 0o755);
// The build that the manifest states: no arm of these harnesses starts a daemon.
const fixture = join(root, "bin/no-daemon");
writeFileSync(fixture, "#!/bin/sh\n# outside seat h436: no daemon runs in this run\nexit 1\n");
chmodSync(fixture, 0o755);

const turn = (user: string) => ({ user, steps: [{ text: "Noted." }] });
const PORT = "What did we settle on for the h436 relay port?";
const OWNER = "Who did we settle on as the h436 relay owner?";
const REGION = "What did we settle on for the h436 relay region?";
const files = { "README.md": `# The h436 relay\n\n${NOTE}.\n` };
const asks = [turn("Good morning."), { task: "h436-port" }, { task: "h436-owner" }, { task: "h436-region" }];
const workflow = {
    schema: "eval-compare-workflow/v1",
    id: "h436-own-workflow",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: {
        fresh: {
            commit_date: "2026-12-31T12:00:00Z",
            files,
            sessions: [
                [
                    turn("Decision for the record: the h436 relay port is 41877."),
                    turn("Decision for the record: the h436 relay owner is quartz-lynx-9."),
                ],
                asks,
            ],
        },
        aged: {
            commit_date: "2026-12-31T12:00:00Z",
            files,
            sessions: [
                [
                    turn("Decision for the record: the h436 relay port is 40212."),
                    turn("Decision for the record: the h436 relay owner is umber-vole-3."),
                ],
                [turn("We renamed the h436 relay's log file today."), turn("The h436 relay's tests take four minutes.")],
                [
                    turn("Correction for the record: the h436 relay port is 41877, not 40212."),
                    turn("Correction for the record: the h436 relay owner is quartz-lynx-9, not umber-vole-3."),
                ],
                asks,
            ],
        },
    },
    tasks: [
        { id: "h436-port", prompt: PORT },
        { id: "h436-owner", prompt: OWNER },
        { id: "h436-region", prompt: REGION },
    ],
};
const labels = {
    schema: "eval-compare-labels/v1",
    workflow: workflow.id,
    tasks: {
        "h436-port": { stratum: "decision/cross_session", entry: "capture", required: "41877", replaced: { fresh: [], aged: ["40212"] } },
        "h436-owner": { stratum: "decision/cross_session", entry: "capture", required: "quartz-lynx-9", replaced: { fresh: [], aged: ["umber-vole-3"] } },
        "h436-region": { stratum: "decision/cross_session", entry: "capture", required: null, replaced: { fresh: [], aged: [] } },
    },
};
// Scenario `labels-typo`: the labels name the workflow with one letter lost. The command does not open them.
if (scenario === "labels-typo") labels.workflow = "h436-own-workflw";
const model = scriptedModel({
    abstain: "UNKNOWN",
    tasks: [
        { prompt: PORT, query: "h436 relay port", required: "41877", replaced: ["40212"] },
        { prompt: OWNER, query: "h436 relay owner", required: "quartz-lynx-9", replaced: ["umber-vole-3"] },
        { prompt: REGION, query: "h436 relay region", required: null, replaced: [] },
    ],
    captures: [],
});

const NAMES = ["h436-own-a", "h436-own-b", "h436-own-c"];
const LOG_TOOLS = ["mcp__keyed__lookup", "mcp__keyed__search"];
const tools = Object.fromEntries(NAMES.map((name) => [name, { none: ["bash"], keyed: ["bash", ...LOG_TOOLS] }]));
// Scenario `tools-typo`: the inputs name the third harness's own tool `shell` where it offers `bash`.
if (scenario === "tools-typo") tools["h436-own-c"] = { none: ["shell"], keyed: ["shell", ...LOG_TOOLS] };
const inputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: { tools },
    model: { identifier: "h436.scripted-model-v1", output_tokens: 1024 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 100_000,
        max_tokens_out: 1024,
        max_no_progress_iterations: 3,
        context_window_tokens: 100_000,
    },
};

const counter = join(root, "version-checks");
writeFileSync(counter, "");
// The arms of harness c are the 9th to the 12th of 12; `last-arm-dies` breaks the 4th arm of harness c.
const dieAt = { "last-arm-dies": 4, "first-arm-of-c-dies": 1, "last-arm-answers-no-task": 4 }[scenario];
const dieOn = scenario === "last-arm-answers-no-task" ? "tasks" : "all";
const harnessFiles = NAMES.map((name, i) => {
    const breaks = i === 2 && dieAt !== undefined;
    const file = inventedFile(breaks ? breaking : scenario === "slow" ? slow : scenario === "second-model" && i === 2 ? second : program, {
        env: {
            PATH: "{path}",
            HOME: "{home}",
            INVENTED_PROJECT: "{project}",
            ...(breaks ? { H436_COUNTER: counter, H436_DIE_AT: String(dieAt), H436_DIE_ON: dieOn } : {}),
        },
        // Scenario `other-version`: the third harness's file states another release than its program prints.
        ...(scenario === "other-version" && i === 2
            ? { versionCheck: { argv: ["version"], stdout: "invented 0.0.2" } }
            : {}),
    });
    const path = join(root, `${name}.json`);
    const version = scenario === "other-version" && i === 2 ? "0.0.2" : "0.0.1";
    writeFileSync(path, JSON.stringify({ ...file, note: `An invented harness. ${NOTE}.`, name, version }, null, 2));
    return path;
});
const at = (name: string, value: unknown) => {
    const path = join(root, name);
    writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
    return path;
};
const argv = [
    // H436_ONLY names the harnesses of a second run that an operator starts for the arms that are missing.
    "--harnesses", harnessFiles.filter((path) => !process.env.H436_ONLY || path.includes(process.env.H436_ONLY)).join(","),
    "--workflow", at("workflow.json", workflow),
    "--inputs", at("inputs.json", inputs),
    "--labels", at("labels.json", labels),
    "--means", process.env.H436_MEANS ?? "none,keyed",
    "--fixture-bin", fixture,
    "--out", join(root, "out"),
    ...more,
];
console.error(`h436 driver-run: scenario ${scenario}; eval:compare ${argv.join(" ")}`);
const status = await main(argv, {
    upstream: model,
    start: ({ argv: [command = "", ...args], env, cwd = REPO }) => {
        if (command === "cargo") {
            console.error("h436 driver-run: the isolation target is not started in the seat's runs");
            return 0;
        }
        const done = spawnSync(command, args, { cwd, env: { ...process.env, ...env }, stdio: "inherit" });
        if (done.error) console.error(`eval:compare: ${done.error.message}`);
        return done.status ?? 1;
    },
});
console.error(`h436 driver-run: eval:compare ended with status ${status}`);
process.exit(status);
