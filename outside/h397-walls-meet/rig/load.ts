// A working neighbour: organization <i> sends Finds through one bound gateway for <seconds> seconds and prints
// how many it was answered. Research rig of the outside seat h397.
import { type Arrangement, Gateway, bind, find, namesOf, orgEnv, variant } from "./rig.ts";

const [set, arr, i, name, seconds] = process.argv.slice(2);
const v = variant(name);
const { root, names } = namesOf(arr as Arrangement, Number(i));
const g = new Gateway(v, orgEnv(set, root, v));
const bound = await bind(g, names);
let answered = 0;
let foreign = 0;
const mine = new RegExp(`org${String(i).padStart(4, "0")}mk`);
if (bound.answer.handle !== undefined) {
    const until = performance.now() + Number(seconds) * 1000;
    while (performance.now() < until) {
        const found = await find(g, bound.answer.handle, "vault ledger");
        if ((found.answer.results ?? []).length > 0) answered++;
        void mine;
    }
}
await g.close();
console.log(JSON.stringify({ org: Number(i), answered, bound: bound.answer.handle !== undefined, refusal: bound.answer.refusal }));
