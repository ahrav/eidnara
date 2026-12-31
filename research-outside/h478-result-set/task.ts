// Outside seat h478: the conformance crate's own example of a task that starts again (`resumed_task`), run against the
// build with one record added between its two halves. The example is the product's reference for the client rule
// "For a task that will start again"; nothing of it is changed here.
//
//   H478_SCRATCH=<scratch> bun task.ts <out.json>
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { bound, endDaemon, envOf, HOST, SCRATCH, startedDaemon } from "./rig";

const EXAMPLE = process.env.H478_TASK ?? "/data/tsw/checkout/target/release/examples/resumed_task";
const QUERY = "harbor opens";

const root = await startedDaemon("c-task");
const directory = join(SCRATCH, "proj");
const stateFile = join(SCRATCH, "task-state.json");
rmSync(stateFile, { force: true });
mkdirSync(directory, { recursive: true });
const record: Record<string, unknown> = { query: QUERY };
try {
    const mapped = { directory, existing_project: true };
    const writer = await bound(root, "ws-writer", "p-1", [], mapped);
    const first = await writer.put("the harbor opens at six");
    record.first_put = first.answer;
    const half = (name: string) => {
        const run = spawnSync(EXAMPLE, ["--principal", "p-1", stateFile, directory, QUERY, HOST, "gateway"], {
            env: envOf(root),
            stdio: ["ignore", "pipe", "pipe"],
            encoding: "utf8",
        });
        record[name] = { status: run.status, stdout: run.stdout, stderr: run.stderr };
        return run;
    };
    half("first_half");
    record.state_file = readFileSync(stateFile, "utf8");
    const second = await writer.put("the harbor opens at nine from January; the opening at six has ended");
    record.second_put = second.answer;
    const resumed = half("second_half");
    const fresh = await writer.find(QUERY, 1);
    record.new_find = fresh.answer;
    record.new_find_first_read = (await writer.read(fresh.answer.results[0].key, fresh.answer.results[0].revision)).answer;
    await writer.close();
    console.log(`the first half: status ${record.first_half && (record.first_half as any).status}; state ${record.state_file}`);
    console.log(`the second half printed: ${resumed.stdout.trim()}`);
    console.log(`the second half said: ${resumed.stderr.trim().split("\n").filter((line) => line.startsWith("resumed_task")).join(" | ") || "(nothing of its own)"}`);
    console.log(`a new Find of the saved query, limit 1: ${JSON.stringify(fresh.answer.results)}`);
    console.log(`its first result reads: ${JSON.stringify((record.new_find_first_read as any).content)}`);
} finally {
    endDaemon(root);
    rmSync(stateFile, { force: true });
}
writeFileSync(process.argv[2] ?? "task.json", JSON.stringify(record, null, 1) + "\n");
