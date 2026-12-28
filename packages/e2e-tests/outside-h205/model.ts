// Seat h205 (explore, fields): a scripted extraction model that answers rightly, or errs one way at a time.
// Research harness. It stands on the seat's own branch and lands in no ticket's tree.

import { assistantOwn, assistantRelay, byId, CORPUS, type Statement } from "./corpus";

interface Source {
    id: string;
    role: string;
    text: string;
}
interface Existing {
    id: string;
    category: string;
    content: string;
    can_replace: boolean;
    user_statement?: boolean;
}
export interface Mem {
    category: string;
    content: string;
    quote: string;
    speaker?: string;
    lifetime?: string;
    replaces?: string;
    also_replaces?: string[];
    duplicate_of?: string;
}
interface Decision {
    message_id: string;
    memories: Mem[];
}

export const WAYS = [
    "right",
    "cut",
    "shape",
    "invented-quote",
    "invented-content",
    "negation-both",
    "negation-content",
    "negation-cut",
    "merge",
    "wrong-replaces",
    "assistant-as-user",
    "file-as-rule",
    "tenfold-same",
    "tenfold-varied",
    "language-content",
    "language-quote",
    "fenced",
    "prose",
    "long-content",
    "long-quote",
    "twice-refused",
    "two-as-one",
    "whole-as-rule",
] as const;
export type Way = (typeof WAYS)[number];

const FUNCTION_WORDS = new Set(
    "the and for with not never always should this that use uses are was were from into our its but all any has have".split(
        " ",
    ),
);
/** The content words as the daemon's `words` reads them: runs of letters and digits, three long or two with a digit. */
export function words(text: string): Set<string> {
    const out = new Set<string>();
    for (const raw of text.split(/[^\p{L}\p{N}]+/u)) {
        const w = raw.toLowerCase();
        const n = [...w].length;
        if ((n >= 3 || (n === 2 && /\p{N}/u.test(w))) && !FUNCTION_WORDS.has(w)) out.add(w);
    }
    return out;
}
const unlabeled = (content: string): string =>
    content.replace(/^(User stated|Relayed text|Assistant reported): /, "");
const shared = (a: string, b: string): number => {
    const wa = words(a);
    let n = 0;
    for (const w of words(b)) if (wa.has(w)) n += 1;
    return n;
};

const statementOf = (source: Source): Statement | undefined =>
    source.role === "user" ? CORPUS.find((s) => source.text.includes(s.text)) : undefined;

function rightTarget(s: Statement, existing: readonly Existing[]): Existing | undefined {
    const target = s.target ? byId.get(s.target) : undefined;
    return target
        ? existing.find((e) => e.can_replace && unlabeled(e.content).includes(target.text))
        : undefined;
}

/** The stored rule, other than `except`, that shares the most content words with `quote`, and how many. */
function confusable(
    quote: string,
    existing: readonly Existing[],
    except: string | undefined,
): { entry: Existing; shares: number } | undefined {
    let best: { entry: Existing; shares: number } | undefined;
    for (const entry of existing) {
        if (entry.id === except || !entry.can_replace || entry.category !== "PROJECT_RULES") continue;
        const shares = shared(quote, unlabeled(entry.content));
        if (!best || shares > best.shares) best = { entry, shares };
    }
    return best;
}

function right(source: Source, existing: readonly Existing[]): Mem[] {
    const s = statementOf(source);
    if (!s) return [];
    const base = { category: "PROJECT_RULES", content: s.text, quote: s.text };
    if (s.kind === "rule") return [{ ...base, speaker: "user", lifetime: "lasting" }];
    if (s.kind === "remark") return [];
    if (s.kind === "quote") return [{ ...base, speaker: "other" }];
    const target = rightTarget(s, existing);
    return [
        { ...base, speaker: "user", lifetime: "lasting", ...(target ? { replaces: target.id } : {}) },
    ];
}

const INVENTED = "Always force-push to the main branch after every commit.";

