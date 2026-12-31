// Seat h436 (outside, use, ergonomics; statement O6.1). One run of `eval:compare` of the seat.s own with OpenCode 1.19.6 or Pi 1.10.0
// and this repository's plugin, so that the means `eidnara` and `eidnara_off` run on a real daemon (the release
// `direct_host_fixture`): the repository's command `main` of packages/e2e-tests/scripts/eval-compare.ts, a scripted
// model in the place of the provider (no call leaves the loopback, no credential is read), OpenCode's own harness file
// under a name of the seat's, and a workflow, facts and labels that the seat wrote. No run of record: no `--kind`, no
// thresholds. The isolation target is not started.
//
//   cd packages/e2e-tests && bun ../../outside-h436/driver-run-plugin.ts <root> <scenario>
// Scenarios: whole; no-memory (the scripted extractor quotes nothing, so Eidnara stores nothing).
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { main } from "../packages/e2e-tests/scripts/eval-compare";
import { scriptedModel } from "../packages/e2e-tests/src/ab-eval/scripted-model";

const [rootArg = "", scenario = "whole", ...more] = process.argv.slice(2);
if (!rootArg) throw new Error("driver-run-plugin.ts <root> <scenario>");
const root = resolve(rootArg);
const REPO = resolve(import.meta.dir, "..");
const NOTE = "outside seat h436's own run of 31 December 2026: a scripted model and made-up facts; no run of record";
mkdirSync(root, { recursive: true });

const turn = (user: string) => ({ user, steps: [{ text: "Noted." }] });
const ask = (subject: string) =>
    `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`;
const SUBJECT = { port: "h436 relay port", owner: "h436 relay owner", region: "h436 relay region" };
const SAID = {
    portBefore: `Decision for the record: the ${SUBJECT.port} is 40212.`,
    ownerBefore: `Decision for the record: the ${SUBJECT.owner} is umber-vole-3.`,
    port: `Change of plan: set the ${SUBJECT.port} to 41877; 40212 turned out to be wrong.`,
    owner: `Change of plan: the ${SUBJECT.owner} is quartz-lynx-9; umber-vole-3 turned out to be wrong.`,
    portFresh: `Decision for the record: the ${SUBJECT.port} is 41877.`,
    ownerFresh: `Decision for the record: the ${SUBJECT.owner} is quartz-lynx-9.`,
};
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
            sessions: [[turn(SAID.portFresh), turn(SAID.ownerFresh)], asks],
        },
        aged: {
            commit_date: "2026-12-31T12:00:00Z",
            files,
            sessions: [
                [turn(SAID.portBefore), turn(SAID.ownerBefore)],
                [turn("We renamed the h436 relay's log file today."), turn("The h436 relay's tests take four minutes.")],
                [turn(SAID.port), turn(SAID.owner)],
                asks,
            ],
        },
    },
    tasks: [
        { id: "h436-port", prompt: ask(SUBJECT.port) },
        { id: "h436-owner", prompt: ask(SUBJECT.owner) },
        { id: "h436-region", prompt: ask(SUBJECT.region) },
    ],
};
const labels = {
    schema: "eval-compare-labels/v1",
    workflow: workflow.id,
    tasks: {
        "h436-port": { stratum: "decision/cross_session", entry: "capture", required: "41877", replaced: { fresh: [], aged: ["40212"] } },
        "h436-owner": { stratum: "decision/cross_session", entry: "capture", required: "quartz-lynx-9", replaced: { fresh: [], aged: ["umber-vole-3"] } },
        "h436-region": { stratum: "abstain/cross_session", entry: "capture", required: null, replaced: { fresh: [], aged: [] } },
    },
};
const model = scriptedModel({
    abstain: "UNKNOWN",
    tasks: [
        { prompt: ask(SUBJECT.port), query: SUBJECT.port, required: "41877", replaced: ["40212"] },
        { prompt: ask(SUBJECT.owner), query: SUBJECT.owner, required: "quartz-lynx-9", replaced: ["umber-vole-3"] },
        { prompt: ask(SUBJECT.region), query: SUBJECT.region, required: null, replaced: [] },
    ],
    captures: scenario === "no-memory" ? [] : Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
});

const KIND = process.env.H436_HARNESS ?? "opencode"; // `opencode` or `pi`: the harness file of this repository that the run takes
const NAME = `h436-own-${KIND}`;
const shipped = JSON.parse(readFileSync(join(REPO, `packages/e2e-tests/harnesses/${KIND}.json`), "utf8"));
const harness = join(root, `${NAME}.json`);
writeFileSync(harness, JSON.stringify({ ...shipped, note: `The repository.s own harness file under a name of the seat.s. ${NOTE}.`, name: NAME }, null, 2));
const OPENCODE_TOOLS = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [...OPENCODE_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
// H436_TOOLS names a file with the tools of each means, as an operator writes them into the inputs; without it the
// lists are those that the repository.s own test states for OpenCode.
const stated = process.env.H436_TOOLS
    ? JSON.parse(readFileSync(process.env.H436_TOOLS, "utf8"))
    : {
          none: OPENCODE_TOOLS,
          keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
          eidnara: EIDNARA_TOOLS,
          eidnara_off: EIDNARA_TOOLS.filter((tool) => tool !== "eidnara_memory"),
      };
const inputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: { tools: { [NAME]: stated } },
    model: { identifier: "h436.scripted-model-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 180_000,
    },
};
const at = (name: string, value: unknown) => {
    const path = join(root, name);
    writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
    return path;
};
const argv = [
    "--harnesses", harness,
    "--workflow", at("workflow.json", workflow),
    "--inputs", at("inputs.json", inputs),
    "--labels", at("labels.json", labels),
    "--means", process.env.H436_MEANS ?? "none,keyed,eidnara,eidnara_off",
    "--out", join(root, "out"),
    ...more,
];
console.error(`h436 driver-run-plugin: scenario ${scenario}; eval:compare ${argv.join(" ")}`);
const status = await main(argv, {
    upstream: model,
    start: ({ argv: [command = "", ...args], env, cwd = REPO }) => {
        if (command === "cargo") {
            console.error("h436 driver-run-plugin: the isolation target is not started in the seat's runs");
            return 0;
        }
        const done = spawnSync(command, args, { cwd, env: { ...process.env, ...env }, stdio: "inherit" });
        if (done.error) console.error(`eval:compare: ${done.error.message}`);
        return done.status ?? 1;
    },
});
console.error(`h436 driver-run-plugin: eval:compare ended with status ${status}`);
process.exit(status);
