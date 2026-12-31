// Outside seat h459: the state files that are too long to write by hand.
import { writeFileSync } from "node:fs";
const dir = process.argv[2] ?? ".";
const readers = { ada: null };
const base = [
    { key: "crane-rota", revision: 5, text: "the harbor crane is serviced on friday" },
    { key: "tide-table", revision: 3, text: "the harbor tide turns at nine" },
];
// c14: three records out of the contract's bounds beside the two of the plain state.
writeFileSync(`${dir}/st-c14.json`, JSON.stringify({
    records: [
        ...base,
        { key: `crane-${"k".repeat(507)}`, revision: 1, text: "the harbor crane has a key of 513 bytes" },
        { key: "crane-old", revision: 9007199254740992, text: "the harbor crane has a revision of 2^53" },
        { key: "crane-long", revision: 1, text: `the harbor crane ${"x".repeat(4096)}` },
    ],
    readers, all: true,
}));
// c15: 1,025 records. c15b: 1,024 records, the bound itself.
const many = (count: number) => Array.from({ length: count }, (_, n) => ({ key: `berth-${String(n).padStart(4, "0")}`, revision: 1, text: `the harbor crane at berth ${n}` }));
writeFileSync(`${dir}/st-c15.json`, JSON.stringify({ records: many(1025), readers, all: true }));
writeFileSync(`${dir}/st-c15b.json`, JSON.stringify({ records: many(1024), readers, all: true }));
// c31: forty records of two terms beside the three memories: which are shown at the cut of 32.
writeFileSync(`${dir}/st-c31.json`, JSON.stringify({ records: many(40), readers, all: true }));
