// run-n.ts: a typed sentence that a host handed in for mirel and that waits, against a drop of what waits that mirel
// types in Pi (host2.sh, the mapped project). Part "offer": hand the sentence in and ask for no work. Part "work": ask
// for the work under the same host session, and hand it back unread.
import { Gateway, sleep } from "./gw";
const OPS = ["find", "read", "write", "capture", "infer"];
const mapped = { workspace: "ws-roads", directory: "/data/tsw/tmp/h699.wuYfzp/proj2", existing_project: true };
const mirel = await Gateway.bind("mirel", { versions: [1, 2], principal: "mirel", host_session: "g-w", operations: OPS, ...mapped });
if (process.argv[2] === "offer") {
    await mirel.capture({ offer: { parts: [{ id: "p30", by: "user", text: "Prefer small commits over large ones cq13." }] } });
} else {
    for (let tries = 0; tries < 4; tries += 1) {
        const work = await mirel.capture({ work: {} }, true);
        console.log(`work: ${JSON.stringify({ outcome: work.outcome, prompt: work.prompt })}`);
        if (work.outcome === "work") {
            await mirel.capture({ result: { work_id: work.work_id, outcome: "cancelled" } });
            break;
        }
        await sleep(400);
    }
}
await mirel.close();
