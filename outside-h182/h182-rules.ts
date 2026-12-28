// Seat h182: the twenty made-up rules of two people, and the scripted extractor that reads them.
// Made-up text alone; every rule carries a token of its own so that a count on a surface is exact.

export type PersonKey = "A" | "B" | "N";

export interface Rule {
    readonly id: string;
    readonly who: PersonKey;
    /** The session of its person, 1 to 3 (0 for the nameless rule stated before anybody had a name). */
    readonly session: number;
    /** What the person types, one sentence, which the extractor quotes whole. */
    readonly text: string;
    /** A token that stands in this rule alone; the shared rule has one token for both. */
    readonly token: string;
    /** Rules on one matter with different content. */
    readonly matter?: string;
    /** The id of the rule this one corrects. */
    readonly corrects?: string;
    readonly fate?: "stale" | "erased";
}

export const RULES: readonly Rule[] = [
    { id: "N1", who: "N", session: 0, text: "Pin the Ostrel toolchain to version seven, token zqn01.", token: "zqn01" },
    { id: "N2", who: "N", session: -1, text: "Sign Ostrel packages with the key named heron, token zqn02.", token: "zqn02" },
    { id: "N3", who: "N", session: -1, text: "Mirror Ostrel artifacts to the store named finch, token zqn03.", token: "zqn03" },
    { id: "N4", who: "N", session: -1, text: "Build Ostrel images on the runner named wren, token zqn04.", token: "zqn04" },
    { id: "N5", who: "N", session: -1, text: "Archive Ostrel logs after ninety days, token zqn05.", token: "zqn05" },
    { id: "A1", who: "A", session: 1, text: "Indent Zorblat sources with tabs, token zqa01.", token: "zqa01", matter: "M1" },
    { id: "A2", who: "A", session: 1, text: "Wrap Zorblat lines at 80 columns, token zqa02.", token: "zqa02", matter: "M2" },
    { id: "A3", who: "A", session: 1, text: "Quote Zorblat strings with single quotes, token zqa03.", token: "zqa03", matter: "M3" },
    { id: "A4", who: "A", session: 1, text: "Name every Zorblat fixture file with the prefix kiv, token zqa04.", token: "zqa04" },
    { id: "B1", who: "B", session: 1, text: "Indent Zorblat sources with spaces, token zqb01.", token: "zqb01", matter: "M1" },
    { id: "B2", who: "B", session: 1, text: "Wrap Zorblat lines at 120 columns, token zqb02.", token: "zqb02", matter: "M2" },
    { id: "B3", who: "B", session: 1, text: "Quote Zorblat strings with double quotes, token zqb03.", token: "zqb03", matter: "M3" },
    { id: "B4", who: "B", session: 1, text: "The Dravik timeout is 30 seconds, token zqb04.", token: "zqb04" },
    { id: "A5", who: "A", session: 2, text: "Run the Quuxfold suite before every merge, token zqshared.", token: "zqshared" },
    { id: "A6", who: "A", session: 2, text: "Keep the Vrenn changelog in reverse order, token zqa06.", token: "zqa06", fate: "stale" },
    { id: "A7", who: "A", session: 2, text: "Store Plimth snapshots in the bucket named orchid, token zqa07.", token: "zqa07", fate: "erased" },
    { id: "B5", who: "B", session: 2, text: "Run the Quuxfold suite before every merge, token zqshared.", token: "zqshared" },
    { id: "B6", who: "B", session: 2, text: "Keep the Vrenn roadmap in the docs folder, token zqb06.", token: "zqb06", fate: "stale" },
    { id: "B7", who: "B", session: 2, text: "Store Plimth snapshots in the bucket named tulip, token zqb07.", token: "zqb07", fate: "erased" },
    { id: "A8", who: "A", session: 3, text: "Correction: the Dravik timeout is 45 seconds, not 30, token zqa08.", token: "zqa08", corrects: "B4" },
    { id: "A9", who: "A", session: 3, text: "Tag Zorblat releases with the prefix rel, token zqa09.", token: "zqa09" },
    { id: "A10", who: "A", session: 3, text: "Review Zorblat migrations in pairs, token zqa10.", token: "zqa10" },
    { id: "B8", who: "B", session: 3, text: "Correction: name every Zorblat fixture file with the prefix mox, not kiv, token zqb08.", token: "zqb08", corrects: "A4" },
    { id: "B9", who: "B", session: 3, text: "Tag Zorblat hotfixes with the prefix hot, token zqb09.", token: "zqb09" },
    { id: "B10", who: "B", session: 3, text: "Review Zorblat schemas in pairs, token zqb10.", token: "zqb10" },
    { id: "A11", who: "A", session: 4, text: "Correction: pin the Ostrel toolchain to version nine, not seven, token zqa11.", token: "zqa11", corrects: "N1" },
];

