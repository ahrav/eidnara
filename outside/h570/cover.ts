// Seat h570: what a level index of permitted metadata covers of the remote's own matches. For each question, the
// records of the remote at the questions' instant that hold a term of the question in their title or state (what a
// reference may carry, so what the level index can give) against those that hold one in the title, the state or the
// content (what the remote's own search over the record would give). No gateway: the corpus and the model of the terms.
// Run: bun cover.ts
import { T1, copyAt, count, docTerms, liveFields, questions, records, type Copy } from "./lib";
const live: Copy[] = records.map((record) => copyAt(record, T1)).filter((copy): copy is Copy => copy !== null);
const meta = live.map((copy) => copy.meta);
const whole = live.map(liveFields);
let withAny = 0, short = 0, none = 0, byMeta = 0, byWhole = 0;
const shares: number[] = [];
const families: Record<string, { asked: number; short: number }> = {};
for (const question of questions) {
    const terms = docTerms(question.query);
    let a = 0, b = 0;
    for (let at = 0; at < live.length; at++) {
        if (count(meta[at], terms) > 0) a += 1;
        if (count(whole[at], terms) > 0) b += 1;
    }
    const family = (families[question.family] ??= { asked: 0, short: 0 });
    family.asked += 1;
    if (b === 0) continue;
    withAny += 1;
    byMeta += a;
    byWhole += b;
    shares.push(a / b);
    if (a < b) { short += 1; family.short += 1; }
    if (a === 0) none += 1;
}
shares.sort((x, y) => x - y);
console.log(`${live.length} records at the questions' instant; ${questions.length} questions, ${withAny} with a matching record in the remote`);
console.log(`in ${short} of these the remote holds a matching record that a level index of titles and states cannot give; in ${none} the index can give none of them`);
console.log(`matching records: ${byWhole} by title, state or content; ${byMeta} of them by title or state (${(100 * byMeta / byWhole).toFixed(1)}%); the median question's share ${(100 * shares[shares.length >> 1]).toFixed(1)}%`);
console.log(`by family: ${Object.entries(families).map(([name, one]) => `${name} ${one.short} of ${one.asked}`).join(", ")}`);
