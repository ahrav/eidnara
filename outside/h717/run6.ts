// h717 run 6: the import cut short. A workspace of a few hundred revisions (puts, corrections, retirements, memories kept
// for one person) is exported on root a and read in on root b under the same id; the import's own process is killed at a
// random moment, once or twice, or the daemon of b is stopped and started under it; then the same command runs to its
// end, b's export is taken, and the two files are compared byte for byte. Every process that is ended is one that this
// program started.
import { readFileSync, writeFileSync } from "node:fs";
import { CMD, OUT, S, envOf, log, op, say, seed, sha256, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";

transcriptTo("run6-transcript.log");
const [A, B] = ["a", "b"];
for (const root of [A, B]) startRoot(root);
const TRIALS = Number(process.env.H717_TRIALS ?? 24);
const PUTS = Number(process.env.H717_PUTS ?? 300);
const PFX = process.env.H717_PFX ?? "cr";
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];
let seedOf = 717;
const random = () => {
    seedOf = (seedOf * 1103515245 + 12345) & 0x7fffffff;
    return seedOf / 0x7fffffff;
};

/** Lays one source workspace on a and gives the path of its export. */
async function source(id: string): Promise<string> {
    const session = await Session.open(A, id, "ana", `a-${id}`);
    const other = await Session.open(A, id, "bea", `a-${id}-bea`);
    const keys: string[] = [];
    for (let n = 0; n < PUTS; n++) {
        const by = n % 3 === 2 ? other : session;
        const answer = await by.put(`p-${n}`, { category: "FACT", summary: `crashmark ${id} row ${n} the tide gauge read ${n} at noon`, rationale: "" });
        keys.push(answer.val.key);
    }
    for (let n = 0; n < PUTS; n += 4) {
        const by = n % 3 === 2 ? other : session;
        await by.ask("write", `c-${n}`, { source: "memory", write_id: `w-c-${id}-${n}`, deadline_ms: 5000, correct: { key: keys[n], revision: 1, content: { category: "FACT", summary: `crashmark ${id} row ${n} corrected to ${n + 1}`, rationale: "" } } });
    }
    for (let n = 1; n < PUTS; n += 10) {
        const by = n % 3 === 2 ? other : session;
        await by.ask("write", `r-${n}`, { source: "memory", write_id: `w-r-${id}-${n}`, deadline_ms: 5000, retire: { key: keys[n], revision: 1 } });
    }
    for (let n = 0; n < 6; n++) {
        const who = n % 2 ? "bea" : "ana";
        seed(A, { workspace: id, existing_project: false, author: who, own: true, write: { put: { name: `own-${n}`, memory: { category: "PREFERENCE", summary: `crashmark ${id} own ${n} of ${who}`, rationale: "", source_kind: "user", lineage: "memory_capture" } } } });
    }
    await session.close();
    await other.close();
    ws(A, "archive", id);
    const path = `${S}/files/run6-${id}.jsonl`;
    const ran = ws(A, "export", id, ["--to", path]);
    if (ran.status !== 0) throw new Error(ran.err);
    return path;
}
const importArgs = (id: string, path: string) => ["workspace", "import", "--workspace", id, "--operator", "op-h717", "--from", path, ...PEOPLE];
/** Starts the import and ends its process `after` ms later; gives what it printed, and `null` as the status where the kill ended it. */
async function cut(id: string, path: string, after: number) {
    const proc = Bun.spawn([CMD, ...importArgs(id, path)], { env: envOf(B), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const timer = setTimeout(() => proc.kill("SIGKILL"), after);
    const [out, err, status] = await Promise.all([new Response(proc.stdout).text(), new Response(proc.stderr).text(), proc.exited]);
    clearTimeout(timer);
    log(`[cut after ${after} ms] status ${proc.signalCode ?? status}: ${out}${err}`);
    return { out, err, killed: proc.signalCode !== null };
}
const shown = (id: string) => JSON.parse(ws(B, "show", id).out.trim().split("\n")[0]).memories as number;

// The first workspace is read in whole, to know how long an import of this size runs.
const firstFile = await source(`${PFX}-0`);
const whole = op(B, importArgs(`${PFX}-0`, firstFile));
row(`a workspace of ${PUTS} puts: ${ws(A, "export", `${PFX}-0`, ["--to", `${S}/files/run6-scratch-${Date.now()}.jsonl`]).out.trim()}`);
row(`the whole import on b: status ${whole.status}, ${whole.ms} ms: ${whole.out.trim()}`);
let [equal, unequal, kills, stops, stuck] = [0, 0, 0, 0, 0];
for (let trial = 1; trial <= TRIALS; trial++) {
    const id = `${PFX}-${trial}`;
    const path = await source(id);
    const how = trial % 6 === 0 ? "daemon" : trial % 2 ? "one kill" : "two kills";
    const notes: string[] = [];
    if (how === "daemon") {
        const proc = Bun.spawn([CMD, ...importArgs(id, path)], { env: envOf(B), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
        await Bun.sleep(Math.round(100 + random() * whole.ms * 0.8));
        const stopped = op(B, ["stop"]);
        const [out, err, status] = await Promise.all([new Response(proc.stdout).text(), new Response(proc.stderr).text(), proc.exited]);
        notes.push(`stop: ${stopped.out.includes('"ok":true')}; the import said: status ${status}: ${(out + err).trim().slice(0, 160)}`);
        startRoot(B);
        stops += 1;
    } else {
        for (let n = 0; n < (how === "one kill" ? 1 : 2); n++) {
            const after = Math.round(30 + random() * whole.ms * 0.9);
            const ended = await cut(id, path, after);
            kills += ended.killed ? 1 : 0;
            notes.push(`${ended.killed ? "killed" : "ended by itself"} after ${after} ms, ${shown(id)} memories stand`);
        }
    }
    let last = op(B, importArgs(id, path));
    for (let again = 0; last.status !== 0 && again < 20; again++) {
        notes.push(`the same command: status ${last.status}: ${(last.out + last.err).trim().slice(0, 200)}`);
        await Bun.sleep(1000);
        last = op(B, importArgs(id, path));
    }
    if (last.status !== 0) stuck += 1;
    ws(B, "archive", id);
    const back = `${S}/files/run6-${id}-from-b.jsonl`;
    const exported = ws(B, "export", id, ["--to", back]);
    ws(B, "restore", id);
    const same = exported.status === 0 && readFileSync(path).equals(readFileSync(back));
    same ? (equal += 1) : (unequal += 1);
    row(`trial ${trial} (${how}): ${notes.join("; ")}; the same command then: status ${last.status} ${last.out.trim()}; b's export equal to a's file: ${same} (${readFileSync(path).length} bytes, sha256 ${sha256(readFileSync(path)).slice(0, 12)})`);
}
row(`${TRIALS} trials: ${kills} kills of the import's process, ${stops} stops of the daemon under an import; b's export equal to a's file in ${equal}, not equal in ${unequal}; an import that never reached done: ${stuck}`);
writeFileSync(`${OUT}/run6-table.txt`, rows.join("\n") + "\n");
say("run 6 ended");
