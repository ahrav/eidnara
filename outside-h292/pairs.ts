// h292: pairs (a person's own statement, a statement of a wider shelf on the question) in which the own one stands
// ahead, in the round-robin order of writing (root A) and in the reversed order (root D: the person's first, the
// organization's last in each round).
import { readFileSync } from "node:fs";
import { S } from "./gw";
import { PEOPLE, QUESTIONS } from "./world";
const load = (f: string) => JSON.parse(readFileSync(`${S}/runs/${f}.json`, "utf8"));
const pairs = (run: string, who: string) => {
    const out = new Set<string>();
    const r = load(run);
    for (const q of QUESTIONS) {
        const got: string[] = r.rows.find((x: any) => x.question === q.id).results.map((x: any) => x.id);
        const wider = q.about.filter((id) => PEOPLE[who].may.includes(id) && !id.startsWith("P"));
        for (const p of got.filter((id) => id.startsWith("P"))) for (const w of wider) if (got.includes(w) && got.indexOf(p) < got.indexOf(w)) out.add(`${q.id}:${who}:${p}>${w}`);
    }
    return out;
};
for (const limit of ["l10", "l3"]) {
    const a = new Set([...pairs(`ada-${limit}-narrow`, "ada"), ...pairs(`ben-${limit}-narrow`, "ben")]);
    const d = new Set([...pairs(`adaD-${limit}`, "ada"), ...pairs(`benD-${limit}`, "ben")]);
    const both = [...a].filter((x) => d.has(x));
    console.log(`${limit}: pairs with the person's own statement ahead: first order ${a.size}, reversed order ${d.size}, in both ${both.length}`);
    console.log(`  only in the first order: ${[...a].filter((x) => !d.has(x)).join(" ") || "none"}`);
    console.log(`  only in the reversed order: ${[...d].filter((x) => !a.has(x)).join(" ") || "none"}`);
    console.log(`  in both: ${both.join(" ") || "none"}`);
}
