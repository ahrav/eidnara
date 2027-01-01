// Seat h525: one record by two roads, word for word. Run: bun probe.ts <program> [NAME=VALUE ...]
import { Gateway } from "./lib";
const [program, ...rest] = process.argv.slice(2);
const extra = Object.fromEntries(rest.map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const gateway = new Gateway(program, extra);
const bound = await gateway.bind("h525-probe", "h525-probe-1", ["memory", "host_records", "host_references"], ["find", "read", "write"]);
console.log(JSON.stringify({ ...bound, handle: "(left out)" }));
const handle = bound.handle;
const say = async (request: any) => {
    const [got, ms] = await gateway.send(request);
    console.log(`> ${JSON.stringify(request).replace(handle, "H")}`);
    console.log(`< ${JSON.stringify(got)}  (${ms.toFixed(2)} ms)`);
    return got;
};
await say({ write: { request_id: "w1", handle, source: "host_references", write_id: "h525-probe-w1", deadline_ms: 5000, refer: { key: "ticket/41", revision: 6, order: 1, fields: ["quillfeather ticket 41", "state: open"] } } });
await say({ write: { request_id: "w2", handle, source: "host_references", write_id: "h525-probe-w2", deadline_ms: 5000, refer: { key: "ticket/42", revision: 2, order: 1, fields: ["quillfeather ticket 42", "state: open"] } } });
// The live copy of ticket 41 says it is closed; the index's copy says open.
await say({ find: { request_id: "f1", handle, query: "quillfeather open", sources: ["memory", "host_records", "host_references"], limit: 2, deadline_ms: 5000, candidates: [{ source: "host_records", key: "ticket/41", revision: 7, fields: ["quillfeather ticket 41", "state: closed", "closed by Dana after the fix"] }] } });
await say({ find: { request_id: "f2", handle, query: "quillfeather", sources: ["memory", "host_records", "host_references"], limit: 2, deadline_ms: 5000, candidates: [{ source: "host_records", key: "ticket/41", revision: 7, fields: ["quillfeather ticket 41", "state: closed", "closed by Dana after the fix"] }] } });
await say({ find: { request_id: "f3", handle, query: "quillfeather", sources: ["memory", "host_references", "host_records"], limit: 2, deadline_ms: 5000, candidates: [{ source: "host_records", key: "ticket/41", revision: 7, fields: ["quillfeather ticket 41", "state: closed", "closed by Dana after the fix"] }] } });
const log = await gateway.end();
console.log(log.split("\n").slice(-6).join("\n"));