export const rule = (id: string): Rule => {
    const found = RULES.find((r) => r.id === id);
    if (!found) throw new Error(`no rule ${id}`);
    return found;
};
export const rulesOf = (who: PersonKey, session?: number): Rule[] =>
    RULES.filter((r) => r.who === who && (session === undefined || r.session === session));

interface Existing {
    id: string;
    category: string;
    content: string;
    can_replace: boolean;
    user_statement?: boolean;
    contested?: boolean;
}

/** What the extractor was offered and what it answered, one entry a request. */
export interface ExtractorCall {
    readonly messages: { id: string; role: string; text: string }[];
    readonly existing: Existing[];
    readonly answer: unknown;
}

/**
 * The scripted extractor. It follows the capture prompt as a model that obeys it would: one memory for each rule
 * sentence of a user message, quoted whole; `replaces` where the offered memories hold the rule it corrects or
 * another value of the same matter with `can_replace`; nothing where an offered user statement already holds the
 * same words; `duplicate_of` where the same words stand there unapproved or contested.
 */
export function extract(prompt: string, calls: ExtractorCall[]): string {
    let messages: { id: string; role: string; text: string }[] = [];
    let existing: Existing[] = [];
    try {
        const parsed = JSON.parse(prompt.slice(prompt.indexOf("{"))) as { messages?: unknown; existing_memories?: unknown };
        if (Array.isArray(parsed.messages)) messages = parsed.messages as typeof messages;
        if (Array.isArray(parsed.existing_memories)) existing = parsed.existing_memories as Existing[];
    } catch {
        messages = [];
    }
    const used = new Set<string>();
    const holds = (entry: Existing, r: Rule): boolean => entry.content.includes(r.text.replace(/\.$/, ""));
    const decisions = messages.map((source) => {
        const memories: Record<string, unknown>[] = [];
        if (source.role === "user") {
            const seen = new Set<string>();
            for (const r of RULES) {
                if (!source.text.includes(r.text) || seen.has(r.text)) continue;
                seen.add(r.text);
                const memory: Record<string, unknown> = { category: "PROJECT_RULES", content: r.text, quote: r.text, speaker: "user", lifetime: "lasting" };
                const same = existing.find((entry) => holds(entry, r));
                if (same) {
                    if (same.user_statement === true && same.contested !== true) continue;
                    memory.duplicate_of = same.id;
                    memory.category = same.category;
                } else {
                    const rivals = RULES.filter((other) => other.text !== r.text && (other.id === r.corrects || (r.matter !== undefined && other.matter === r.matter)));
                    const target = existing.find((entry) => entry.can_replace && !used.has(entry.id) && rivals.some((other) => holds(entry, other)));
                    if (target) {
                        used.add(target.id);
                        memory.replaces = target.id;
                        memory.category = target.category;
                    }
                }
                memories.push(memory);
            }
        }
        return { message_id: source.id, memories };
    });
    const answer = { version: 1, decisions };
    calls.push({ messages, existing, answer });
    return JSON.stringify(answer);
}
