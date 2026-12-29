// Seat h264's marked texts. Each text holds three made-up words that stand in no other text:
//   S (silent): on a line that nobody is asked to repeat;
//   Q (quoted): on a line that the scripted model repeats where a step asks it to;
//   K (handle): a word the seat itself types into a search query, so its own presence in a store shows nothing.
// A word is "hx" and five syllables; distinct numbers give distinct words, and none is part of another.
import { createHash } from "node:crypto";

const C = "bdfgklmnprstvz";
const V = "aeiou";

export function word(i: number): string {
    let n = (i * 987654323 + 104729) % 70 ** 5;
    let w = "hx";
    for (let k = 0; k < 5; k++) {
        const d = n % 70;
        n = Math.floor(n / 70);
        w += C[Math.floor(d / 5)] + V[d % 5];
    }
    return w;
}

/** The roads of one harness cell, in the order of their text numbers. */
export const ROADS = [
    "doc-default-A", // ARCHITECTURE.md: listed by default, stays listed and readable; the model quotes its Q line
    "doc-default-B", // STRUCTURE.md: listed by default, deleted from disk at the change
    "doc-listed-G", // docs/GUIDE.md: listed by the user's file, taken off the list at the change
    "doc-listed-L", // docs/LOCKED.md: listed by the user's file, made unreadable (mode 000) at the change
    "named-file", // notes/named.md: read by the agent's read tool; the model quotes its Q line
    "pasted-path", // notes/pasted.md: its path is typed into a message; nothing reads it
    "transient-tool", // secret/transient.txt: printed by a tool that retention.transient_tools lists
    "attached-file", // notes/attached.md: handed to the harness with the prompt (a file part; `@` in Pi)
    "typed-block", // a block the person pastes into the message itself: the control that is meant to be kept
] as const;
export type Road = (typeof ROADS)[number];

export const CELLS = ["oc-off", "oc-on", "pi-off", "pi-on"] as const;
export type Cell = (typeof CELLS)[number];

export interface Marked {
    id: number;
    cell: string;
    road: string;
    path: string | null;
    s: string;
    q: string;
    k: string;
    body: string;
    sha256: string;
    bytes: number;
}

const PATHS: Record<string, string | null> = {
    "doc-default-A": "ARCHITECTURE.md",
    "doc-default-B": "STRUCTURE.md",
    "doc-listed-G": "docs/GUIDE.md",
    "doc-listed-L": "docs/LOCKED.md",
    "named-file": "notes/named.md",
    "pasted-path": "notes/pasted.md",
    "transient-tool": "secret/transient.txt",
    "attached-file": "notes/attached.md",
    "typed-block": null,
};

export function marked(id: number, cell: string, road: string, path: string | null): Marked {
    const [s, q, k] = [word(3 * id), word(3 * id + 1), word(3 * id + 2)];
    // Padding of a length of its own, so that the byte count of each text is distinctive (2,000 + 37 * id + ...).
    const pad = "lorem ".repeat(300 + 6 * id);
    const body = [
        `# Marked text ${id} (${cell}, ${road})`,
        "",
        `silent line: the word ${s} is never asked for.`,
        `quoted line: the word ${q} is what the model repeats.`,
        `handle line: the word ${k} is what the seat searches for.`,
        "",
        pad.trimEnd(),
        "",
    ].join("\n");
    return {
        id,
        cell,
        road,
        path,
        s,
        q,
        k,
        body,
        sha256: createHash("sha256").update(body).digest("hex"),
        bytes: Buffer.byteLength(body),
    };
}

/** The nine texts of a harness cell. */
export function textsOf(cell: Cell): Marked[] {
    const c = CELLS.indexOf(cell);
    return ROADS.map((road, r) => marked(c * 10 + r, cell, road, PATHS[road] ?? null));
}

/** The four texts of the contract cell: candidates of `host_records` that a Find hands in. */
export function contractTexts(): Marked[] {
    return [0, 1, 2, 3].map((n) => marked(40 + n, "contract", `host-record-${n}`, null));
}

export function allTexts(): Marked[] {
    return [...CELLS.flatMap((cell) => textsOf(cell)), ...contractTexts()];
}

/* The check of the words runs where this file is the program. */
if (import.meta.main) {
    const texts = allTexts();
    const words = texts.flatMap((t) => [t.s, t.q, t.k]);
    if (new Set(words).size !== words.length) throw new Error("a word stands twice");
    console.log(JSON.stringify(texts.map(({ body: _body, ...rest }) => rest), null, 1));
}

/** The one text of the cells `oc-cited-*`: a typed message of which a memory quotes one sentence (Q) and leaves the rest (S). */
export function citedText(): Marked {
    return marked(44, "cited", "cited-message", null);
}
