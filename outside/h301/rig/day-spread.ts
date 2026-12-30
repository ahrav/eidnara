// Seat h301: the spread of the day's means between two runs of one build.
//   bun outside/h301/rig/day-spread.ts <records a.json> <records b.json>
import { readFileSync } from "node:fs";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Rec = Record<string, any>;
const a = JSON.parse(readFileSync(process.argv[2] as string, "utf8")) as Rec[];
const b = JSON.parse(readFileSync(process.argv[3] as string, "utf8")) as Rec[];
for (const harness of ["pi", "opencode"]) {
    let worstPerson = 0;
    let worstEidnara = 0;
    let worstCell = "";
    let cells = 0;
    let within2 = 0;
    for (const r of a.filter((x) => x.harness === harness)) {
        const o = b.find((x) => x.cell === r.cell);
        if (!o || r.day.turns === 0 || o.day.turns === 0) continue;
        cells += 1;
        const person = Math.abs(r.day.person - o.day.person) / Math.max(1, r.day.person);
        const eidnara = r.day.eidnara === 0 ? 0 : Math.abs(r.day.eidnara - o.day.eidnara) / r.day.eidnara;
        if (person <= 0.02 && eidnara <= 0.02) within2 += 1;
        if (person > worstPerson) {
            worstPerson = person;
            worstCell = `${r.cell} ${r.day.person} against ${o.day.person}`;
        }
        worstEidnara = Math.max(worstEidnara, eidnara);
    }
    console.log(`${harness}: ${cells} cells with answered turns in both runs; the day's mean tokens of the person and of Eidnara within 2 percent in ${within2}; largest difference of the person's mean ${(100 * worstPerson).toFixed(1)} percent (${worstCell}), of Eidnara's ${(100 * worstEidnara).toFixed(1)} percent`);
}
