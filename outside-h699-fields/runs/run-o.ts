// run-o.ts: run-n in one order, with a part of its own (p31). "offer": hand the sentence in and ask for no work.
// "work": ask for the work under the same host session and hand it back `cancelled`.
import { Gateway, sleep } from "./gw";
const OPS = ["find", "read", "write", "capture", "infer"];
const mapped = { workspace: "ws-roads", directory: "/data/tsw/tmp/h699.wuYfzp/proj2", existing_project: true };
const mirel = await Gateway.bind("mirel", { versions: [1, 2], principal: "mirel", host_session: "g-o", operations: OPS, ...mapped });
if (process.argv[2] === "offer") {
    await mirel.capture({ offer: { parts: [{ id: "p31", by: "user", text: "Name each branch after its ticket cq14." }] } });
} else {
    for (let tries = 0; tries < 4; tries += 1) {
        const work = await mirel.capture({ work: {} }, true);
        console.log(`work: ${JSON.stringify({ outcome: work.outcome, holds_cq14: String(work.prompt ?? "").includes("cq14"), holds_cq13: String(work.prompt ?? "").includes("cq13") })}`);
        if (work.outcome === "work") {
            await mirel.capture({ result: { work_id: work.work_id, outcome: "cancelled" } });
            break;
        }
        await sleep(400);
    }
}
await mirel.close();
