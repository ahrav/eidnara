// h292: part 2 of the table: the same ten questions by road.
import { readFileSync } from "node:fs";
import { S } from "./gw";
import { PEOPLE, QUESTIONS } from "./world";
const load = (f: string) => JSON.parse(readFileSync(`${S}/runs/${f}.json`, "utf8"));
const line = { ada: load("ada-l10-narrow"), ben: load("ben-l10-narrow") };
const v1 = { ada: load("ada-v1-l10"), ben: load("ben-v1-l10") };
const tools = load("tools-shelves");
const plugin = load("plugin-road");
const out: string[] = [];
for (const who of ["ada", "ben"] as const) {
    out.push(`\n### ${who === "ada" ? "Ada" : "Ben"}\n`);
    out.push("| Q | should | line mode v2, one Find | line mode v1, one Find | tool mode, one call a server | Pi `eidnara_search` |" + (who === "ada" ? " OpenCode `eidnara_search` |" : ""));
    out.push("| --- | --- | --- | --- | --- | --- |" + (who === "ada" ? " --- |" : ""));
    for (const q of QUESTIONS) {
        const should = q.about.filter((id) => PEOPLE[who].may.includes(id));
        const l = line[who].rows.find((r: any) => r.question === q.id).results.map((r: any) => r.id);
        const o = v1[who].rows.find((r: any) => r.question === q.id).results.map((r: any) => r.id);
        const t = tools[who].rows.find((r: any) => r.question === q.id);
        const p = plugin.rows.find((r: any) => r.question === q.id);
        const tcell = Object.entries(t.per as Record<string, string[]>).map(([n, ids]) => `${n}: ${ids.join(" ") || "none"}`).join("; ");
        const cells = [q.id, should.join(" ") || "none", l.join(" ") || "none", o.join(" ") || "none", tcell, (who === "ada" ? p.pi_ada : p.pi_ben).join(" ") || "none"];
        if (who === "ada") cells.push(p.opencode_ada.join(" ") || "none");
        out.push(`| ${cells.join(" | ")} |`);
    }
}
// should-statements that each road returned, over the ten questions
const tally = (who: "ada" | "ben", got: (qid: string) => string[]) => {
    let should = 0;
    let came = 0;
    for (const q of QUESTIONS) {
        const s = q.about.filter((id) => PEOPLE[who].may.includes(id));
        should += s.length;
        came += s.filter((id) => got(q.id).includes(id)).length;
    }
    return `${came} of ${should}`;
};
for (const who of ["ada", "ben"] as const) {
    out.push(`\n${who}: statements that should have come back and did, over ten questions: line mode v2 ${tally(who, (q) => line[who].rows.find((r: any) => r.question === q).results.map((r: any) => r.id))}; line mode v1 ${tally(who, (q) => v1[who].rows.find((r: any) => r.question === q).results.map((r: any) => r.id))}; tool mode, all servers ${tally(who, (q) => Object.values(tools[who].rows.find((r: any) => r.question === q).per as Record<string, string[]>).flat())}; tool mode, the one server of the project ${tally(who, (q) => tools[who].rows.find((r: any) => r.question === q).per.memory)}; Pi ${tally(who, (q) => plugin.rows.find((r: any) => r.question === q)[who === "ada" ? "pi_ada" : "pi_ben"])}${who === "ada" ? `; OpenCode ${tally(who, (q) => plugin.rows.find((r: any) => r.question === q).opencode_ada)}` : ""}`);
}
console.log(out.join("\n"));
