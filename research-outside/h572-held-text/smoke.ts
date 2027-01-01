// Outside seat h572: the first run of the rig. A holder reads three records, a second gateway corrects one and
// retires one, the holder asks other things, and then reads its three pairs again.
import { bound, endDaemon, startedDaemon, buildOf } from "./rig";

const root = await startedDaemon(`smoke-${process.pid}`);
try {
    const holder = await bound(root, "ws-smoke", "alice", true);
    const other = await bound(root, "ws-smoke", "alice");
    const pairs = [];
    for (const word of ["orchard", "harbor", "granary"]) {
        const put = await holder.put(`The ${word} gate opens at dawn`);
        pairs.push({ key: put.answer.key as string, revision: put.answer.revision as number });
    }
    const first = [];
    for (const pair of pairs) first.push((await holder.read(pair.key, pair.revision)).answer.outcome);
    const corrected = await other.correct(pairs[0].key, pairs[0].revision, "The orchard gate opens at dusk");
    const retired = await other.retire(pairs[1].key, pairs[1].revision);
    const between = [];
    between.push((await holder.find("granary", 5)).line);
    between.push((await holder.read(pairs[2].key, pairs[2].revision)).line.slice(0, 200));
    between.push((await holder.find("lighthouse", 5)).line);
    const again = [];
    for (const pair of pairs) again.push((await holder.read(pair.key, pair.revision)).line.slice(0, 200));
    console.log(JSON.stringify({ build: buildOf(), pairs, first, corrected: corrected.answer, retired: retired.answer,
        between, told: holder.told, again }, null, 1));
    await holder.close();
    await other.close();
} finally {
    endDaemon(root);
}
