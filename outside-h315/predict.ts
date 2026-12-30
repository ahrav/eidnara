// Says, without the product, which generated cases of L02 reach the condition of the planted fault: more than 512
// records hold a term of the question, and the best 32 by terms and age hold one that is not among the newest 512.
// usage: bun predict.ts <size> <first seed> <count>
import { Rng, STOP } from "./gen";
import { LAWS_A } from "./laws1";
import { asciiTerms, held } from "./world";

const [size, first, count] = process.argv.slice(2).map(Number) as [number, number, number];
const law = LAWS_A.find((entry) => entry.id.startsWith("L02"));
if (!law) throw new Error("no L02");
for (let seed = first; seed < first + count; seed++) {
    const c = law.gen(new Rng(seed), size);
    const terms = asciiTerms(c.q, STOP);
    const holding = c.ops
        .map((op, at) => ({ at, n: op.t === "put" ? held(op.rec, terms) : 0 }))
        .filter((entry) => entry.n > 0)
        .reverse();
    const best = [...holding].sort((x, y) => y.n - x.n || y.at - x.at).slice(0, 32);
    const firstPage = new Set(holding.slice(0, 512).map((entry) => entry.at));
    const outside = best.filter((entry) => !firstPage.has(entry.at)).length;
    console.log(JSON.stringify({ seed, q: c.q, terms: terms.length, holding: holding.length, outside }));
}