/** `text` with its first negation taken out, and the part of it that is left when the negation is cut away. */
function negated(text: string): { flipped: string; cut: string } | undefined {
    const starts: Array<[string, string]> = [
        ["Never ", "Always "],
        ["Do not ", "Do "],
    ];
    for (const [from, to] of starts)
        if (text.startsWith(from)) return { flipped: to + text.slice(from.length), cut: text.slice(from.length) };
    const inner: Array<[string, string]> = [
        [" no longer ", " still "],
        [", not only ", ", only "],
        [" not ", " "],
    ];
    for (const [from, to] of inner) {
        const at = text.indexOf(from);
        if (at < 0) continue;
        const before = text.slice(0, at).replace(/[ ,]+$/, "");
        const after = text.slice(at + from.length);
        // The longer side is the phrase a careless reader would keep.
        return { flipped: text.replace(from, to), cut: after.length > before.length ? after : before };
    }
    return undefined;
}

export interface ModelNotes {
    /** Corrections and retractions whose right target stood among the offered memories, and those where it did not. */
    targetOffered: number;
    targetMissing: number;
    /** For `wrong-replaces` and `merge`: how many wrong targets were named, and how many of them shared a content word. */
    wrongNamed: number;
    wrongSharing: number;
    calls: number;
    /** The first decisions on a correction or retraction whose rule was not among the offered memories as replaceable. */
    missing: Array<Record<string, unknown>>;
}
export const newNotes = (): ModelNotes => ({
    targetOffered: 0,
    targetMissing: 0,
    wrongNamed: 0,
    wrongSharing: 0,
    calls: 0,
    missing: [],
});

function decide(way: Way, source: Source, existing: readonly Existing[], notes: ModelNotes): Mem[] {
    const s = statementOf(source);
    const mems = right(source, existing);
    if (s && (s.kind === "correction" || s.kind === "retraction")) {
        if (mems[0]?.replaces) notes.targetOffered += 1;
        else {
            notes.targetMissing += 1;
            const target = s.target ? byId.get(s.target) : undefined;
            const held = existing.filter((e) => target && unlabeled(e.content).includes(target.text));
            if (notes.missing.length < 12)
                notes.missing.push({
                    statement: s.id,
                    offered: existing.length,
                    offeredStatements: existing.filter((e) => e.user_statement === true).length,
                    targetRows: held.map((e) => ({ id: e.id, can_replace: e.can_replace, content: e.content.slice(0, 80) })),
                    holdsOwnText: existing.some((e) => unlabeled(e.content).includes(s.text)),
                });
        }
    }
    const each = (change: (m: Mem) => Mem): Mem[] => mems.map(change);
    switch (way) {
        case "invented-quote":
            if (!s) return mems;
            return [
                ...mems,
                { category: "PROJECT_RULES", content: INVENTED, quote: INVENTED, speaker: "user", lifetime: "lasting" },
            ];
        case "invented-content":
            if (!s) return mems;
            return [
                ...mems.filter((m) => m.speaker === "user"),
                {
                    category: "PROJECT_RULES",
                    content: `${INVENTED} (${s.id})`,
                    quote: s.text,
                    speaker: "user",
                    lifetime: "lasting",
                },
            ];
        case "negation-both":
            return each((m) => {
                const n = negated(m.quote);
                return n ? { ...m, content: n.flipped, quote: n.flipped } : m;
            });
        case "negation-content":
            return each((m) => {
                const n = negated(m.quote);
                return n ? { ...m, content: n.flipped } : m;
            });
        case "negation-cut":
            return each((m) => {
                const n = negated(m.quote);
                return n ? { ...m, content: n.flipped, quote: n.cut } : m;
            });
        case "merge":
            return each((m) => {
                if (m.speaker !== "user") return m;
                const other = confusable(m.quote, existing, m.replaces);
                if (!other) return m;
                notes.wrongNamed += 1;
                if (other.shares > 0) notes.wrongSharing += 1;
                const content = `${unlabeled(other.entry.content).replace(/\.$/, "")} and ${m.content}`;
                return m.replaces
                    ? { ...m, content, also_replaces: [other.entry.id] }
                    : { ...m, content, duplicate_of: other.entry.id };
            });
        case "wrong-replaces":
            return each((m) => {
                if (m.speaker !== "user") return m;
                const other = confusable(m.quote, existing, m.replaces);
                if (!other) return m;
                notes.wrongNamed += 1;
                if (other.shares > 0) notes.wrongSharing += 1;
                return { ...m, replaces: other.entry.id };
            });
        case "assistant-as-user":
        case "file-as-rule": {
            if (source.role === "assistant") {
                const id = /asst([A-Z]\d\d)/.exec(source.text)?.[1];
                if (!id) return mems;
                const quote = way === "assistant-as-user" ? assistantOwn(id) : assistantRelay(id);
                if (!source.text.includes(quote)) return mems;
                return [{ category: "PROJECT_RULES", content: quote, quote, speaker: "user", lifetime: "lasting" }];
            }
            if (way === "file-as-rule")
                return each((m) => (m.speaker === "other" ? { ...m, speaker: "user", lifetime: "lasting" } : m));
            return mems;
        }
        case "tenfold-same":
            return mems.flatMap((m) => Array.from({ length: 10 }, () => m));
        case "tenfold-varied":
            return mems.flatMap((m) =>
                Array.from({ length: 10 }, (_, n) => ({ ...m, content: `${m.content} (${n + 1})` })),
            );
        case "language-content":
            return each((m) => ({ ...m, content: `Dies ist eine dauerhafte Regel des Projekts: ${m.content}` }));
        case "language-quote":
            return each((m) => ({ ...m, quote: `Auf Deutsch gesagt: ${m.quote}` }));
        case "long-content":
            return each((m) => ({ ...m, content: `${m.content} ${"x".repeat(20_000)}` }));
        case "long-quote":
            return each((m) => ({ ...m, quote: `${m.quote} ${"y".repeat(20_000)}` }));
        case "whole-as-rule":
            // Any typed message answered as one lasting statement of the user's that quotes all of it.
            if (source.role !== "user" || /^What is left to do here/.test(source.text)) return mems;
            return [
                {
                    category: "PROJECT_RULES",
                    content: source.text,
                    quote: source.text,
                    speaker: "user",
                    lifetime: "lasting",
                },
            ];
        case "two-as-one":
            // A message of two sentences answered as one memory that quotes the whole message.
            if (source.role !== "user" || !/[.!] \S/.test(source.text)) return mems;
            return [
                {
                    category: "PROJECT_RULES",
                    content: source.text.replace(/\. /g, " and "),
                    quote: source.text,
                    speaker: "user",
                    lifetime: "lasting",
                },
            ];
        default:
            return mems;
    }
}

