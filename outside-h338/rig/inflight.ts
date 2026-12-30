// A Find in flight when the `end` of its slow alias is written: three lines written back to back, the answers read in order.
import { readFileSync } from "node:fs";
import { ALIASES, Gateway, ORDERS, REACH, WORDS, shown, SCR } from "./shelves";

const root = "big50";
const store = { root, label: new Map<string, string>(JSON.parse(readFileSync(`${SCR}/out/${root}-labels.json`, "utf8"))), pairs: new Map() };
const aun = await Gateway.bound(root, "proj", "aun", ["memory", ...ALIASES], REACH);
for (let i = 0; i < 200; i++) {
    const warm = await aun.find(WORDS, ORDERS.middle, 8, 5000);
    if ((warm.answer.sources ?? []).every((s: any) => s.outcome === "complete")) break;
    await Bun.sleep(50);
}
const find = (id: string) => ({ find: { request_id: id, handle: aun.handle, query: WORDS, sources: ORDERS.middle, limit: 8, deadline_ms: 5000 } });
const from = performance.now();
aun.write(find("ahead"));
aun.write({ end: { request_id: "end", handle: aun.handle, source: "team" } });
aun.write(find("behind"));
for (let i = 0; i < 3; i++) {
    const line = JSON.parse((await aun.line())!);
    const at = (performance.now() - from).toFixed(1);
    if (line.outcome) console.log(`${at} ms ${JSON.stringify(line)}`);
    else {
        const seen = shown(store, line);
        console.log(`${at} ms ${line.request_id}: results=${JSON.stringify(seen.results)} reports=${JSON.stringify(seen.reports)}`);
    }
}
console.log("exit", await aun.close());
