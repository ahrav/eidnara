// Seat h451: the first Finds at limit 2 that round-robin answers from one source alone and least-served from both.
import { readFileSync } from "node:fs";
const load = (run: string) => readFileSync(`/home/tsw/research/outside/runs/${run}.jsonl`, "utf8").split("\n").filter((l) => l.length > 0).slice(1).map((l) => JSON.parse(l));
const [rr, ls] = [load("proto-rr-a"), load("proto-ls-a")];
let shown = 0;
for (let at = 0; at < rr.length && shown < 4; at++) {
    if (rr[at].limit !== 2) continue;
    const of = (line: any) => new Set(line.answer.results.map((r: any) => r.source)).size;
    if (of(rr[at]) === 1 && of(ls[at]) === 2) {
        console.log(rr[at].q, rr[at].order);
        shown += 1;
    }
}
