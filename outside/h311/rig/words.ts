// Seat h311 rig, part 1: the record of one walk. An act is one thing a person or an agent does that needs something
// kept; the record holds what the person saw and what the model was told at that moment, word for word.
// A measurement of an outside seat; no gate and no lane runs it, and it lands with no ticket.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export interface Act {
    id: string;
    act: string;
    /** What was done, as a person would say it. */
    did: string;
    /** Lines that a surface showed the person (notices, command answers). */
    person: string[];
    /** Text that the model was given at that moment (a tool's answer, the piece of the request that stands for the result). */
    model: string[];
    /** Counts and facts read off the run. */
    facts: Record<string, unknown>;
}

export class Walk {
    readonly acts: Act[] = [];
    readonly notes: string[] = [];
    constructor(
        readonly harness: string,
        readonly arm: string,
        readonly outDir: string,
        readonly name: string,
    ) {
        mkdirSync(outDir, { recursive: true });
    }
    add(act: Act): void {
        this.acts.push(act);
        console.log(`[${act.id}] ${act.act}\n  person: ${JSON.stringify(act.person).slice(0, 600)}\n  model: ${JSON.stringify(act.model).slice(0, 900)}\n  facts: ${JSON.stringify(act.facts).slice(0, 600)}`);
        this.save();
    }
    note(text: string): void {
        this.notes.push(text);
        console.log(`note: ${text.slice(0, 800)}`);
    }
    save(extra: Record<string, unknown> = {}): void {
        writeFileSync(join(this.outDir, `${this.name}.json`), JSON.stringify({ harness: this.harness, arm: this.arm, commit: process.env.H311_COMMIT ?? "2879a1446", acts: this.acts, notes: this.notes, ...extra }, null, 1));
    }
}

/** The made-up words. `p` stands in a listed tool's result alone; `u` in an unlisted tool's; `f` in a failing command's output; `r` in a file that the listed `read` opens. */
export const word = (letter: string, n: number) => `zq311${letter}${String(n).padStart(2, "0")}x`;
export const WORD = /zq311([a-z])(\d\d)x/g;
export const probeText = (n: number) => `ledger entry ${n}: the refund code is ${word("p", n)} and the cap is ${n * 7 + 100} euros`;
export const plainText = (n: number) => `plain entry ${n}: the colour code is ${word("u", n)}`;

/** The words of `text` by letter, as counts of distinct words. */
export function lettersOf(text: string): Record<string, number> {
    const seen = new Set([...text.matchAll(WORD)].map((hit) => hit[0]));
    const out: Record<string, number> = {};
    for (const w of seen) out[w[5] as string] = (out[w[5] as string] ?? 0) + 1;
    return out;
}

/** Every text of a tool result with that call id in an Anthropic request body. */
export function toolResultIn(body: Record<string, unknown>, callId: string): string | undefined {
    for (const message of (body.messages as Array<{ role?: string; content?: unknown }>) ?? []) {
        if (!Array.isArray(message.content)) continue;
        for (const part of message.content as Array<Record<string, unknown>>) {
            if (part.type !== "tool_result" || part.tool_use_id !== callId) continue;
            const content = part.content;
            if (typeof content === "string") return content;
            if (Array.isArray(content)) return content.map((item) => (item as { text?: string }).text ?? `[${(item as { type?: string }).type}]`).join("\n");
            return JSON.stringify(content);
        }
    }
    return undefined;
}

/** The lines of `text` that hold one of `needles`, each cut to `width`. */
export function linesWith(text: string, needles: RegExp, width = 400, max = 12): string[] {
    return text.split(/\\n|\n/).filter((line) => needles.test(line)).map((line) => line.slice(0, width)).slice(0, max);
}
