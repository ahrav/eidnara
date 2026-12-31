// The outside seat h419's run of the comparison of memory means on its own day, with the repository's scripted model in
// the provider's place: `compare` of `packages/e2e-tests/src/ab-eval/compare.ts`, then `eval_runner compare-score`.
// No command of the repository starts it and no ticket lands it. Every model call is answered on the loopback.
//
//   bun outside/h419-system/run.ts --out <dir> [--harness opencode|pi] [--means none,keyed,eidnara,eidnara_off]
//       [--policy tip|earn] [--reads 32] [--read-bytes 3200] [--window 96000] [--without tool,tool] [--no-write]
//       [--project-file <path>=<text>] [--world <seed> [--tier xs|s]]
//
// `--policy tip` is the scripted model as the default branch has it, which calls the search of a keyed arm and no tool
// of Eidnara's; `earn` lets it search Eidnara's memory once where a task's request shows none of the task's values.
// `H419_OVERLAY` and `H419_NO_CAPTURE_WAIT` are the seat's hooks in `arms.ts` and `compare.ts`.
import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { compare, type Means } from "../../packages/e2e-tests/src/ab-eval/compare";
import { readHarness } from "../../packages/e2e-tests/src/ab-eval/harness-file";
import { scriptedModel } from "../../packages/e2e-tests/src/ab-eval/scripted-model";
import { makeDay } from "./day";
import { makeWorldDay } from "./world-day";

const REPO = resolve(import.meta.dir, "../..");
const args = process.argv.slice(2);
function option(name: string): string | undefined {
    const at = args.indexOf(`--${name}`);
    return at < 0 ? undefined : args[at + 1];
}
const list = (name: string) => (option(name) ?? "").split(",").filter(Boolean);

const out = resolve(option("out") ?? "");
if (!option("out")) throw new Error("usage: run.ts --out <dir> [options]");
const harness = (option("harness") ?? "opencode") as "opencode" | "pi";
const means = (option("means") ? list("means") : ["eidnara"]) as Means[];
const policy = option("policy") ?? "earn";
const projectFiles: Record<string, string> = {};
args.forEach((word, at) => {
    if (word !== "--project-file") return;
    const [path, ...text] = (args[at + 1] ?? "").split("=");
    projectFiles[path as string] = `${text.join("=")}\n`;
});
const day = {
    harness,
    reads: Number(option("reads") ?? 32),
    readBytes: Number(option("read-bytes") ?? 3200),
    window: Number(option("window") ?? (harness === "opencode" ? 96_000 : 80_000)),
    without: list("without"),
    noWrite: args.includes("--no-write"),
    projectFiles,
};
// `--world <seed>` takes a pair of the repository's own generator in place of the seat's day.
const world = option("world");
const { workflow, labels, truth, inputs } =
    world === undefined
        ? makeDay(day)
        : makeWorldDay(
              Number(world),
              harness,
              day.window,
              day.without,
              option("tier") ?? "xs",
              day.projectFiles,
          );

const started = Date.now();
const fixtureBin = join(REPO, "target/debug/examples/direct_host_fixture");
const runner = join(REPO, "target/debug/examples/eval_runner");
let reports: unknown;
let failure: string | undefined;
try {
    reports = await compare({
        workflow,
        harnesses: [readHarness(join(REPO, "packages/e2e-tests/harnesses", `${harness}.json`))],
        means,
        inputs,
        upstream: scriptedModel({ ...truth, ...(policy === "earn" && { searchesMemory: true }) }),
        fixtureBin,
        dir: out,
    });
} catch (error) {
    failure = String(error).slice(0, 4000);
}
const lived = Date.now() - started;
mkdirSync(out, { recursive: true });
writeFileSync(join(out, "labels.json"), `${JSON.stringify(labels)}\n`);
writeFileSync(join(out, "workflow.json"), `${JSON.stringify(workflow)}\n`);
let scoring: { status: number | null; stderr: string } | undefined;
if (failure === undefined) {
    const scored = spawnSync(runner, [
        "compare-score",
        "--run",
        join(out, "records"),
        "--labels",
        join(out, "labels.json"),
        "--out",
        join(out, "scores.json"),
    ]);
    scoring = { status: scored.status, stderr: scored.stderr.toString().slice(0, 2000) };
}
// An arm with a daemon leaves its copies of both harnesses, some 360 MB.
rmSync(join(out, "arms"), { recursive: true, force: true });
const run = {
    seat: "h419",
    day:
        world === undefined
            ? day
            : {
                  world: Number(world),
                  tier: option("tier") ?? "xs",
                  harness,
                  window: day.window,
                  without: day.without,
              },
    means,
    policy,
    overlay: process.env.H419_OVERLAY ?? "",
    no_capture_wait: Boolean(process.env.H419_NO_CAPTURE_WAIT),
    live_through_compaction: Boolean(process.env.H419_LIVE_THROUGH_COMPACTION),
    harness_compacts: Boolean(process.env.H419_HARNESS_COMPACTS),
    lived_ms: lived,
    failure,
    scoring,
    reports,
};
writeFileSync(join(out, "run.json"), `${JSON.stringify(run, null, 1)}\n`);
console.log(JSON.stringify({ out, lived_ms: lived, failure, scoring }));
process.exit(failure === undefined && scoring?.status === 0 ? 0 : 1);
