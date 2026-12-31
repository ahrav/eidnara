// Seat h431: the same spanning Find forty times on one binding and, by a second file, on a second gateway.
import { writeFileSync } from "node:fs";
const candidates = ["ticket/55", "ticket/41", "ticket/9", "ticket/100", "Ticket/7"].map((key, n) => ({ source: "host_records", key, revision: n + 1, fields: [n % 2 ? "quillfeather ticket" : "quillfeather"] }));
for (const id of ["s28", "s28b"]) {
    const bind = { bind: { request_id: "b1", versions: [1, 2], workspace: "ws-o34", principal: "dana", host_session: `h431-${id}`, sources: ["memory", "host_records"], operations: ["find", "read"] } };
    const lines = [bind, ...Array.from({ length: 40 }, (_, n) => ({ find: { request_id: `f${n}`, handle: "$H", query: "quillfeather ticket", sources: ["memory", "host_records"], limit: 6, deadline_ms: 5000, candidates } }))];
    writeFileSync(`specs/${id}.json`, JSON.stringify({ args: ["gateway"], lines }));
}
