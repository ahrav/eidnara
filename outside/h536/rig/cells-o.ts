// Cell R7 of outside seat h536: a hand-in at the highest order, then a retire, then the record made anew.
import { Rec, cutoff, referLine, retireLine, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const K = "docs/plan-7";
const MAX = 9007199254740991;
const rec = new Rec("R7-hand-in-at-the-highest-order");
const ws = `r7-${Date.now()}`;
const a = await open(rec, "A", ws);
const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, MAX, ["harbor plan"]), cutoff(5000));
const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7, 5000, MAX), cutoff(5000));
const anew = await a.gw.ask(referLine(a.h, "wid-refer-2", K, 8, MAX, ["harbor plan"]), cutoff(5000));
const over = await a.gw.ask(referLine(a.h, "wid-refer-3", K, 8, MAX + 1, ["harbor plan"]), cutoff(5000));
await a.gw.close();
const store = await truth(rec, ws, "harbor");
keep({
    cell: rec.cell,
    event: "a hand-in at the highest order (2^53-1), a retire, and the record made anew under the same key",
    steps: [
        `refer order 2^53-1 -> ${word(first)}`,
        `retire -> ${word(retired)}`,
        `refer of the new record at order 2^53-1 -> ${JSON.stringify(anew)}`,
        `refer at order 2^53 -> ${JSON.stringify(over)}`,
    ],
    stands_in_host: [`${K}@8`],
    stands_in_store: store,
    told: "missing; malformed_request",
    gap: "yes: the words missing and malformed_request",
    once: Array.isArray(store) && store.length === 1 ? "yes" : "NO: no order is left above the one that stands retired, so no refer of this key can be written for this principal in this workspace",
    absent: "n/a",
});
