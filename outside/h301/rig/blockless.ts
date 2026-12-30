// Seat h301: the answered turns of a cell whose request went out with no rule in the memory block.
//   bun outside/h301/rig/blockless.ts <cell dir>
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Row = Record<string, any>;
/** The text of `path`, or of `path.gz` where the branch holds it packed. */
const text = (path: string): string => (existsSync(path) ? readFileSync(path, "utf8") : gunzipSync(readFileSync(`${path}.gz`)).toString("utf8"));
const lines = (path: string): Row[] => text(path).split("\n").filter((l) => l.length > 0).map((l) => JSON.parse(l) as Row);
const dir = process.argv[2] as string;
const answered = new Set(lines(join(dir, "turns.jsonl")).filter((t) => t.answered).map((t) => t.turn as number));
const last = new Map<number, Row>();
for (const r of lines(join(dir, "requests.jsonl"))) if (r.phase === "session" && r.kind === "main" && r.status === 200 && r.latest) last.set(r.turn, r);
const without = [...last.entries()].filter(([turn, r]) => answered.has(turn) && r.rulesInBlock === 0).map(([turn]) => turn);
const spans: string[] = [];
for (let i = 0; i < without.length; i += 1) {
    let j = i;
    while (j + 1 < without.length && without[j + 1] === (without[j] as number) + 1) j += 1;
    spans.push(i === j ? `${without[i]}` : `${without[i]}-${without[j]}`);
    i = j;
}
const notices = lines(join(dir, "ui.jsonl")).filter((u) => /do not fit this model/.test(JSON.stringify(u))).map((u) => u.turn);
console.log(`${dir.split("/").at(-1)}: ${without.length} of ${answered.size} answered turns without a rule in the block (turns ${spans.join(", ") || "-"}); notices at turns ${notices.join(", ") || "-"}`);
