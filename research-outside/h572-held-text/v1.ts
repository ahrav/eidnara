// Outside seat h572: the member on a binding of version 1. A holder binds version 1 alone and lists `find`, `read`
// and the prototype's word; a writer of version 2 puts three records, corrects one and retires one behind the holder's
// Reads; the holder then sends a Find for a word no record holds.
//
// usage: bun v1.ts <out.json>
import { writeFileSync } from "node:fs";
import { Gateway, bound, buildOf, endDaemon, startedDaemon } from "./rig";

const [out] = process.argv.slice(2);
if (!out) throw new Error("usage: bun v1.ts <out.json>");
const root = await startedDaemon(`v1-${process.pid}`);
const record: any = { build: buildOf(), at: new Date().toISOString() };
try {
    const writer = await bound(root, "ws-v1", "alice");
    const holder = new Gateway(root);
    const bind = await holder.call("bind", { versions: [1], workspace: "ws-v1", principal: "alice", host_session: "s-v1",
        sources: ["memory"], operations: ["find", "read", "watch"] });
    record.bind = { version: bind.answer.version, capabilities: bind.answer.capabilities };
    holder.handle = bind.answer.handle;
    const pairs = [];
    for (const word of ["orchard", "harbor", "granary"]) {
        const put = await writer.put(`The ${word} gate opens at dawn`);
        pairs.push({ key: put.answer.key as string, revision: put.answer.revision as number });
    }
    record.reads = [];
    for (const pair of pairs) record.reads.push((await holder.read(pair.key, pair.revision)).answer.outcome);
    await writer.correct(pairs[0].key, pairs[0].revision, "The orchard gate opens at dusk");
    await writer.retire(pairs[1].key, pairs[1].revision);
    record.findBehindTheChanges = (await holder.find("lighthouse", 5)).line;
    await holder.close();
    await writer.close();
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
console.log(JSON.stringify(record));
