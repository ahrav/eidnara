/**
 * Outside seat h271: the prototype's rule on sentences the seat did not write. The sixty memories and twenty-four
 * questions of `tests/fixture-production-search.test.ts` are read from that file's text; each memory is taken once
 * as a note and once as a person's own statement.
 *
 *   bun outside-h271/shares-fixture.ts
 *
 * It prints how many of the 3,540 ordered pairs of two different memories the rule would take for a restatement (a
 * fact of the project wrongly kept for one person), the highest share among them, and how many of the questions,
 * which ask for a memory in other words, it takes for a restatement of their memory.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";

const source = readFileSync(join(import.meta.dir, "../tests/fixture-production-search.test.ts"), "utf8");
const literal = (name: string): string => {
    const start = source.indexOf(" = [", source.indexOf(`const ${name}`)) + 3;
    return source.slice(start, source.indexOf("\n];", start) + 2);
};
const MEMORIES = new Function(`return ${literal("MEMORIES")}`)() as string[];
const QUESTIONS = new Function(`return ${literal("QUESTIONS")}`)() as [string, number][];

const words = (text: string): Set<string> =>
    new Set(
        (text.replace(/^(?:User stated|Relayed text): /, "").toLowerCase().match(/[\p{L}\p{N}]+(?:'s)?/gu) ?? [])
            .map((word) => word.replace(/'s$/, "").replace(/s$/, ""))
            .filter((word) => word.length >= 3),
    );
const judge = (note: string, statement: string): { share: number; carried: number; kept: boolean } => {
    const own = words(statement);
    const carried = [...own].filter((word) => words(note).has(word)).length;
    const share = own.size === 0 ? 0 : carried / own.size;
    return { share, carried, kept: carried >= 3 && share >= 0.5 };
};

let pairs = 0;
let kept = 0;
let top = { share: 0, note: "", statement: "" };
for (const [i, note] of MEMORIES.entries()) {
    for (const [j, statement] of MEMORIES.entries()) {
        if (i === j) continue;
        pairs += 1;
        const verdict = judge(note, statement);
        if (verdict.kept) kept += 1;
        if (verdict.share > top.share) top = { share: verdict.share, note, statement };
    }
}
console.log(`memories ${MEMORIES.length}, questions ${QUESTIONS.length}`);
console.log(`pairs of two different memories: ${pairs}; taken for a restatement: ${kept}`);
console.log(`highest share among them: ${top.share.toFixed(2)}\n  note:      ${top.note}\n  statement: ${top.statement}`);
const asked = QUESTIONS.map(([question, target]) => judge(question, MEMORIES[target] as string));
console.log(`questions taken for a restatement of their memory: ${asked.filter((verdict) => verdict.kept).length} of ${asked.length}`);
console.log(`shares of the questions: ${asked.map((verdict) => verdict.share.toFixed(2)).join(" ")}`);
const same = MEMORIES.filter((memory) => judge(memory, memory).kept).length;
console.log(`memories taken for a restatement of themselves: ${same} of ${MEMORIES.length}`);
