// Seat h525: four made-up cases, word for word, under a principal of their own: one record by two roads; the record
// changed behind the index; the record is gone at the remote; and a Find with no candidate. Each is asked of the
// gateway it is run on. Run: bun cases.ts <program> <principal> [NAME=VALUE ...]
import { Gateway } from "./lib";
const [program, principal, ...rest] = process.argv.slice(2);
const extra = Object.fromEntries(rest.map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const gateway = new Gateway(program, extra);
const bound = await gateway.bind(principal, `${principal}-cases`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const handle = bound.handle;
let n = 0;
const say = async (note: string, request: any) => {
    const [got, ms] = await gateway.send(request);
    console.log(`\n${note}`);
    console.log(`> ${JSON.stringify(request).replace(handle, "H")}`);
    console.log(`< ${JSON.stringify(got)}`);
    return [got, ms];
};
const refer = (key: string, revision: number, fields: string[]) => ({ write: { request_id: `w${++n}`, handle, source: "host_references", write_id: `${principal}-w${n}`, deadline_ms: 5000, refer: { key, revision, order: 1, fields } } });
const find = (query: string, limit: number, candidates?: any[]) => ({ find: { request_id: `f${++n}`, handle, query, sources: ["memory", "host_records", "host_references"], limit, deadline_ms: 5000, ...(candidates ? { candidates } : {}) } });
const ALL = ["host_records"];
console.log(`gateway: ${program} ${JSON.stringify(extra)}; principal ${principal}`);
await say("The index: three tickets of the tracker as the host handed them in yesterday.", refer("ticket/41", 6, ["quillfeather ticket 41", "state: open"]));
await say("", refer("ticket/42", 2, ["quillfeather ticket 42", "state: open"]));
await say("", refer("ticket/43", 1, ["quillfeather ticket 43", "state: open"]));
const live41 = { source: ALL[0], key: "ticket/41", revision: 7, fields: ["quillfeather ticket 41", "state: closed", "closed by Dana after the fix"] };
await say("c1. One record by two roads: the host fetched ticket 41 for this question and sends it; the index holds it too. Limit 2.", find("quillfeather", 2, [live41]));
await say("c2. The record changed behind the index: the question asks for open tickets; ticket 41 is closed, and the host sent that. Limit 2.", find("quillfeather open", 2, [live41]));
await say("c3. The record is gone at the remote: the host's fetch of ticket 43 failed for this reader, and it says so by a candidate with no field. Limit 4.", find("quillfeather", 4, [live41, { source: ALL[0], key: "ticket/43", revision: 1, fields: [] }]));
await say("c4. The host has nothing live for this question and says so by an empty list. Limit 3.", find("quillfeather", 3, []));
const log = await gateway.end();
console.log(`\nThe gateway's log, its last lines:\n${log.trim().split("\n").slice(-5).join("\n")}`);
