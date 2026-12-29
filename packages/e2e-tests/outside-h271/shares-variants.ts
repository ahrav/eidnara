/**
 * Outside seat h271: the rule of the prototype under four settings (words of three or four letters and more, a share
 * of one half or six tenths), on the repository's sixty memories and twenty-four questions and on the seat's forty notes.
 *
 *   bun outside-h271/shares-variants.ts
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { NOTES, PREFS } from "./lib";
const source = readFileSync(join(import.meta.dir, "../tests/fixture-production-search.test.ts"), "utf8");
const literal = (name: string): string => {
    const start = source.indexOf(" = [", source.indexOf(`const ${name}`)) + 3;
    return source.slice(start, source.indexOf("\n];", start) + 2);
};
const MEMORIES = new Function(`return ${literal("MEMORIES")}`)() as string[];
const QUESTIONS = new Function(`return ${literal("QUESTIONS")}`)() as [string, number][];
for (const minLen of [3, 4]) {
    for (const threshold of [0.5, 0.6]) {
        const words = (text: string): Set<string> =>
            new Set(
                (text.replace(/^(?:User stated|Relayed text): /, "").toLowerCase().match(/[\p{L}\p{N}]+(?:'s)?/gu) ?? [])
                    .map((word) => word.replace(/'s$/, "").replace(/s$/, ""))
                    .filter((word) => word.length >= minLen),
            );
        const kept = (note: string, statement: string): boolean => {
            const own = words(statement);
            const carried = [...own].filter((word) => words(note).has(word)).length;
            return carried >= 3 && own.size > 0 && carried / own.size >= threshold;
        };
        let fp = 0;
        const which: string[] = [];
        for (const [i, note] of MEMORIES.entries())
            for (const [j, statement] of MEMORIES.entries())
                if (i !== j && kept(note, statement)) {
                    fp += 1;
                    which.push(`${i}->${j}`);
                }
        const q = QUESTIONS.filter(([question, target]) => kept(question, MEMORIES[target] as string)).length;
        const mine = (form: string): number =>
            NOTES.filter((note) => note.form === form).filter((note) => PREFS.some((pref) => kept(note.text, `User stated: ${pref.text}`))).length;
        console.log(
            `words of ${minLen}+ letters, share ${threshold}: fixture pairs kept ${fp} of 3540 (${which.join(" ")}), questions ${q} of 24; the seat's notes kept: as typed ${mine("verbatim")}, close ${mine("close")}, loose ${mine("loose")}, facts ${mine("control")}`,
        );
    }
}