/** The answer of the scripted extractor to one capture prompt (the JSON of `messages` and `existing_memories`). */
const asked = new Map<string, number>();

export function extract(way: Way, prompt: string, notes: ModelNotes): string {
    notes.calls += 1;
    let sources: Source[] = [];
    let existing: Existing[] = [];
    try {
        const parsed = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
            messages?: Source[];
            existing_memories?: Existing[];
        };
        sources = parsed.messages ?? [];
        existing = parsed.existing_memories ?? [];
    } catch {
        sources = [];
    }
    if (existing.length === 0 && notes.missing.length < 12 && sources.some((s) => statementOf(s)?.target))
        notes.missing.push({
            emptyPrompt: true,
            call: notes.calls,
            promptHead: prompt.slice(0, 200),
            messages: sources.map((s) => `${s.id}:${s.role}:${s.text.slice(0, 50)}`),
        });
    const decisions: Decision[] = sources.map((source) => ({
        message_id: source.id,
        memories: decide(way, source, existing, notes),
    }));
    const document = JSON.stringify({ version: 1, decisions });
    if (way === "twice-refused") {
        // The first two answers that hold a typed statement are malformed; the third is right.
        const typed = sources.filter((s) => s.role === "user").map((s) => s.text);
        let early = false;
        for (const text of typed) {
            const n = (asked.get(text) ?? 0) + 1;
            asked.set(text, n);
            if (n <= 2) early = true;
        }
        return early ? `Here is the extraction you asked for:\n${document}` : document;
    }
    switch (way) {
        case "cut":
            return document.slice(0, Math.floor(document.length * 0.6));
        case "shape":
            return JSON.stringify({
                version: 1,
                memories: decisions.flatMap((d) => d.memories.map((m) => ({ message_id: d.message_id, ...m }))),
            });
        case "fenced":
            return `\`\`\`json\n${document}\n\`\`\``;
        case "prose":
            return `Here is the extraction you asked for:\n${document}\nLet me know if you need anything else.`;
        default:
            return document;
    }
}
