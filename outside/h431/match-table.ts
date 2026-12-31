// Seat h431: for each term of case s26, which memory and which live record the one Find returned.
import { readFileSync } from "node:fs";
const scratch = readFileSync("/home/tsw/research/outside/scratch-path", "utf8").trim();
const names: [string, string, string][] = JSON.parse(readFileSync("specs/s26.names.json", "utf8"));
const keys = readFileSync(`${scratch}/s26-keys.txt`, "utf8").trim().split("\n").map((l) => JSON.parse(l).object_id);
const nameOf = new Map(keys.map((key, n) => [key, names[n][0]]));
const answers = JSON.parse(readFileSync("cases/s26.answers.json", "utf8")).slice(1);
console.log("| the text held | the term asked | memory returned | live record returned | reports |\n| --- | --- | --- | --- | --- |");
let differ = 0;
answers.forEach((answer: any, n: number) => {
    const [name, text, term] = names[n];
    const memory = answer.results.filter((r: any) => r.source === "memory").map((r: any) => nameOf.get(r.key));
    const live = answer.results.filter((r: any) => r.source === "host_records").map((r: any) => r.key);
    const own = (list: string[]) => (list.includes(name) ? "yes" : "no") + (list.filter((x) => x !== name).length ? ` (and ${list.filter((x) => x !== name).join(", ")})` : "");
    if (memory.includes(name) !== live.includes(name)) differ += 1;
    console.log(`| ${name}: \`${text}\` | \`${term}\` | ${own(memory)} | ${own(live)} | ${answer.sources.map((s: any) => `${s.source} ${s.outcome} ${s.freshness ?? ""}`).join("; ")} |`);
});
console.log(`\nTerms for which the memory and the live record of the same text differ: ${differ} of ${answers.length}.`);
