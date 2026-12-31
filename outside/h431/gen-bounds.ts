// Seat h431: the candidates' bounds, each passed by one, written as case files.
import { writeFileSync } from "node:fs";
const bind = (id: string) => ({ bind: { request_id: "b1", versions: [1, 2], workspace: "ws-o34", principal: "dana", host_session: `h431-${id}`, sources: ["memory", "host_records"], operations: ["find", "read"] } });
const find = (id: string, candidates: unknown, more: object = {}) => ({ find: { request_id: id, handle: "$H", query: "quillfeather", sources: ["memory", "host_records"], limit: 3, deadline_ms: 5000, candidates, ...more } });
const entry = (n: number, fields: string[] = ["quillfeather record"]) => ({ source: "host_records", key: `ticket/${n}`, revision: 1, fields });
const many = (count: number) => Array.from({ length: count }, (_, n) => entry(n));
const lines = [
    bind("s08"),
    find("at-1024-entries", many(1024)),
    find("at-1025-entries", many(1025)),
    find("fields-4096-bytes", [entry(1, ["quillfeather " + "a".repeat(4096 - 13)])]),
    find("fields-4097-bytes", [entry(1, ["quillfeather " + "a".repeat(4097 - 13)])]),
    find("fields-16", [entry(1, Array.from({ length: 16 }, () => "quillfeather"))]),
    find("fields-17", [entry(1, Array.from({ length: 17 }, () => "quillfeather"))]),
    find("key-512-bytes", [{ ...entry(1), key: "k".repeat(512) }]),
    find("key-513-bytes", [{ ...entry(1), key: "k".repeat(513) }]),
    find("revision-2^53-1", [{ ...entry(1), revision: 9007199254740991 }]),
    find("revision-2^53", ["REV"]),
    find("limit-33", many(2), { limit: 33 }),
];
const text = JSON.stringify({ args: ["gateway"], lines }).replace('["REV"]', '[{"source":"host_records","key":"ticket/1","revision":9007199254740992,"fields":["quillfeather record"]}]');
writeFileSync("specs/s08.json", text);
