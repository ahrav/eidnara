import { writeFileSync } from "node:fs";
const kanji = "桜"; // 3 bytes of UTF-8, 1 UTF-16 unit
const emoji = "🚀"; // 4 bytes of UTF-8, 2 UTF-16 units
const bytes = (s: string) => new TextEncoder().encode(s).length;
const q = (label: string, query: string) => ({ label: `${label} (${bytes(query)} bytes, ${query.length} units, ${[...query].length} scalars)`, find: { query } });
const cand = (label: string, fields: string[], key = "k-1") => ({
    label: `${label} (fields ${fields.map(bytes).reduce((a, b) => a + b, 0)} bytes, ${fields.join("").length} units; key ${bytes(key)} bytes)`,
    find: { query: "桜サーバー", sources: ["host_records"], candidates: [{ source: "host_records", key, revision: 1, fields }] },
});
const requests = [
    q("query ascii 4096", "a".repeat(4096)),
    q("query ascii 4097", "a".repeat(4097)),
    q("query kanji 1365 +1 ascii", kanji.repeat(1365) + "a"),
    q("query kanji 1366", kanji.repeat(1366)),
    q("query emoji 1024", emoji.repeat(1024)),
    q("query emoji 1024 +1 ascii", emoji.repeat(1024) + "a"),
    cand("candidate kanji field 1365 +1", ["桜サーバー" + kanji.repeat(1360) + "a"]),
    cand("candidate kanji field 1366", ["桜サーバー" + kanji.repeat(1361)]),
    cand("candidate key kanji 170 +2 ascii", ["桜サーバー"], kanji.repeat(170) + "ab"),
    cand("candidate key kanji 171", ["桜サーバー"], kanji.repeat(171)),
];
writeFileSync(process.argv[2] as string, JSON.stringify(requests));
