// Joins the runs' lines into the table of law by road. usage: bun table.ts <all.jsonl>...
import { readFileSync } from "node:fs";
import { ROADS } from "./frame";
import { LAWS_A } from "./laws1";
import { LAWS_B } from "./laws2";
import { LAWS_C } from "./laws3";
import { LAWS_D } from "./laws4";
import { LAWS_E } from "./laws5";
import { LAWS_F } from "./laws6";

const LAWS = [...LAWS_A, ...LAWS_B, ...LAWS_C, ...LAWS_D, ...LAWS_E, ...LAWS_F];

interface Line {
    law: string;
    road: string;
    size: number;
    seed: number;
    result: string;
    why?: string;
    shrunk?: { records: number; statements: number; why: string; case: { q: string } };
}

const lines: Line[] = [];
for (const path of process.argv.slice(2)) {
    for (const text of readFileSync(path, "utf8").split("\n")) if (text.trim()) lines.push(JSON.parse(text) as Line);
}
const sizes = [...new Set(lines.map((line) => line.size))].sort((a, b) => a - b);
console.log(`cases ${lines.length}; sizes ${sizes.join(", ")}; errors of the harness ${lines.filter((line) => line.result === "error").length}\n`);
console.log(`| Law | ${ROADS.join(" | ")} | largest store held |`);
console.log(`| --- | ${ROADS.map(() => "---").join(" | ")} | --- |`);
for (const law of LAWS) {
    const cells = ROADS.map((road) => {
        const mine = lines.filter((line) => line.law === law.id && line.road === road && line.result !== "error");
        if (mine.length === 0) return law.roads.includes(road) ? "0" : "n/a";
        const broken = mine.filter((line) => line.result === "broken").length;
        return `${mine.length} / ${broken}`;
    });
    const held = Math.max(0, ...lines.filter((line) => line.law === law.id && line.result === "holds").map((line) => line.size));
    console.log(`| ${law.id} | ${cells.join(" | ")} | ${held} |`);
}
console.log("\nEach cell: cases run / cases broken.\n");
for (const law of LAWS) {
    console.log(`- ${law.id}: ${law.title}. Follows from: ${law.doc}`);
    for (const road of ROADS) {
        const broken = lines.filter((line) => line.law === law.id && line.road === road && line.result === "broken");
        if (broken.length === 0) continue;
        const cut = broken.filter((line) => line.shrunk).sort((a, b) => (a.shrunk?.statements ?? 0) - (b.shrunk?.statements ?? 0))[0];
        const first = cut ?? (broken[0] as Line);
        const sizesBroken = [...new Set(broken.map((line) => line.size))].sort((a, b) => a - b).join(",");
        console.log(`  - ${road}: ${broken.length} broken (store sizes ${sizesBroken}); smallest: ${cut ? `${cut.shrunk?.records} record(s), ${cut.shrunk?.statements} statement(s)` : "not cut"}, repro \`--repro ${law.id.slice(0, 3)}:${road}:${first.size}:${first.seed}\`; ${(cut?.shrunk?.why ?? first.why ?? "").slice(0, 420)}`);
    }
}
