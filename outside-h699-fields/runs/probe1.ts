// probe1.ts: hand in one typed sentence under alice and print the work that the build hands back, whole.
import { writeFileSync } from "node:fs";
import { Gateway, sleep } from "./gw";

const OPS = ["find", "read", "write", "capture", "infer"];
const alice = await Gateway.bind("alice", { versions: [1, 2], workspace: "ws-h699", principal: "alice", host_session: "a-1", operations: OPS });
await alice.capture({ offer: { parts: [{ id: "p1", by: "user", text: "I review pull requests only in the morning, before nine zq01." }] } });
for (let tries = 0; tries < 20; tries += 1) {
    const work = await alice.capture({ work: {} }, true);
    if (work.outcome === "work") {
        writeFileSync("/data/tsw/tmp/h699.wuYfzp/run/work1.json", JSON.stringify(work, null, 1));
        console.log(`work: work_id ${work.work_id}, system ${work.system.length} bytes, prompt ${work.prompt.length} bytes, max_output_tokens ${work.max_output_tokens}, lease_ms ${work.lease_ms}`);
        console.log("---- system ----\n" + work.system);
        console.log("---- prompt ----\n" + work.prompt);
        // Hand the piece back unread, so that a later run can lease it again.
        await alice.capture({ result: { work_id: work.work_id, outcome: "cancelled" } });
        break;
    }
    console.log(`work: ${JSON.stringify(work)}`);
    await sleep(500);
}
await alice.close();
