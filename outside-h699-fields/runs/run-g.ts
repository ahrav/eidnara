// run-g.ts: after tovik marked the project's note stale in Pi: what the gateway answers of it to each person (host2.sh).
import { Gateway } from "./gw";
const OPS = ["find", "read", "write", "capture", "infer"];
const mapped = { workspace: "ws-roads", directory: "/data/tsw/tmp/h699.wuYfzp/proj2", existing_project: true };
const mirel = await Gateway.bind("mirel", { versions: [1, 2], principal: "mirel", host_session: "g-m4", operations: OPS, ...mapped });
const old = await Gateway.bind("reader-v1", { versions: [1], principal: "reader", host_session: "g-r4", operations: ["find", "read"], ...mapped });
for (const who of [mirel, old]) {
    const found = await who.find("cq03");
    for (const result of found.results ?? []) await who.read(result.key, result.revision);
}
await mirel.close();
await old.close();
