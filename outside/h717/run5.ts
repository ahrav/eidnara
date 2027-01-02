// h717 run 5: a host's write sent again behind a hand-over. A put under one write_id on data root a; the workspace is
// handed to data root b under the same id; the host sends the same put again there, as the contract has it for an answer
// that it did not get.
import { writeFileSync } from "node:fs";
import { OUT, S, say, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";

const TAG = process.env.H717_TAG ?? "run5";
transcriptTo(`${TAG}-transcript.log`);
const [A, B] = ["a", "b"];
for (const root of [A, B]) startRoot(root);
const ID = process.env.H717_W ?? "ws-31";
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const out = (ran: { out: string; err: string; status: number; ms: number }) => `status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 400)}`;
const content = { category: "FACT", summary: "replaymark the pilot boat is moored at berth nine", rationale: "" };
const put = (session: Session, id: string, write_id: string, what = content) =>
    session.ask("write", id, { source: "memory", write_id, deadline_ms: 5000, put: { content: what } });

const first = await Session.open(A, ID, "ana", `a-replay-${TAG}`);
const written = await put(first, "p-1", "h717-replay-0001");
row(`a: put under write_id h717-replay-0001: ${written.raw}`);
row(`a: the same put again: ${(await put(first, "p-2", "h717-replay-0001")).raw}`);
row(`a: archive: ${out(ws(A, "archive", ID))}`);
const file = `${S}/files/run5-${ID}.jsonl`;
row(`a: export: ${out(ws(A, "export", ID, ["--to", file]))}`);
row(`b: import: ${out(ws(B, "import", ID, ["--from", file, "--principal", "ana=ana"]))}`);
const second = await Session.open(B, ID, "ana", `b-replay-${TAG}`);
const found = await second.find("f-1", "replaymark pilot");
row(`b: Find of the text: ${found.raw}`);
for (const n of [1, 2, 3]) row(`b: the same put (same write_id, same content), send ${n}: ${(await put(second, `p-b${n}`, "h717-replay-0001")).raw}`);
row(`b: the same write_id with another text: ${(await put(second, "p-b4", "h717-replay-0001", { ...content, summary: "replaymark the pilot boat is moored at berth ten" })).raw}`);
const fresh = await put(second, "p-b5", "h717-replay-0002");
row(`b: a put under a fresh write_id: ${fresh.raw}`);
const after = await second.find("f-2", "replaymark pilot");
row(`b: Find of the text behind the sends: ${after.val.results.length} results`);
const key = written.val.key;
const corrected = await second.ask("write", "c-1", { source: "memory", write_id: "h717-replay-0003", deadline_ms: 5000, correct: { key, revision: 1, content: { ...content, summary: "replaymark the pilot boat is moored at berth eleven" } } });
row(`b: a correct of the imported record by the key that a gave: ${corrected.raw}`);
row(`b: show: ${ws(B, "show", ID).out.trim()}`);
await first.close();
await second.close();
const log = Bun.file(`${OUT}/gw-b-replay-${TAG}.err`);
row(`b: the gateway's log lines of the three sends: ${(await log.text()).split("\n").filter((line) => line.includes("p-b")).join(" | ")}`);
writeFileSync(`${OUT}/${TAG}-table.txt`, rows.join("\n") + "\n");
say("run 5 ended");
