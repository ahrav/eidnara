// run-k.ts: a typed sentence that waits, and who is handed it as work: the person who handed it in, under the same host
// session, and nobody else ("It holds no part handed in under another principal or host session"). (host.sh)
import { Gateway, sleep } from "./gw";
const OPS = ["find", "read", "write", "capture", "infer"];
const ws = "ws-h699-k";
const bind = (name: string, principal: string, host_session: string) => Gateway.bind(name, { versions: [1, 2], workspace: ws, principal, host_session, operations: OPS });
const alice = await bind("alice", "alice", "k-a");
await alice.capture({ offer: { parts: [{ id: "p1", by: "user", text: "Ship nothing on a Friday zv01." }] } });
await alice.close();
await sleep(500);
const bob = await bind("bob", "bob", "k-a");
const other = await bind("alice-other-session", "alice", "k-a2");
const elsewhere = await Gateway.bind("alice-elsewhere", { versions: [1, 2], workspace: `${ws}-other`, principal: "alice", host_session: "k-a", operations: OPS });
for (const who of [bob, other, elsewhere]) {
    for (let tries = 0; tries < 3; tries += 1) {
        await who.capture({ work: {} });
        await sleep(300);
    }
}
const again = await bind("alice-again", "alice", "k-a");
const work = await again.capture({ work: {} }, true);
console.log(`alice-again work: ${JSON.stringify({ outcome: work.outcome, prompt: work.prompt })}`);
if (work.outcome === "work") await again.capture({ result: { work_id: work.work_id, outcome: "cancelled" } });
for (const who of [bob, other, elsewhere, again]) await who.close();
