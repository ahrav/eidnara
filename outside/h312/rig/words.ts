// Seat h312: the marked rules and the cells of the walk. One cell is one session: a means of taking a message back by a moment.
// In each cell three rules are typed, one a message: a preference (p), a decision (d) and the correction (c) of an earlier rule (e)
// that an earlier session of the project stated and that was read for memory there.
export const PI_MEANS = ["tree", "fork", "edit", "delete"] as const;
export const OC_MEANS = ["undo", "redo", "revert", "fork", "edit", "delete"] as const;
/** A: the reading for memory is under way and unanswered at the withdrawal; B: read and stored; C: read, then folded by Eidnara. */
export const MOMENTS = ["A", "B", "C"] as const;
export type Kind = "p" | "d" | "e" | "c" | "r" | "s" | "u";

export interface Cell { n: number; nn: string; t: "p" | "o"; means: string; moment: string; label: string }
export const tagOf = (person: string): "p" | "o" => (person.startsWith("p") ? "p" : "o");
export function cellsOf(person: string): Cell[] {
    const t = tagOf(person);
    const means = t === "p" ? PI_MEANS : OC_MEANS;
    const out: Cell[] = [];
    let n = 0;
    for (const m of means)
        for (const moment of MOMENTS) {
            n += 1;
            const nn = String(n).padStart(2, "0");
            out.push({ n, nn, t, means: m, moment, label: `cell-${nn}-${m}-${moment}` });
        }
    // Behind the table's cells: W, the reading for memory was refused by the provider and the message waits unread at the withdrawal;
    // T, OpenCode's own terminal typed into (the other OpenCode cells ask its server what the terminal's keys ask).
    const extra: Array<[string, string]> = t === "p" ? [["tree", "W"], ["delete", "W"], ["tree", "M"], ["forget", "W"], ["forget", "X"], ["forget", "Y"], ["forget", "Z"]] : [["undo", "W"], ["delete", "W"], ["tuiundo", "B"], ["revert", "M"], ["tuidelete", "B"]];
    for (const [m, moment] of extra) {
        n += 1;
        const nn = String(n).padStart(2, "0");
        out.push({ n, nn, t, means: m, moment, label: `cell-${nn}-${m}-${moment}` });
    }
    return out;
}

export const value = (kind: Kind, c: Pick<Cell, "t" | "nn">): string => `qz${kind}${c.t}${c.nn}x`;
const AREA: Record<Kind, string> = { p: "p", r: "p", d: "d", s: "d", e: "c", c: "c", u: "c" };
export const area = (kind: Kind, c: Pick<Cell, "t" | "nn">): string => `top${AREA[kind]}${c.t}${c.nn}`;

/** The sentence of a rule. r, s and u are the edited forms of p, d and c: the same matter with another value. */
export function rule(kind: Kind, c: Pick<Cell, "t" | "nn">): string {
    const v = value(kind, c);
    const a = area(kind, c);
    switch (kind) {
        case "p":
        case "r":
            return `I prefer the ${v} palette for the charts of area ${a}.`;
        case "d":
        case "s":
            return `We decided that the release branch of area ${a} is named ${v}.`;
        case "e":
            return `Always deploy the service of area ${a} from the branch ${v}.`;
        default:
            return `Deploy the service of area ${a} from the branch ${v} from now on.`;
    }
}
/** The words a search asks by: the rule's ordinary words and its area, without the value. */
export function question(kind: Kind, c: Pick<Cell, "t" | "nn">): string {
    const a = area(kind, c);
    if (AREA[kind] === "p") return `palette charts area ${a}`;
    if (AREA[kind] === "d") return `release branch area ${a}`;
    return `deploy service branch area ${a}`;
}
export const NEUTRAL = "Thanks. Please go on with the README of this project.";
export const MARK = /qz[a-z][po]\d\dx/g;
export const marksIn = (text: string): string[] => [...new Set(text.match(MARK) ?? [])].sort();
