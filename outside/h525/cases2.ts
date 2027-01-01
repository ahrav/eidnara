// Seat h525: one made-up case more, c5, word for word: the host's own rule (ask for twice the limit, drop the
// references whose key it sent, cut) where the index's copies of records that changed fill the doubled answer.
// Six tickets stand in the index as open; four of them are closed now and the host sends them live; the reader asks
// for two open ones. Run: bun cases2.ts <program> <principal> [NAME=VALUE ...]
import { Gateway } from "./lib";
const [program, principal, ...rest] = process.argv.slice(2);
const extra = Object.fromEntries(rest.map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const gateway = new Gateway(program, extra);
const bound = await gateway.bind(principal, `${principal}-cases2`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const handle = bound.handle;
let n = 0;
const say = async (note: string, request: any) => {
    const [got] = await gateway.send(request);
    console.log(`\n${note}`);
    console.log(`> ${JSON.stringify(request).replace(handle, "H")}`);
    console.log(`< ${JSON.stringify(got)}`);
    return got;
};
console.log(`gateway: ${program} ${JSON.stringify(extra)}; principal ${principal}`);
for (let ticket = 1; ticket <= 6; ticket++) {
    await say(ticket === 1 ? "The index: six tickets as the host handed them in, each open then." : "", { write: { request_id: `w${++n}`, handle, source: "host_references", write_id: `${principal}-z${ticket}`, deadline_ms: 5000, refer: { key: `z/${ticket}`, revision: 1, order: 1, fields: [`zephyrine ticket ${ticket}`, "state: open"] } } });
}
const closed = [1, 2, 3, 4].map((ticket) => ({ source: "host_records", key: `z/${ticket}`, revision: 2, fields: [`zephyrine ticket ${ticket}`, "state: closed"] }));
const find = (limit: number) => ({ find: { request_id: `f${++n}`, handle, query: "zephyrine open", sources: ["memory", "host_records", "host_references"], limit, deadline_ms: 5000, candidates: closed } });
await say("c5a. The reader's limit is 2; tickets 1 to 4 are closed now and the host sends them live.", find(2));
const doubled = await say("c5b. The host's own rule: the same Find asked for twice the limit.", find(4));
const sent = new Set(closed.map((candidate) => candidate.key));
const cut = doubled.results.filter((result: any) => !(result.source === "host_references" && sent.has(result.key))).slice(0, 2);
console.log(`\nc5c. The host drops each reference whose key it sent and cuts at 2: ${JSON.stringify(cut)}`);
// c5d. The contract's own duty first: the host hands in again each record whose handed-in field no longer holds
// (the four closed tickets, at the next order), then keeps its rule.
if (process.argv.includes("--hand-in-again")) {
    for (const candidate of closed) {
        await say(candidate.key === "z/1" ? "c5d. The host hands the four closed tickets in again, at order 2, with the state they have now." : "", { write: { request_id: `w${++n}`, handle, source: "host_references", write_id: `${principal}-${candidate.key}-2`, deadline_ms: 5000, refer: { key: candidate.key, revision: 2, order: 2, fields: candidate.fields } } });
    }
    const again = await say("c5e. The doubled Find behind those hand-ins.", find(4));
    const cutAgain = again.results.filter((result: any) => !(result.source === "host_references" && sent.has(result.key))).slice(0, 2);
    console.log(`\nc5f. The host drops each reference whose key it sent and cuts at 2: ${JSON.stringify(cutAgain)}`);
}
await gateway.end();
