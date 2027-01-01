// Seat h525: holds every answer of every run against the client rules that need no model: at most the limit asked,
// no two results of one source and key, one report for each source of the Find, and no result of a source that
// reports `denied` or `unavailable`. Run: bun audit.ts [later]
import { readdirSync, readFileSync } from "node:fs";
import { HOME } from "./lib";
let finds = 0, over = 0, twice = 0, reports = 0, forbidden = 0, twiceAcross = 0;
const words = new Map<string, number>();
const letter: Record<string, string> = { memory: "m", host_records: "h", host_references: "r" };
// The runs of drive.ts. With the word `later` the runs made behind the result table's first part (the deadline's two and the
// recheck of the times), without it the ones made ahead of it. The runs of repair.ts and gone.ts have other lines.
const later = process.argv[2] === "later";
const isLater = (name: string) => name.endsWith("-dl10.jsonl") || name.startsWith("recheck-");
for (const file of readdirSync(`${HOME}/runs`).filter((name) => name.endsWith(".jsonl") && !name.startsWith("repair") && !name.startsWith("gone-") && name !== "smoke.jsonl" && isLater(name) === later)) {
    for (const text of readFileSync(`${HOME}/runs/${file}`, "utf8").trim().split("\n").slice(1)) {
        const line = JSON.parse(text);
        finds += 1;
        if (line.res.length > line.asked) over += 1;
        const pairs = line.res.map((tag: string) => tag.slice(0, tag.lastIndexOf("@")));
        if (new Set(pairs).size !== pairs.length) twice += 1;
        const keys = line.res.filter((tag: string) => !tag.startsWith("m:")).map((tag: string) => tag.slice(2, tag.lastIndexOf("@")));
        if (new Set(keys).size !== keys.length) twiceAcross += 1;
        const named = line.cov.map((report: string) => report.split(":")[0]);
        if (new Set(named).size !== named.length) reports += 1;
        for (const report of line.cov) {
            const [source, outcome, gap, freshness] = report.split(":");
            words.set(`${source} ${outcome}${gap ? ` ${gap}` : ""}${freshness ? ` ${freshness}` : ""}`, (words.get(`${source} ${outcome}${gap ? ` ${gap}` : ""}${freshness ? ` ${freshness}` : ""}`) ?? 0) + 1);
            if ((outcome === "denied" || outcome === "unavailable") && line.res.some((tag: string) => tag.startsWith(`${letter[source]}:`))) forbidden += 1;
        }
    }
}
console.log(`${finds} Finds of every run: ${over} with more results than the limit asked, ${twice} with two results of one source and key, ${reports} with a source reported twice, ${forbidden} with a result of a source that reports denied or unavailable; ${twiceAcross} with one key under two sources`);
for (const [word, times] of [...words].sort()) console.log(`  ${times}  ${word}`);
