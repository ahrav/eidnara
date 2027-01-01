// Cell B1 of outside seat h536: forty records, thirty-five deleted while memory is off; how many Finds and retires
// stand between a reader and the five that are left, where the host pays what it owes only as a Find names it.
import { Rec, cutoff, findLine, referLine, retireLine, setConfig, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const OFF = '{ "memory": { "enabled": false } }\n';
const ON = '{ "memory": { "enabled": true } }\n';
const rec = new Rec("B1-thirty-five-deleted-while-off");
const ws = `b1-${Date.now()}`;
setConfig(rec, ON);
const a = await open(rec, "A", ws);
for (let i = 0; i < 40; i++) {
    await a.gw.ask(referLine(a.h, `wid-refer-${i}`, `docs/item-${i}`, 1, 1, [`harbor item ${i}`]), cutoff(5000));
}
await a.gw.close();
setConfig(rec, OFF);
const b = await open(rec, "B", ws);
const live = new Set<string>();
const denied: string[] = [];
for (let i = 0; i < 40; i++) {
    if (i % 8 === 0) {
        live.add(`docs/item-${i}`);
        continue;
    }
    denied.push(word(await b.gw.ask(retireLine(b.h, `wid-retire-${i}`, `docs/item-${i}`, 1), cutoff(5000))));
}
await b.gw.close();
setConfig(rec, ON);
rec.note(`why: "Records the host owns", "Where its fetch took a result out and the host retired the reference for it, the host asks the same Find again once those retires are settled, a bounded number of times of its own choosing, until a Find's results all pass or it returns none"`);
const c = await open(rec, "C", ws);
const rounds: string[] = [];
let retires = 0;
for (let round = 1; round <= 6; round++) {
    const found = await c.gw.ask(findLine(c.h, "harbor"), cutoff(5000));
    const results = (found.results as Array<{ key: string; revision: number }>) ?? [];
    const dead = results.filter((result) => !live.has(result.key));
    rounds.push(`Find ${round}: ${results.length} results, ${results.length - dead.length} of records that stand, ${dead.length} of deleted records; ${JSON.stringify(found.sources)}`);
    if (dead.length === 0) break;
    for (const result of dead) {
        const index = result.key.split("-")[1];
        const answer = await c.gw.ask(retireLine(c.h, `wid-retire-${index}`, result.key, 1), cutoff(5000));
        if (answer.outcome === "written") retires++;
    }
}
await c.gw.close();
const store = await truth(rec, ws, "harbor");
keep({
    cell: rec.cell,
    event: "forty records handed in; memory off; thirty-five deleted (their retires denied); memory on again; the host retires a deleted record's pair as a Find names it",
    steps: [`retires while off: ${denied.length}, all ${[...new Set(denied)].join("/")}`, ...rounds, `retires written behind the return: ${retires}`],
    stands_in_host: [...live].sort(),
    stands_in_store: Array.isArray(store) ? [...store].sort() : store,
    told: "denied 35 times; see the rounds",
    gap: "in part: denied names no cause; each round's report reads complete and stale",
    once: "yes",
    absent: "NO at the gateway's answer in the first rounds; see the counts",
});
