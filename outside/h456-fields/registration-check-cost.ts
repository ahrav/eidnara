// A timing of the registration check alone, by the outside seat h456: the steps of checkRegistered in
// packages/e2e-tests/scripts/eval-compare.ts at 292f2f4730, over files of ordinary sizes. A microbenchmark: it
// stays with the research files.
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as registration from "/data/tsw/checkout/packages/e2e-tests/src/ab-eval/registration";

const root = process.argv[2] as string;
const repo = join(root, "repo");
mkdirSync(join(repo, "packages/e2e-tests"), { recursive: true });
const sizes = { thresholds: 1 << 10, harness: 2 << 10, workflow: 1 << 20, labels: 16 << 10 };
const paths = Object.fromEntries(
    Object.entries(sizes).map(([name, bytes]) => {
        const path = join(name === "harness" ? repo : root, `${name}.json`);
        writeFileSync(path, "x".repeat(bytes));
        return [name, path];
    }),
) as Record<registration.Part, string>;
const made = registration.registered(paths);
const tracked = join(repo, registration.REGISTRATION_PATH);
writeFileSync(tracked, `${JSON.stringify(made.registration, null, 2)}\n`);
writeFileSync(join(root, "opening.json"), JSON.stringify(made.opening));
const git = (...words: string[]) => spawnSync("git", ["-C", repo, ...words], { encoding: "utf8" });
git("init", "--quiet");
git("add", ".");
git("-c", "user.name=x", "-c", "user.email=x@example.invalid", "commit", "--quiet", "-m", "x");

function check(): void {
    if (git("--literal-pathspecs", "ls-files", "--error-unmatch", tracked).status !== 0) throw new Error("untracked");
    const held = registration.parseRegistration(readFileSync(tracked, "utf8"));
    const { salt } = registration.parseOpening(readFileSync(join(root, "opening.json"), "utf8"));
    for (const part of ["thresholds", "harness", "workflow", "labels"] as const)
        if (!registration.opened(held, salt, paths[part]).includes(part)) throw new Error(part);
}
for (let round = 0; round < 3; round++) {
    const times: number[] = [];
    for (let i = 0; i < 200; i++) {
        const began = performance.now();
        check();
        times.push(performance.now() - began);
    }
    times.sort((a, b) => a - b);
    const at = (share: number) => (times[Math.floor(share * (times.length - 1))] as number).toFixed(2);
    console.log(`round ${round}: 200 checks, ms median ${at(0.5)}, p95 ${at(0.95)}, max ${at(1)}`);
}
