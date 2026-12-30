/**
 * Outside seat h308: what the words alone tell of a row. For each of the sixty pairs, three texts are held against
 * her typed sentence: her agent's note in her words, her agent's note in other words, and the team's rule on the same
 * subject. Two rules that read the words: the note holds her sentence whole; the share of her sentence's words (three
 * characters or more, lowered) that the note holds is at least a bound.
 *
 *   bun outside-h308/shares.ts
 */

const AREAS = [
    "indentation",
    "line width",
    "commit messages",
    "branch titles",
    "test titles",
    "log format",
    "review size",
    "import order",
    "error text",
    "doc style",
];
const KINDS = ["Rust files", "TypeScript files", "shell scripts", "Markdown files", "SQL migrations", "CI workflows"];
const two = (i: number): string => String(i).padStart(2, "0");
const words = (text: string): Set<string> =>
    new Set(
        text
            .toLowerCase()
            .split(/[^\p{L}\p{N}]+/u)
            .filter((word) => word.length >= 3),
    );
const share = (of: string, held: string): number => {
    const [mine, theirs] = [words(of), words(held)];
    return [...mine].filter((word) => theirs.has(word)).length / mine.size;
};

const rows: Record<string, { whole: number; shares: number[] }> = {
    "her agent's note in her words": { whole: 0, shares: [] },
    "her agent's note in other words": { whole: 0, shares: [] },
    "the team's rule on the same subject": { whole: 0, shares: [] },
};
for (let i = 0; i < 60; i += 1) {
    const subject = `${AREAS[i % 10]} in ${KINDS[Math.floor(i / 10)]}`;
    const own = `I prefer the qavo${two(i)}x style for ${subject}.`;
    const texts: [string, string][] = [
        ["her agent's note in her words", own],
        ["her agent's note in other words", `The user prefers the qavo${two(i)}x style for ${subject}.`],
        ["the team's rule on the same subject", `The team uses the temu${two(i)}k style for ${subject}.`],
    ];
    for (const [kind, text] of texts) {
        const row = rows[kind];
        if (!row) continue;
        row.whole += Number(text.includes(own));
        row.shares.push(share(own, text));
    }
}
console.log("| text | holds her sentence whole | share of her words, least to most | at a bound of 0.7 | at a bound of 0.8 |");
console.log("| --- | --- | --- | --- | --- |");
for (const [kind, row] of Object.entries(rows)) {
    const least = Math.min(...row.shares).toFixed(3);
    const most = Math.max(...row.shares).toFixed(3);
    const over = (bound: number): number => row.shares.filter((value) => value >= bound).length;
    console.log(`| ${kind} | ${row.whole} of 60 | ${least} to ${most} | ${over(0.7)} of 60 | ${over(0.8)} of 60 |`);
}
