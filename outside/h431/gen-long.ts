// Seat h431: one faulty candidate in a short line and in a long one.
import { writeFileSync } from "node:fs";
const bind = { bind: { request_id: "b1", versions: [1, 2], workspace: "ws-o34", principal: "dana", host_session: "h431-s09", sources: ["memory", "host_records"], operations: ["find", "read"] } };
const good = (n: number) => ({ source: "host_records", key: `ticket/${n}`, revision: 1, fields: [`quillfeather record ${n} with the text of an ordinary tracker entry, a title and a first line`] });
const find = (id: string, count: number, bad: object, more: object = {}) => ({ find: { request_id: id, handle: "$H", query: "quillfeather", sources: ["memory", "host_records"], limit: 3, deadline_ms: 5000, candidates: [...Array.from({ length: count }, (_, n) => good(n)), bad], ...more } });
const lines = [
    bind,
    find("long-key-among-300", 300, { ...good(9999), key: "k".repeat(513) }),
    find("long-key-among-600", 600, { ...good(9999), key: "k".repeat(513) }),
    find("repeated-key-among-300", 300, good(7)),
    find("repeated-key-among-600", 600, good(7)),
    find("text-revision-among-300", 300, { ...good(9999), revision: "1" }),
    find("text-revision-among-600", 600, { ...good(9999), revision: "1" }),
    find("no-fields-among-300", 300, { source: "host_records", key: "ticket/9999", revision: 1 }),
    find("no-fields-among-600", 600, { source: "host_records", key: "ticket/9999", revision: 1 }),
    find("limit-33-beside-600", 600, good(9999), { limit: 33 }),
];
writeFileSync("specs/s09.json", JSON.stringify({ args: ["gateway"], lines }));
for (const l of lines.slice(1)) console.log((l as any).find.request_id, JSON.stringify(l).length, "bytes");
