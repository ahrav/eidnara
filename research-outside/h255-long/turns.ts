// Seat h255 (outside, explore, system): one session kept open for 2,000 typed turns. Bun 1.3.14.
// The made-up project, the typed turns and what the scripted model answers. It changes no code of the product.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const WORDS = (
    "tide gauge pier buoy ledger hatch winch quay mooring fender ballast keel davit bollard sluice " +
    "tally cask spar rigging lantern beacon shoal ferry skiff barge crane hoist pallet manifest berth"
).split(" ");
export const word = (n: number): string => WORDS[((n % WORDS.length) + WORDS.length) % WORDS.length] as string;
/** Made-up text of `bytes` bytes by a seed, the same for the same seed. */
export function filler(seed: number, bytes: number): string {
    let state = (seed * 2654435761 + 12345) >>> 0;
    let text = "";
    while (text.length < bytes) {
        state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        text += `${WORDS[(state >>> 16) % WORDS.length]} ${(state >>> 8) % 997} `;
    }
    return text.slice(0, bytes).trim();
}
const pick = (seed: number, low: number, high: number): number => {
    const state = (Math.imul(seed + 7, 2654435761) ^ (seed << 7)) >>> 0;
    return low + (state % (high - low + 1));
};

/** A tool call that the scripted model makes, or its closing answer. */
export type Step =
    | { tool: "read"; path: string }
    | { tool: "bash"; command: string }
    | { tool: "write"; path: string; content: string }
    | { text: string };
export interface Turn {
    n: number;
    kind: string;
    typed: string;
    steps: Step[];
    /** The rule that this turn states or corrects, by its number. */
    rule?: { id: number; mark: string; corrects?: string };
}
export const FILES = 160;
export const LOGS = 60;
/** The repository of the session: source files of 2 to 14 KB and run logs of 6 to 40 KB. */
export function makeProject(dir: string): void {
    for (const sub of ["src", "logs", "notes"]) mkdirSync(join(dir, sub), { recursive: true });
    writeFileSync(join(dir, "README.md"), "# harbour\nA made-up harbour ledger.\n");
    for (let i = 0; i < FILES; i += 1) {
        const lines: string[] = [];
        for (let at = 0; at < pick(i, 25, 180); at += 1)
            lines.push(`export const ${word(i + at)}_${i}_${at} = "${filler(i * 1000 + at, 48)}";`);
        writeFileSync(join(dir, `src/mod_${i}.ts`), `${lines.join("\n")}\n`);
    }
    for (let i = 0; i < LOGS; i += 1) {
        const lines: string[] = [];
        for (let at = 0; at < pick(i * 3 + 1, 60, 400); at += 1)
            lines.push(`${String(at).padStart(5, "0")} ${at % 17 === 0 ? "WARN" : "info"} ${filler(i * 7919 + at, 80)}`);
        writeFileSync(join(dir, `logs/run_${i}.log`), `${lines.join("\n")}\n`);
    }
}
const tag = (n: number): string => `T${String(n).padStart(5, "0")}`;
export const ruleText = (id: number, mark: string): string =>
    `From now on, stamp every ${word(id)} sheet of batch ${id} with the mark ${mark}.`;
export const correctionText = (id: number, old: string, mark: string): string =>
    `Correction: stamp every ${word(id)} sheet of batch ${id} with the mark ${mark} and no longer with ${old}.`;
/** The turns of the session by number: a cycle of ten kinds of work, a rule each 20 turns, a correction each 100. */
export function turnOf(n: number): Turn {
    const ask = (text: string): string => `[${tag(n)}] ${text}`;
    const done = (bytes: number): Step => ({ text: `Done with ${tag(n)}. ${filler(n * 31 + 5, bytes)}.` });
    if (n % 100 === 70) {
        const id = (n - 70) / 20 + 1; // the first rule of this hundred
        const mark = `zr${id}q`;
        const old = `zq${id}q`;
        return {
            n,
            kind: "correction",
            typed: `${correctionText(id, old, mark)}\n\n(${tag(n)})`,
            steps: [{ text: `Understood, the new mark is noted. ${filler(n, 60)}.` }],
            rule: { id, mark, corrects: old },
        };
    }
    if (n % 20 === 10) {
        const id = (n - 10) / 20 + 1;
        const mark = `zq${id}q`;
        return {
            n,
            kind: "rule",
            typed: `${ruleText(id, mark)}\n\n(${tag(n)})`,
            steps: [{ text: `Understood, I will do so. ${filler(n, 60)}.` }],
            rule: { id, mark },
        };
    }
    const file = (k: number): string => `src/mod_${pick(n * 13 + k, 0, FILES - 1)}.ts`;
    const log = (k: number): string => `logs/run_${pick(n * 17 + k, 0, LOGS - 1)}.log`;
    switch (n % 10) {
        case 1:
            return { n, kind: "talk", typed: ask(`What do we know of the ${word(n)} at berth ${n}? ${filler(n, 160)}`), steps: [done(900)] };
        case 2:
            return { n, kind: "read", typed: ask(`Look at ${file(1)} and say what it holds.`), steps: [{ tool: "read", path: file(1) }, done(600)] };
        case 3:
            return { n, kind: "log", typed: ask(`Why did the run of ${log(1)} warn?`), steps: [{ tool: "bash", command: `cat ${log(1)}` }, done(700)] };
        case 4:
            return {
                n,
                kind: "work",
                typed: ask(`Bring ${file(2)} in line with ${file(3)}.`),
                steps: [{ tool: "read", path: file(2) }, { tool: "read", path: file(3) }, { tool: "bash", command: `wc -l ${file(2)} ${file(3)}` }, done(500)],
            };
        case 5:
            return { n, kind: "paste", typed: `${ask("This came from the night run, what is it?")}\n${filler(n * 101, 6000)}`, steps: [done(500)] };
        case 6:
            return {
                n,
                kind: "write",
                typed: ask(`Write the ${word(n)} note for berth ${n}.`),
                steps: [{ tool: "write", path: `notes/note_${n % 40}.md`, content: filler(n * 7, 2500) }, { tool: "bash", command: `head -c 300 notes/note_${n % 40}.md` }, done(300)],
            };
        case 7:
            return { n, kind: "talk", typed: ask(`Go on with the ${word(n + 3)} then. ${filler(n + 1, 120)}`), steps: [done(1200)] };
        case 8:
            return {
                n,
                kind: "search",
                typed: ask(`Where do we use ${word(n)} in the sources?`),
                steps: [{ tool: "bash", command: `grep -rn "${word(n)}_" src | head -60` }, { tool: "read", path: file(4) }, done(600)],
            };
        case 9:
            return { n, kind: "log", typed: ask(`Compare ${log(2)} with the run before.`), steps: [{ tool: "bash", command: `cat ${log(2)}` }, { tool: "bash", command: `tail -40 ${log(3)}` }, done(800)] };
        default:
            return { n, kind: "talk", typed: ask(`And the ${word(n)}? ${filler(n + 2, 90)}`), steps: [done(700)] };
    }
}
