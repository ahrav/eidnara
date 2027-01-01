// Outside seat h499: the first run of the rig. A put, a Read, a correction on a second gateway and the Read behind it.
import { bound, endDaemon, startedDaemon } from "./rig";

const root = await startedDaemon(process.argv[2] ?? "smoke");
try {
    const a = await bound(root, "ws-smoke", "p-1");
    const b = await bound(root, "ws-smoke", "p-1");
    const put = await a.put("the harbor opens at six");
    console.log("put", put.line, put.ms.toFixed(2));
    const { key, revision } = put.answer;
    const read = await b.read(key, revision);
    console.log("read", read.line, read.ms.toFixed(2));
    const corrected = await a.correct(key, revision, "the harbor opens at seven");
    console.log("correct", corrected.line, corrected.ms.toFixed(2));
    const stale = await b.read(key, revision);
    console.log("read old pair", stale.line, stale.ms.toFixed(2));
    const fresh = await b.read(stale.answer.key, stale.answer.revision);
    console.log("read new pair", fresh.line, fresh.ms.toFixed(2));
    const withBasis = await a.put("the ferry leaves when the harbor opens", [{ key, revision }]);
    console.log("put with a basis", withBasis.line, withBasis.ms.toFixed(2));
    const found = await b.find("harbor", 5);
    console.log("find", found.line, found.ms.toFixed(2));
    await a.close();
    await b.close();
} finally {
    endDaemon(root);
}
