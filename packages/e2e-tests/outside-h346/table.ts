#!/usr/bin/env bun
/**
 * Outside seat h346: one table a run from the rows that a driver of this directory wrote. A cell says in how many of
 * the phase's requests behind the taking back a word of the shared knowledge stood, and in which places.
 *
 *     bun packages/e2e-tests/outside-h346/table.ts <rows.tsv>...
 */
import { readFileSync } from "node:fs";
import { basename } from "node:path";

for (const file of process.argv.slice(2)) {
    const [head, ...lines] = readFileSync(file, "utf8").trim().split("\n");
    const names = (head as string).split("\t");
    const rows = lines.map((line) => Object.fromEntries(line.split("\t").map((cell, at) => [names[at], cell])));
    const behind = rows.filter((row) => row.revoke === "behind");
    const phases = [...new Set(behind.map((row) => row.phase as string))];
    const words = [...new Set(rows.flatMap((row) => (row.words === "none" ? [] : (row.words as string).split(" ").map((cell) => cell.split("=")[0] as string))))];
    console.log(`\n### ${basename(file, ".rows.tsv")}: ${rows.length} requests, ${behind.length} behind the taking back\n`);
    console.log(`| word | ${phases.map((phase) => `${phase} (${behind.filter((row) => row.phase === phase).length})`).join(" | ")} | all |`);
    console.log(`|---|${phases.map(() => "---").join("|")}|---|`);
    for (const word of words) {
        const cell = (of: typeof behind): string => {
            const holding = of.filter((row) => (row.words as string).split(" ").some((entry) => entry.startsWith(`${word}=`)));
            if (holding.length === 0) return "0";
            const places = new Set(holding.flatMap((row) => ((row.words as string).split(" ").find((entry) => entry.startsWith(`${word}=`)) as string).split("=")[1]?.split("+") ?? []));
            return `${holding.length}: ${[...places].join(", ")}`;
        };
        console.log(`| ${word} | ${phases.map((phase) => cell(behind.filter((row) => row.phase === phase))).join(" | ")} | ${cell(behind).split(":")[0]} of ${behind.length} |`);
    }
}
