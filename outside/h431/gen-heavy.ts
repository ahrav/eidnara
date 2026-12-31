// Seat h431: large candidate lists beside short deadlines, and a list whose escaping passes the line bound.
import { writeFileSync } from "node:fs";
const bind = (id: string) => ({ bind: { request_id: "b1", versions: [1, 2], workspace: "ws-o34", principal: "dana", host_session: `h431-${id}`, sources: ["memory", "host_records"], operations: ["find", "read"] } });
const find = (id: string, candidates: unknown, deadline_ms: number) => ({ find: { request_id: id, handle: "$H", query: "quillfeather", sources: ["memory", "host_records"], limit: 8, deadline_ms, candidates } });
const big = (count: number, text: string) => Array.from({ length: count }, (_, n) => ({ source: "host_records", key: `ticket/${n}`, revision: 1, fields: [`quillfeather ${text}`] }));
const plain = "a".repeat(4096 - 13);
writeFileSync("specs/s23.json", JSON.stringify({ args: ["gateway"], answer_wait_ms: 20000, lines: [
    bind("s23"),
    find("1024x4096-deadline-5000", big(1024, plain), 5000),
    find("1024x4096-deadline-20", big(1024, plain), 20),
    find("1024x4096-deadline-5", big(1024, plain), 5),
    find("1024x4096-deadline-1", big(1024, plain), 1),
    find("100x4096-deadline-1", big(100, plain), 1),
    find("2-small-deadline-1", big(2, "x"), 1),
] }));
// 4,083 control bytes take 6 bytes each on the line: 1,024 such candidates are about 25 MB, past the bound of 16,777,216.
const control = "\u0001".repeat(4096 - 13);
writeFileSync("specs/s22.json", JSON.stringify({ args: ["gateway"], answer_wait_ms: 20000, lines: [
    bind("s22"),
    find("heavy-escaping-600", big(600, control), 5000),
    find("heavy-escaping-1024", big(1024, control), 5000),
    find("after-it", big(2, "x"), 5000),
] }));
