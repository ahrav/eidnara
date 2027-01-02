// h717 run 11: the same import started two and three times at once, as from two terminals. The files are those of run 6
// (306 records, 381 revisions each); the receiving ids on root c hold nothing.
import { readFileSync, writeFileSync } from "node:fs";
import { CMD, OUT, S, envOf, log, op, say, startRoot, transcriptTo, ws } from "./lib";

transcriptTo("run11-transcript.log");
const C = "c";
startRoot(C);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];
const args = (id: string, path: string) => ["workspace", "import", "--workspace", id, "--operator", "op-h717", "--from", path, ...PEOPLE];
async function one(id: string, path: string) {
    const proc = Bun.spawn([CMD, ...args(id, path)], { env: envOf(C), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const [out, err, status] = await Promise.all([new Response(proc.stdout).text(), new Response(proc.stderr).text(), proc.exited]);
    log(`[one of several at once, ${id}] status ${status}: ${out}${err}`);
    return { status, said: (out.trim() || err.trim()).slice(0, 260) };
}
let [equal, unequal, refusedRuns, doneRuns] = [0, 0, 0, 0];
for (let trial = 1; trial <= 12; trial++) {
    const id = `cs-${trial}`;
    const path = `${S}/files/run6-${id}.jsonl`;
    const count = trial % 3 === 0 ? 3 : 2;
    const ended = await Promise.all(Array.from({ length: count }, () => one(id, path)));
    for (const run of ended) run.status === 0 ? (doneRuns += 1) : (refusedRuns += 1);
    const last = op(C, args(id, path));
    ws(C, "archive", id);
    const back = `${S}/files/run11-${id}-from-c.jsonl`;
    const exported = ws(C, "export", id, ["--to", back]);
    ws(C, "restore", id);
    const same = exported.status === 0 && readFileSync(path).equals(readFileSync(back));
    same ? (equal += 1) : (unequal += 1);
    row(`trial ${trial}, ${count} at once: ${ended.map((run) => `status ${run.status}: ${run.said}`).join(" || ")}; the same command once more: status ${last.status} ${(last.out.trim() || last.err.trim()).slice(0, 200)}; c's export: ${exported.out.trim().slice(0, 60)}; equal to the file: ${same}`);
}
row(`12 trials, 28 imports started at once: ${doneRuns} ended with done, ${refusedRuns} with another line; c's export equal to the file in ${equal}, not equal in ${unequal}`);
writeFileSync(`${OUT}/run11-table.txt`, rows.join("\n") + "\n");
say("run 11 ended");
