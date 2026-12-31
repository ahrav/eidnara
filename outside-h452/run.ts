// Outside seat h452 (use, ergonomics; statement O6.1), 31 December 2026.
// One trial of `eval:compare` over a directory that holds an author's files: workflow.json, labels.json and
// truth.json (what the scripted reader knows). It calls the repository's command `main` of
// packages/e2e-tests/scripts/eval-compare.ts with the arguments an operator gives it and the repository's scripted
// model in the provider's place (no call leaves the loopback, no credential is read). The harness is the
// repository's invented harness program under the driver `command` (means `none` and `keyed`, no daemon), or with
// H452_HARNESS=opencode the tracked harness file of OpenCode 1.19.6 under a name of the seat's (all four means, on
// the release `direct_host_fixture`). The wiring follows outside seat h436's `driver-run.ts` and
// `driver-run-plugin.ts`. No run of record: no `--kind`. The isolation target is not started.
//
//   cd packages/e2e-tests && bun ../../outside-h452/run.ts <dir> [more arguments of eval:compare, as --plan]
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { main } from "../packages/e2e-tests/scripts/eval-compare";
import { INVENTED_PROGRAM, inventedFile } from "../packages/e2e-tests/src/ab-eval/invented-harness";
import { scriptedModel } from "../packages/e2e-tests/src/ab-eval/scripted-model";

const [dirArg = "", ...more] = process.argv.slice(2);
if (!dirArg) throw new Error("run.ts <dir> [more arguments of eval:compare]");
const dir = resolve(dirArg);
const REPO = resolve(import.meta.dir, "..");
const NOTE = "outside seat h452's own trial of 31 December 2026: a scripted model; no run of record";
const KIND = process.env.H452_HARNESS ?? "invented";
const NAME = KIND === "invented" ? "h452-own" : `h452-own-${KIND}`;
const harness = join(dir, `${NAME}.json`);
const fixed: string[] = [];
let tools: Record<string, string[]>;
let means = "none,keyed";
if (KIND === "invented") {
    mkdirSync(join(dir, "bin"), { recursive: true });
    const program = join(dir, "bin/invented-harness");
    writeFileSync(program, INVENTED_PROGRAM);
    chmodSync(program, 0o755);
    // The build that the manifest states: no arm of this harness starts a daemon.
    const fixture = join(dir, "bin/no-daemon");
    writeFileSync(fixture, "#!/bin/sh\n# outside seat h452: no daemon runs in this trial\nexit 1\n");
    chmodSync(fixture, 0o755);
    fixed.push("--fixture-bin", fixture);
    const file = inventedFile(program, { env: { PATH: "{path}", HOME: "{home}", INVENTED_PROJECT: "{project}" } });
    writeFileSync(harness, JSON.stringify({ ...file, note: `An invented harness. ${NOTE}.`, name: NAME, version: "0.0.1" }, null, 2));
    tools = { none: ["bash"], keyed: ["bash", "mcp__keyed__lookup", "mcp__keyed__search"] };
} else {
    const shipped = JSON.parse(readFileSync(join(REPO, `packages/e2e-tests/harnesses/${KIND}.json`), "utf8"));
    writeFileSync(harness, JSON.stringify({ ...shipped, note: `The repository's own harness file under a name of the seat's. ${NOTE}.`, name: NAME }, null, 2));
    // The lists that the repository's own test states for OpenCode 1.19.6.
    const own = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
    const product = [...own, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
    tools = {
        none: own,
        keyed: [...own, "keyed_lookup", "keyed_search"],
        eidnara: product,
        eidnara_off: product.filter((tool) => tool !== "eidnara_memory"),
    };
    means = "none,keyed,eidnara,eidnara_off";
    // H452_TOOLS names a file with the tools of each means, as an operator writes them into the inputs for another harness.
    if (process.env.H452_TOOLS) tools = JSON.parse(readFileSync(process.env.H452_TOOLS, "utf8"));
}
const inputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: { tools: { [NAME]: tools } },
    model: { identifier: "h452.scripted-reader-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 180_000,
    },
};
writeFileSync(join(dir, "inputs.json"), `${JSON.stringify(inputs, null, 2)}\n`);

const truth = JSON.parse(readFileSync(join(dir, "truth.json"), "utf8"));
const argv = [
    "--harnesses", harness,
    "--workflow", join(dir, "workflow.json"),
    "--inputs", join(dir, "inputs.json"),
    "--labels", join(dir, "labels.json"),
    "--means", process.env.H452_MEANS ?? means,
    ...fixed,
    "--out", join(dir, "out"),
    ...more,
];
console.error(`h452 run: eval:compare ${argv.join(" ")}`);
const status = await main(argv, {
    upstream: scriptedModel(truth),
    start: ({ argv: [command = "", ...args], env, cwd = REPO }) => {
        if (command === "cargo") {
            console.error("h452 run: the isolation target is not started in the seat's trials");
            return 0;
        }
        const done = spawnSync(command, args, { cwd, env: { ...process.env, ...env }, stdio: "inherit" });
        if (done.error) console.error(`eval:compare: ${done.error.message}`);
        return done.status ?? 1;
    },
});
console.error(`h452 run: eval:compare ended with status ${status}`);
process.exit(status);
