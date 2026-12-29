/**
 * Outside seat h271: the prototype's rule on notes that a model wrote. Each file named holds ten lines
 * `N | unasked: yes or no | CATEGORY | content`, the note a model said it would write with the memory tool for the
 * seat's Nth preference (given without its token). For each note: the share of the statement's words that it
 * carries, by the prototype's rule (words of three letters and more, one half) and by the stricter setting (four
 * letters, six tenths), and whether each takes the note for a restatement of that statement.
 *
 *   bun outside-h271/shares-model.ts <file> [<file> ...]
 */
import { readFileSync } from "node:fs";
import { PREFS } from "./lib";

const words = (text: string, least: number): Set<string> =>
    new Set(
        (text.replace(/^(?:User stated|Relayed text): /, "").toLowerCase().match(/[\p{L}\p{N}]+(?:'s)?/gu) ?? [])
            .map((word) => word.replace(/'s$/, "").replace(/s$/, ""))
            .filter((word) => word.length >= least),
    );
const judge = (note: string, statement: string, least: number, share: number): { share: number; kept: boolean } => {
    const own = words(statement, least);
    const carried = [...own].filter((word) => words(note, least).has(word)).length;
    const carriedShare = own.size === 0 ? 0 : carried / own.size;
    return { share: carriedShare, kept: carried >= 3 && carriedShare >= share };
};
/** The statement as capture stores it, without the seat's token. */
const statement = (n: number): string => `User stated: ${(PREFS[n] as (typeof PREFS)[number]).text.replace(/, token \w+\.$/, ".")}`;

for (const file of process.argv.slice(2)) {
    const lines = readFileSync(file, "utf8")
        .split("\n")
        .map((line) => /^\s*(\d+)\s*\|\s*unasked:\s*(\w+)\s*\|\s*(\w+)\s*\|\s*(.+)$/.exec(line))
        .filter((match) => match !== null);
    let keptLoose = 0;
    let keptStrict = 0;
    let unasked = 0;
    const categories = new Map<string, number>();
    const shares: string[] = [];
    for (const match of lines) {
        const n = Number(match[1]) - 1;
        const note = match[4] as string;
        const loose = judge(note, statement(n), 3, 0.5);
        const strict = judge(note, statement(n), 4, 0.6);
        if (loose.kept) keptLoose += 1;
        if (strict.kept) keptStrict += 1;
        if (match[2] === "yes") unasked += 1;
        categories.set(match[3] as string, (categories.get(match[3] as string) ?? 0) + 1);
        shares.push(`${n + 1}:${loose.share.toFixed(2)}/${strict.share.toFixed(2)}`);
    }
    console.log(`${file.split("/").at(-1)}: notes ${lines.length}`);
    console.log(`  kept as a restatement of its statement: ${keptLoose} of ${lines.length} (three letters, one half), ${keptStrict} of ${lines.length} (four letters, six tenths)`);
    console.log(`  shares (three letters / four letters): ${shares.join(" ")}`);
    console.log(`  would have noted it unasked: ${unasked} of ${lines.length}; categories: ${[...categories].map(([name, count]) => `${name} ${count}`).join(", ")}`);
}
