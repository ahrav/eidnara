// Sends the cases of a file `gen.ts` wrote to a built gateway as mapped Binds, with no daemon behind it, and
// compares each refusal with the answer of the ignored test `the_generated_root_vectors`: the home rule and the
// named differences refuse with `directory_unresolved`, and a directory the gateway binds passes on to
// `daemon_unreachable`, which stands behind it in Bind's order. One gateway process serves the cases of one tree
// that share a home directory, which it reads from HOME, since a refused Bind leaves a gateway open to the next.
// Run, from the repository's root behind `cargo build --locked -p daemon --bin eidnara-host`:
//   bun run bind-many.ts <out.json> <base> <gateway's answers.json> [<most trees>]
import { mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import type { Tree } from "./trees";

const [outArg, baseArg, answersArg, mostArg] = process.argv.slice(2);
const trees: Tree[] = JSON.parse(readFileSync(outArg as string, "utf8")).trees;
const base = realpathSync(baseArg as string);
const unit: Array<string | null> = JSON.parse(readFileSync(answersArg as string, "utf8"));
const host = process.env.EIDNARA_HOST ?? "target/debug/eidnara-host";
const data = mkdtempSync(path.join(tmpdir(), "bind-many-"));
const counts = { trees: 0, processes: 0, cases: 0, refused_as_the_unit_test: 0, passed_as_the_unit_test: 0, differ: 0 };
const samples: string[] = [];
let index = 0;
for (const tree of trees.slice(0, mostArg === undefined ? trees.length : Number(mostArg))) {
    counts.trees++;
    const root = path.join(base, tree.name);
    const byHome = new Map<string, Array<{ directory: string; bound: boolean }>>();
    for (const vector of tree.cases) {
        const home = vector.home === null ? path.join(root, "no-home") : `${root}/${vector.home}`;
        const cases = byHome.get(home) ?? [];
        cases.push({ directory: `${root}/${vector.directory}`, bound: unit[index++] !== null });
        byHome.set(home, cases);
    }
    for (const [home, cases] of byHome) {
        const lines = cases.map((one, at) =>
            JSON.stringify({
                bind: {
                    request_id: `b-${at}`,
                    versions: [1],
                    workspace: "ws",
                    principal: "p",
                    host_session: "s",
                    sources: ["memory"],
                    operations: ["find", "read"],
                    directory: one.directory,
                    existing_project: true,
                },
            }),
        );
        const run = Bun.spawnSync([host, "gateway"], {
            stdin: Buffer.from(`${lines.join("\n")}\n`),
            env: { HOME: home, XDG_DATA_HOME: data, PATH: process.env.PATH ?? "" },
            stderr: "ignore",
        });
        counts.processes++;
        const answers = run.stdout.toString().split("\n").filter((line) => line !== "");
        cases.forEach((one, at) => {
            counts.cases++;
            const answer = JSON.parse(answers[at] ?? "{}");
            const expected = one.bound ? "daemon_unreachable" : "directory_unresolved";
            if (answer.request_id === `b-${at}` && answer.refusal === expected) {
                if (one.bound) counts.passed_as_the_unit_test++;
                else counts.refused_as_the_unit_test++;
            } else {
                counts.differ++;
                if (samples.length < 8) samples.push(JSON.stringify({ home, ...one, answer }));
            }
        });
    }
}
rmSync(data, { recursive: true, force: true });
console.log(JSON.stringify(counts));
for (const sample of samples) console.log(sample);
