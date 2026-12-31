// Outside seat h478: the word of a state names no store. Two data roots with a daemon each hold a workspace of one
// name for one principal. A host holds a result with its state from the first store and then sends the Find with
// that state to the second, in which the workspace holds another record and nothing of it changed behind the commit
// that the state names.
//
//   H478_SCRATCH=<scratch> bun other-store.ts <out.json>
import { writeFileSync } from "node:fs";
import { bound, endDaemon, startedDaemon } from "./rig";
import { pairsOf } from "./held";

const first = await startedDaemon("c-store-a");
const second = await startedDaemon("c-store-b");
const record: Record<string, unknown> = {};
try {
    // The second store: one record of the workspace early, then records of another workspace behind it.
    const theirs = await bound(second, "ws-shared-name", "p-1");
    record.second_store_put = (await theirs.put("the harbor of the second store opens at noon")).answer;
    // Its sources are published ahead of the records of the other workspace, so that every commit which names a row of
    // the workspace stands low in the second store's sequence.
    await new Promise((done) => setTimeout(done, 15000));
    const filler = await bound(second, "ws-filler", "p-9");
    for (let at = 0; at < 20; at++) await filler.put(`a filler of the second store, entry ${at}`);
    // The first store: three records of the workspace.
    const writer = await bound(first, "ws-shared-name", "p-1");
    for (const summary of ["harbor fees are paid monthly", "the harbor master is Ilse", "the harbor opens at six"]) {
        await writer.put(summary);
    }
    // The daemons' own commits behind the puts land ahead of the host's Find.
    await new Promise((done) => setTimeout(done, 15000));
    const host = await bound(first, "ws-shared-name", "p-1");
    const found = await host.find("harbor", 2, { expected_state: "" });
    record.first_store_find = found.answer;
    const state: string = found.answer.state;
    await host.close();
    const moved = await bound(second, "ws-shared-name", "p-1");
    const asked = await moved.find("harbor", 2, { expected_state: state });
    record.second_store_answer_to_the_first_stores_state = asked.answer;
    const fresh = await moved.find("harbor", 2);
    record.second_store_new_find = fresh.answer;
    const read = await moved.read(pairsOf(found)[0].key, pairsOf(found)[0].revision);
    record.second_store_read_of_the_held_pair = read.answer;
    const unchanged = asked.answer.sources.every((report: any) => report.outcome === "unchanged");
    console.log(`the first store's Find: ${JSON.stringify(pairsOf(found))}, state ${state}`);
    console.log(`the second store, asked with that state: ${unchanged ? "unchanged" : "a whole answer"}`);
    console.log(`the second store's new Find: ${JSON.stringify(pairsOf(fresh))}`);
    console.log(`the second store's Read of the first held pair: ${JSON.stringify(read.answer)}`);
    for (const gateway of [theirs, filler, writer, moved]) await gateway.close();
} finally {
    endDaemon(first);
    endDaemon(second);
}
writeFileSync(process.argv[2] ?? "other-store.json", JSON.stringify(record, null, 1) + "\n");
