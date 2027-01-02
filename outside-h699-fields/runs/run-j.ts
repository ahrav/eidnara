// run-j.ts: what a `write_id` tells one person of another's write, against the contract's sentence
// "`write_id_reused` tells of a write of the same principal and workspace alone." (host.sh)
import { Gateway } from "./gw";
const OPS = ["find", "read", "write"];
const ws = "ws-h699-j";
const alice = await Gateway.bind("alice", { versions: [1, 2], workspace: ws, principal: "alice", host_session: "j-a", operations: OPS });
const bob = await Gateway.bind("bob", { versions: [1, 2], workspace: ws, principal: "bob", host_session: "j-b", operations: OPS });
const elsewhere = await Gateway.bind("alice-elsewhere", { versions: [1, 2], workspace: `${ws}-other`, principal: "alice", host_session: "j-a", operations: OPS });
const put = (summary: string) => ({ put: { content: { category: "PROJECT_RULES", summary, rationale: "" } } });
await alice.write(put("The harbor opens at six zu01."), "shared-write-id-1");
await alice.write(put("The harbor opens at six zu01."), "shared-write-id-1");
await alice.write(put("The harbor opens at seven zu01."), "shared-write-id-1");
await bob.write(put("The harbor opens at six zu01."), "shared-write-id-1");
await bob.write(put("The harbor opens at eight zu01."), "shared-write-id-1");
await elsewhere.write(put("The harbor opens at nine zu01."), "shared-write-id-1");
await alice.find("zu01");
for (const who of [alice, bob, elsewhere]) await who.close();
