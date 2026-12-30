// Seeded generator pieces for the laws of a search (seat h315). Every case comes from one printed seed.

/** mulberry32: a small seeded generator; equal seeds give equal streams on every run. */
export class Rng {
    private s: number;
    constructor(seed: number) {
        this.s = seed >>> 0;
    }
    next(): number {
        this.s = (this.s + 0x6d2b79f5) >>> 0;
        let t = this.s;
        t = Math.imul(t ^ (t >>> 15), t | 1);
        t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    }
    int(lo: number, hi: number): number {
        return lo + Math.floor(this.next() * (hi - lo + 1));
    }
    pick<T>(xs: readonly T[]): T {
        return xs[Math.floor(this.next() * xs.length)] as T;
    }
    chance(p: number): boolean {
        return this.next() < p;
    }
    shuffle<T>(xs: readonly T[]): T[] {
        const out = [...xs];
        for (let i = out.length - 1; i > 0; i--) {
            const j = Math.floor(this.next() * (i + 1));
            [out[i], out[j]] = [out[j] as T, out[i] as T];
        }
        return out;
    }
    sample<T>(xs: readonly T[], n: number): T[] {
        return this.shuffle(xs).slice(0, Math.min(n, xs.length));
    }
}

/** Words that many records share. None is one of the build's 32 omitted words, and none is a part of another. */
export const COMMON = ["harbor", "deploy", "ledger", "window", "branch", "socket", "garden", "kernel", "police", "mirror", "tunnel", "saddle"] as const;

/** Rarer words; a store draws a few of them. */
export const RARE = ["zephyr", "quokka", "obelisk", "fjord", "marzipan", "tundra", "xylem", "bazaar", "cobalt", "dynamo", "eider", "gazebo", "hummock", "isthmus", "jigsaw", "kumquat", "lagoon", "nimbus", "oxbow", "plinth"] as const;

/** Filler that no question of the generator asks for. */
export const FILLER = ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india", "juliet", "kilo", "lima", "mike", "november", "oscar", "papa", "quebec", "romeo", "sierra", "tango"] as const;

/** Words of other scripts, each with the forms a reader would call the same word. */
export const SCRIPTS = ["straße", "größe", "übung", "λόγος", "οδός", "москва", "привет", "東京", "検索", "مرحبا", "istanbul", "café", "naïve", "İzmir", "ǆungla", "日本語", "😀", "ﬁnal"] as const;

/** The build's omitted words, for the law on them. */
export const STOP = ["an", "and", "are", "as", "at", "be", "but", "by", "for", "if", "in", "into", "is", "it", "no", "not", "of", "on", "or", "such", "that", "the", "their", "then", "there", "these", "they", "this", "to", "was", "will", "with"] as const;

/** Settings of a whole run: `heavy` gives three texts in ten 20 to 80 kilobytes, so that a page meets its bound on bytes. */
export const knobs = { heavy: false };

export interface TextOpts {
    /** Words a question may ask for. */
    asked: readonly string[];
    /** Whether texts may hold words of other scripts. */
    scripts: boolean;
    /** Whether a text may be long (some kilobytes). */
    long: boolean;
}

/** One text: some filler, and each asked word with its own chance. */
export function text(rng: Rng, opts: TextOpts, p: number): string {
    const heavy = knobs.heavy && rng.chance(0.3);
    const long = !heavy && opts.long && rng.chance(0.06);
    const n = heavy ? rng.int(3000, 12000) : long ? rng.int(300, 900) : rng.int(1, 9);
    const words: string[] = [];
    for (let i = 0; i < n; i++) words.push(rng.pick(FILLER));
    for (const w of opts.asked) if (rng.chance(p)) words.splice(rng.int(0, words.length), 0, w);
    if (opts.scripts && rng.chance(0.25)) words.splice(rng.int(0, words.length), 0, rng.pick(SCRIPTS));
    return words.join(" ");
}
