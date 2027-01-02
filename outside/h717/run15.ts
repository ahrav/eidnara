// h717 run 15: sixteen host sessions of two workspaces are bound on one data root, the number that the README says a
// daemon serves; then each of the operator's commands on a third workspace is run, then once more with one session closed.
import { writeFileSync } from "node:fs";
import { OUT, S, linesOf, op, say, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";

transcriptTo("run15-transcript.log");
const A = "a";
startRoot(A);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const out = (ran: { out: string; err: string; status: number; ms: number }) => `status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).split("\n")[0].slice(0, 230)}`;
const SUBJECT = process.env.H717_W ?? "ws-14";
const file1 = `${OUT}/run1-file1.jsonl`;
const twinFile = `${S}/files/proto2-twin-a-behind.jsonl`;
const key = JSON.parse(linesOf(twinFile)[1]).object_id as string;
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];
const sessions: Session[] = [];
for (let n = 1; n <= 24; n++) {
    const session = await Session.open(A, n % 2 ? "ws-2" : "ws-12", `guest${n}`, `a-r15-${n}`);
    if (!session.bound.handle) {
        row(`session ${n}: ${JSON.stringify(session.bound)}`);
        break;
    }
    sessions.push(session);
}
row(`${sessions.length} host sessions of ws-2 and ws-12 are bound at once on data root a`);
const acts: [string, () => ReturnType<typeof op>][] = [
    ["workspace show", () => ws(A, "show", SUBJECT)],
    ["workspace archive", () => ws(A, "archive", SUBJECT)],
    ["workspace export", () => ws(A, "export", SUBJECT, ["--to", `${S}/files/run15-${Date.now()}.jsonl`])],
    ["workspace restore", () => ws(A, "restore", SUBJECT)],
    ["workspace erase-record", () => ws(A, "erase-record", SUBJECT, ["--key", key])],
    ["workspace import (into ws-97)", () => ws(A, "import", "ws-97", ["--from", file1, ...PEOPLE])],
    ["workspace delete-memory (of ws-97)", () => ws(A, "delete-memory", "ws-97")],
    ["search status", () => op(A, ["search", "status"])],
    ["gateway --seed", () => op(A, ["gateway", "--seed", JSON.stringify({ workspace: "ws-96", existing_project: false, write: { put: { name: `n-${Date.now()}`, memory: { category: "FACT", summary: "busymark a seeded note", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } })])],
    ["status", () => op(A, ["status"])],
];
for (const [name, run] of acts) row(`with ${sessions.length} sessions bound, ${name}: ${out(run())}`);
row(`a Find of the first of the sessions meanwhile: ${(await sessions[0].find("f-1", "tmark harbor")).val.sources?.[0]?.outcome}`);
await sessions.pop()!.close();
await Bun.sleep(300);
for (const [name, run] of acts) row(`with ${sessions.length} sessions bound, ${name}: ${out(run())}`);
for (const session of sessions) await session.close();
writeFileSync(`${OUT}/run15-table.txt`, rows.join("\n") + "\n");
say("run 15 ended");
process.exit(0);
