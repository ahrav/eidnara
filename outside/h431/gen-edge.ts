// Seat h431: a Find that lacks `deadline_ms`, at 65,536 and at 65,537 bytes of line, the length made by its candidates' fields.
import { writeFileSync } from "node:fs";
const bind = { bind: { request_id: "b1", versions: [1, 2], workspace: "ws-o34", principal: "dana", host_session: "h431-s10", sources: ["memory", "host_records"], operations: ["find", "read"] } };
const handle = "0".repeat(64); // the bound handle is 64 bytes too, so "$H" is replaced by as many
function line(id: string, bytes: number): string {
    const make = (last: number) => JSON.stringify({ find: { request_id: id, handle: "$H", query: "quillfeather", sources: ["memory", "host_records"], limit: 3, candidates: [...Array.from({ length: 16 }, (_, n) => ({ source: "host_records", key: `p${n}`, revision: 1, fields: ["x".repeat(4000)] })), { source: "host_records", key: "last", revision: 1, fields: ["x".repeat(last)] }] } });
    const base = make(0).replace("$H", handle).length;
    const made = make(bytes - base);
    console.log(id, made.replace("$H", handle).length, "bytes");
    return made;
}
const text = `{"args":["gateway"],"lines":[${JSON.stringify(bind)},${line("no-deadline-at-65536-bytes", 65536)},${line("no-deadline-at-65537-bytes", 65537)}]}`;
writeFileSync("specs/s10.json", text);
