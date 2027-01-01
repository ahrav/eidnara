// Seat h495: how many records of a remote hold a term of a question, by the reference function's terms and by the
// build's (the document's rule), for each family of questions. No gateway is asked.
// Run: H495_CORPUS=<corpus> bun holds.ts
import { readFileSync } from "node:fs";
import { count, docTerms, refTerms } from "./terms";

const home = "/home/tsw/research/outside";
const corpusName = process.env.H495_CORPUS ?? "corpus";
const records: { key: string; text: string }[] = JSON.parse(readFileSync(`${home}/${corpusName}/records.json`, "utf8"));
const queries: { id: string; family: string; query: string }[] = JSON.parse(readFileSync(`${home}/${corpusName}/queries.json`, "utf8"));
const lowered = records.map((record) => record.text.toLowerCase());
const tally = new Map<string, { asked: number; differ: number; byRef: number[]; byDoc: number[]; over: number }>();
for (const query of queries) {
    const ref = refTerms(query.query), doc = docTerms(query.query);
    let byRef = 0, byDoc = 0;
    for (const text of lowered) {
        if (count(text, ref) > 0) byRef += 1;
        if (count(text, doc) > 0) byDoc += 1;
    }
    const cell = tally.get(query.family) ?? { asked: 0, differ: 0, byRef: [], byDoc: [], over: 0 };
    cell.asked += 1;
    if (ref.join(" ") !== doc.join(" ")) cell.differ += 1;
    cell.byRef.push(byRef);
    cell.byDoc.push(byDoc);
    if (byDoc > 1024) cell.over += 1;
    tally.set(query.family, cell);
}
const median = (values: number[]) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];
const mean = (values: number[]) => values.reduce((sum, value) => sum + value, 0) / values.length;
console.log(`${corpusName}: ${records.length} records`);
console.log("| family | questions | terms differ | records that hold a term of the reference function's, mean | median | of the build's, mean | median | questions whose build's terms more than 1,024 records hold |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const [family, cell] of tally) console.log(`| ${family} | ${cell.asked} | ${cell.differ} | ${mean(cell.byRef).toFixed(1)} | ${median(cell.byRef)} | ${mean(cell.byDoc).toFixed(1)} | ${median(cell.byDoc)} | ${cell.over} |`);
