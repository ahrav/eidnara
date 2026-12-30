// Seat h339: the rows whose people's words differ between two playings, numbers and ids masked: bun cmp.ts <a> <b>
import { readFileSync } from "node:fs";
import { S } from "./lib";
const [a = "s", b = "c"] = process.argv.slice(2);
const read = (tag: string) => new Map(readFileSync(`${S}/out/saw-${tag}.jsonl`, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l) as { row: string; saw: string; same: boolean | null }).map((r) => [r.row, r] as const));
const mask = (t: string): string => t.replace(/mem_[0-9a-f]{32}/g, "mem").replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, "uuid").replace(/\/h-[a-z0-9]+-/g, "/h-").replace(/\/w\/[a-z0-9]+\//g, "/w/").replace(/read at [^)"]*/g, "read at").replace(/\d+/g, "#");
const [x, y] = [read(a), read(b)];
for (const [row, one] of x) {
    const two = y.get(row);
    if (!two) console.log(row, "only in", a);
    else if (one.same !== two.same || mask(one.saw) !== mask(two.saw)) console.log(`${row} [${one.same} -> ${two.same}]\n  ${a}: ${one.saw.slice(0, 700)}\n  ${b}: ${two.saw.slice(0, 700)}`);
}
