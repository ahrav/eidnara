// h292: the contract's `write` on this build, as a host would first try to place a statement.
import { Gateway, S } from "./gw";
const gw = new Gateway("B", `${S}/runs/probe-w.transcript`);
const bound = await gw.send("bind", { versions: [1, 2], workspace: "lantern", principal: "ada", host_session: "probe-w", sources: ["memory"], operations: ["find", "read", "write"] });
console.log(`capabilities: ${JSON.stringify(bound.capabilities)}`);
console.log(`write put: ${JSON.stringify(await gw.send("write", { source: "memory", write_id: "h292-w-1", deadline_ms: 5000, put: { content: { category: "DECISION", summary: "probe write", rationale: "" } } }))}`);
await gw.close();
