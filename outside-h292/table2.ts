// h292: the table of question by person from the runs' JSON files.
import { readFileSync } from "node:fs";
import { S } from "./gw";
import { PEOPLE, QUESTIONS, STATEMENTS } from "./world";

const load = (run: string) => JSON.parse(readFileSync(`${S}/runs/${run}.json`, "utf8"));
const shelf = new Map(STATEMENTS.map((s) => [s.id, s.shelf]));
const cols: [string, string, string, string][] = [
    // label, person, run at limit 10, run at limit 32
    ["Ada (in the team)", "ada", process.argv[2] === "3" ? "ada-l3-narrow" : "ada-l10-narrow", "ada-l32-narrow"],
    ["Ben (outside the team)", "ben", process.argv[2] === "3" ? "ben-l3-narrow" : "ben-l10-narrow", "ben-l32-narrow"],
    ["Cy (other organization, own data root)", "cy", "cyZ-l10", "cyZ-l10"],
    ["Cy (other organization, bound on Acme's root)", "cy", "cyA-l10", "cyA-l32"],
];
const counts = { cells: 0, allShould: 0, leaked: 0, results: 0, noAuthor: 0, ahead: 0, inPlace: 0, reachedAll: 0 };
const lines: string[] = [];
const aheadCases: string[] = [];
for (const [label, who, run10, run32] of cols) {
    const person = PEOPLE[who];
    const r10 = load(run10);
    const r32 = load(run32);
    lines.push(`\n### ${label}: run ${run10} (limit 10), ${run32} (limit 32); sources ${JSON.stringify(r10.sources)}\n`);
    lines.push("| Q | should (about and authorized) | came back at limit 10, with place | missing at limit 10 | not authorized and came back | other results | shelves that answered | no `author` |");
    lines.push("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const q of QUESTIONS) {
        const row10 = r10.rows.find((r: any) => r.question === q.id);
        const row32 = r32.rows.find((r: any) => r.question === q.id);
        const got: string[] = row10.results.map((r: any) => r.id);
        const got32: string[] = row32.results.map((r: any) => r.id);
        const should = q.about.filter((id) => person.may.includes(id));
        const came = should.filter((id) => got.includes(id)).map((id) => `${id}#${got.indexOf(id) + 1}`);
        const missing = should.filter((id) => !got.includes(id)).map((id) => (got32.includes(id) ? `${id} (below the cut, #${got32.indexOf(id) + 1} of ${got32.length})` : `${id} (no term matched)`));
        const leaked = got.filter((id) => !person.may.includes(id));
        const others = got.filter((id) => !q.about.includes(id) && person.may.includes(id));
        const shelves = [...new Set(got.map((id) => shelf.get(id)))];
        const noAuthor = row10.results.filter((r: any) => !r.find_provenance?.author).map((r: any) => r.id);
        counts.cells++;
        if (missing.length === 0) counts.allShould++;
        counts.leaked += leaked.length;
        counts.results += got.length;
        counts.noAuthor += noAuthor.length;
        if (row10.reports.every((r: any) => r.outcome === "complete")) counts.reachedAll++;
        // a personal statement ahead of, or in place of, a wider statement on the same question
        for (const p of got.filter((id) => id.startsWith("P"))) {
            const wider = should.filter((id) => !id.startsWith("P"));
            const behind = wider.filter((id) => got.includes(id) && got.indexOf(id) > got.indexOf(p));
            const absent = wider.filter((id) => !got.includes(id));
            if (behind.length > 0) {
                counts.ahead++;
                aheadCases.push(`${q.id} ${who} (${run10}): ${p}#${got.indexOf(p) + 1} (${q.about.includes(p) ? "on the question" : "off the question"}) ahead of ${behind.map((id) => `${id}#${got.indexOf(id) + 1}`).join(", ")}`);
            }
            if (absent.length > 0) {
                counts.inPlace++;
                aheadCases.push(`${q.id} ${who} (${run10}): ${p}#${got.indexOf(p) + 1} (${q.about.includes(p) ? "on the question" : "off the question"}) in the ten while ${absent.join(", ")} is below the cut or unmatched`);
            }
        }
        lines.push(`| ${q.id} | ${should.join(" ") || "none"} | ${came.join(" ") || "none"} | ${missing.join("; ") || "none"} | ${leaked.join(" ") || "none"} | ${others.join(" ") || "none"} | ${shelves.join(", ") || "none"} | ${noAuthor.join(" ") || "none"} |`);
    }
}
console.log(lines.join("\n"));
console.log(`\ncounts: ${JSON.stringify(counts)}`);
console.log(`\npersonal ahead or in place:\n${aheadCases.join("\n")}`);
