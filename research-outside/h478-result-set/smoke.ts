// Outside seat h478: the first run of the rig. Prints each answer whole, so the shapes are on record.
import { bound, endDaemon, startedDaemon } from "./rig";

const root = await startedDaemon("c-smoke");
try {
    const g = await bound(root, "ws-smoke", "p-1");
    const show = (what: string, called: { answer: unknown; ms: number; sent: number; received: number }) =>
        console.log(`${what}: ${JSON.stringify(called.answer)} [${called.ms.toFixed(2)} ms, ${called.sent}+${called.received} B]`);
    const a = await g.put("the harbor opens at six");
    show("put a", a);
    const b = await g.put("the harbor master is Ilse");
    show("put b", b);
    const c = await g.put("ferries leave the pier hourly");
    show("put c", c);
    show("find harbor", await g.find("harbor", 5));
    show("read a", await g.read(a.answer.key, a.answer.revision));
    const a2 = await g.correct(a.answer.key, a.answer.revision, "the harbor opens at seven");
    show("correct a", a2);
    show("read a at the old revision", await g.read(a.answer.key, a.answer.revision));
    show("find harbor behind the correction", await g.find("harbor", 5));
    show("retire b", await g.retire(b.answer.key, b.answer.revision));
    show("read b", await g.read(b.answer.key, b.answer.revision));
    show("find harbor behind the retire", await g.find("harbor", 5));
    show("find with no term", await g.find("", 5));
    console.log(`gateway exit ${await g.close()}`);
    console.log(g.log.join("").trim());
} finally {
    endDaemon(root);
}
