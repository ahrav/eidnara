// Outside seat h572: the member for a pair held under an alias that a `reach` mapped, and behind an `end` of that alias.
// A holder binds workspace A with the sources `memory` and `shelf`, maps `shelf` to workspace B, and reads one record
// of A and two of B. A writer of B corrects one of them and a writer of A retires A's record; the holder's next answer
// is kept. The holder then ends `shelf`, the writer of B retires the other record, and the holder's next answer and a
// Read of that pair are kept.
//
// usage: bun alias.ts <out.json>
import { writeFileSync } from "node:fs";
import { Gateway, bound, buildOf, endDaemon, startedDaemon } from "./rig";

const [out] = process.argv.slice(2);
if (!out) throw new Error("usage: bun alias.ts <out.json>");
const root = await startedDaemon(`alias-${process.pid}`);
const record: any = { build: buildOf(), at: new Date().toISOString() };
try {
    const writerA = await bound(root, "ws-alias-a", "alice");
    const writerB = await bound(root, "ws-alias-b", "alice");
    const holder = new Gateway(root);
    const bind = await holder.call("bind", { versions: [2], workspace: "ws-alias-a", principal: "alice", host_session: "s-alias",
        sources: ["memory", "shelf"], operations: ["find", "read", "reach", "end", "watch"] });
    holder.handle = bind.answer.handle;
    record.reach = (await holder.call("reach", { handle: holder.handle, sources: [{ source: "shelf", workspace: "ws-alias-b" }] })).answer;
    const a1 = (await writerA.put("The tally book of A lies in the chest")).answer;
    const b1 = (await writerB.put("The tally book of B lies on the shelf")).answer;
    const b2 = (await writerB.put("The ink of B stands by the window")).answer;
    const readOf = (source: string, pair: any) =>
        holder.call("read", { handle: holder.handle, source, key: pair.key, revision: pair.revision, deadline_ms: 5000 });
    record.reads = [(await readOf("memory", a1)).answer.outcome, (await readOf("shelf", b1)).answer.outcome,
        (await readOf("shelf", b2)).answer.outcome];
    record.corrected = (await writerB.correct(b1.key, b1.revision, "The tally book of B lies in the drawer")).answer;
    record.retired = (await writerA.retire(a1.key, a1.revision)).answer;
    record.findBehindTheChanges = (await holder.find("lighthouse", 5)).line;
    record.end = (await holder.call("end", { handle: holder.handle, source: "shelf" })).answer;
    record.retiredBehindTheEnd = (await writerB.retire(b2.key, b2.revision)).answer;
    record.findBehindTheEnd = (await holder.find("lighthouse", 5)).line;
    record.readBehindTheEnd = (await readOf("shelf", b2)).line;
    record.pairs = { a1: { key: a1.key, revision: a1.revision }, b1: { key: b1.key, revision: b1.revision },
        b2: { key: b2.key, revision: b2.revision } };
    await holder.close();
    await writerA.close();
    await writerB.close();
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
console.log(JSON.stringify(record, null, 1));
