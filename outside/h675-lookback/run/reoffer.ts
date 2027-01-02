// A side run: the same part, handed in again behind the erase (a host that replays its transcript).
// usage: bun reoffer.ts <host_session>
import { Gateway, sleep } from "./gw.ts";
import { scripted } from "./model.ts";
const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
const S1 = "Deploys to the harbor cluster always go through the quexalimb gate before noon.";
const session = process.argv[2] ?? "s1";
const gw = new Gateway("a", `${R}/instrument/reoffer-${session}.jsonl`);
await gw.bind("ws-harbor", "ana", session, ["find", "read", "write", "capture", "infer"]);
console.log("offer of the same part again:", JSON.stringify(await gw.call("capture", { offer: { parts: [{ id: "m1", by: "user", text: S1 }] } })));
let handed = false;
for (let asked = 0; asked < 16 && !handed; asked++) {
    const work = await gw.call("capture", { work: {} });
    if (work.outcome === "work") {
        handed = true;
        console.log("work was handed out; prompt:", work.prompt.slice(0, 400));
        if (process.argv[3] === "answer") console.log("result:", JSON.stringify(await gw.call("capture", { result: { work_id: work.work_id, output: scripted(work) } })));
        else console.log("result (cancelled):", JSON.stringify(await gw.call("capture", { result: { work_id: work.work_id, outcome: "cancelled" } })));
    } else await sleep(500);
}
if (!handed) console.log("no work was handed out in 8 seconds (idle)");
await sleep(1000);
console.log("find quexalimb:", JSON.stringify((await gw.call("find", { query: "quexalimb", sources: ["memory"], limit: 8 })).results));
console.log("exit", await gw.close());
