// The outside seat h333's wrapper, after the seat h304's `compare-with-scripted-model.ts`: `eval:compare` with the
// repository's scripted model in the provider's place, since the command line takes no model but the provider's.
// H333_CHECKOUT names the checkout and H333_TRUTH the file that tells the scripted model what each task's answer is.
// H333_RUNNER names a built `eval_runner`, H333_NO_BUILD keeps the bundles as an earlier run built them, and
// H333_NO_ISOLATION leaves the isolation target out: a run with any of the three is the seat's trial of one arm and
// not the command as the documents give it. H333_NO_CAPTURE_WAIT is read by the seat's hook in `compare.ts`.
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const checkout = process.env.H333_CHECKOUT as string;
const command = await import(join(checkout, "packages/e2e-tests/scripts/eval-compare.ts"));
const { scriptedModel } = await import(
    join(checkout, "packages/e2e-tests/src/ab-eval/scripted-model.ts")
);
const truth = JSON.parse(readFileSync(process.env.H333_TRUTH as string, "utf8"));
const answering = scriptedModel(truth);
// H333_DUMP names a directory that takes the first request that offers the tool `bash`, whole, of each arm: the
// seat's way to see what a turned default put into the harness's own requests.
const dumped = new Set<string>();
const upstream = (command: { input: Record<string, unknown> }, sent: unknown) => {
    const dump = process.env.H333_DUMP;
    const text = JSON.stringify(command.input, null, 1);
    const arm = text.match(/arms\/([0-9]+-[a-z]+-[a-z_]+)\//)?.[1];
    if (dump && arm && !dumped.has(arm) && text.includes('"name": "bash"')) {
        dumped.add(arm);
        mkdirSync(dump, { recursive: true });
        writeFileSync(join(dump, `${arm}.json`), text);
    }
    return answering(command, sent);
};
const given: Record<string, unknown> = { upstream };
const runner = process.env.H333_RUNNER;
if (runner) given.runner = async () => runner;
if (process.env.H333_NO_BUILD) given.build = () => {};
if (process.env.H333_NO_ISOLATION) {
    given.start = ({
        argv: [program = "", ...args],
        env,
        cwd = checkout,
    }: {
        argv: string[];
        env?: Record<string, string>;
        cwd?: string;
    }) => {
        if (program === "cargo") {
            if (env?.PORTABLE_ISOLATION_RECORD)
                mkdirSync(env.PORTABLE_ISOLATION_RECORD, { recursive: true });
            return 0;
        }
        const { status } = spawnSync(program, args, {
            cwd,
            env: { ...process.env, ...env },
            stdio: "inherit",
        });
        return status ?? 1;
    };
}
process.exitCode = await command.main(process.argv.slice(2), given);
