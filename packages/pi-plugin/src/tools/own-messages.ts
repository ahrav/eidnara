/**
 * Outside seat h281, a prototype: what `eidnara_search` finds in the session's own file.
 *
 * The `session` source of the search reads the summaries that the daemon stores. Where the daemon has removed them, as
 * behind two processes of Pi on one session file, or never had them, as in a fork or over a store that is gone, a turn
 * that the request no longer holds stands nowhere that the search reads. Pi's own session file still holds the words
 * of that turn, and the plugin reads that file at each pass. So the search also looks through the messages on the
 * branch that Pi no longer sends: those ahead of the entry that the newest compaction keeps from. Where the daemon
 * says which messages its stored summaries end on, the messages that a stored summary stands for are left out, so
 * that the file is asked only for what the summaries cannot give.
 *
 * It reads the user's and the assistant's text alone: no tool's output and no arguments of a call.
 */

/** The fields of a session entry that the search reads. */
export interface OwnEntry {
    type: string;
    id: string;
    firstKeptEntryId?: string;
    message?: { role?: string; content?: unknown };
}

export interface OwnMessageHit {
    entryId: string;
    role: "user" | "assistant";
    snippet: string;
}

/** The hits that an answer shows at the most. */
export const MAX_OWN_MESSAGES = 3;
/** The characters of a message that a hit shows at the most. */
const SNIPPET_CHARS = 400;
/** The characters ahead of the word that a hit is shown around. */
const SNIPPET_LEAD_CHARS = 120;

function textOf(content: unknown): string {
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return content
        .map((part: { type?: unknown; text?: unknown }) =>
            part?.type === "text" && typeof part.text === "string" ? part.text : "",
        )
        .join("\n");
}

const wordsOf = (text: string): string[] =>
    text
        .toLowerCase()
        .split(/[^\p{L}\p{N}]+/u)
        .filter((word) => word !== "");

/** The words that the daemon leaves out of a question to the summaries (`USER_HINT_STOPWORDS` in `transform.rs`). */
const LEFT_OUT = new Set(
    "and are but for from have into not that the this use was with you your".split(" "),
);

/** The words of a question as the daemon takes them for the summaries: each once, of three characters or more. */
const askedWords = (query: string): string[] => [
    ...new Set(wordsOf(query).filter((word) => [...word].length >= 3 && !LEFT_OUT.has(word))),
];

/** What an id of the daemon's has ahead of the entry's own id where it names a row of Pi or a custom message. */
const RESERVED = /^eidnara:[^:]*:/;

/**
 * The part of `branch` that the stored summaries stand for, as the first and the last index of it, where `ends` are
 * the ids of the messages that the stored summaries end on. `undefined` where none of them is on the branch. The
 * summaries stand one behind the other, so the part reaches to the last of their ends. It begins at the branch's
 * first entry, or at the newest compaction up to the first end: behind a reset, in a fork and behind a compaction of
 * Pi's own the daemon's first message is that row, and what stands ahead of it is under no stored summary.
 */
export function coveredPart(
    branch: readonly OwnEntry[],
    ends: readonly string[],
): { from: number; to: number } | undefined {
    const place = new Map(branch.map(({ id }, index) => [id, index]));
    const held = ends
        .map((id) => place.get(id.replace(RESERVED, "")))
        .filter((index): index is number => index !== undefined);
    if (held.length === 0) return undefined;
    const first = Math.min(...held);
    let from = 0;
    for (let index = 0; index <= first; index += 1)
        if (branch[index]?.type === "compaction") from = index;
    return { from, to: Math.max(...held) };
}

/**
 * The messages of the user and the assistant on `branch`, root first, that Pi sends no more: those ahead of the entry
 * that the newest compaction keeps from. None where the branch has no compaction, since Pi then sends each message.
 * With `ends`, those of them that no stored summary stands for.
 */
export function unsentMessages(
    branch: readonly OwnEntry[],
    ends?: readonly string[],
): { entryId: string; role: "user" | "assistant"; text: string }[] {
    let keptFrom: string | undefined;
    for (const entry of branch) if (entry.type === "compaction") keptFrom = entry.firstKeptEntryId;
    const end = keptFrom === undefined ? -1 : branch.findIndex(({ id }) => id === keptFrom);
    const covered = ends === undefined ? undefined : coveredPart(branch, ends);
    const unsent: { entryId: string; role: "user" | "assistant"; text: string }[] = [];
    for (const [index, entry] of branch.slice(0, Math.max(end, 0)).entries()) {
        if (covered && covered.from <= index && index <= covered.to) continue;
        const role = entry.message?.role;
        if (entry.type !== "message" || (role !== "user" && role !== "assistant")) continue;
        const text = textOf(entry.message?.content);
        if (text.trim() !== "") unsent.push({ entryId: entry.id, role, text });
    }
    return unsent;
}

/**
 * At most `limit` unsent messages of `branch` that hold `query`, the best first. A message holds it as a summary does
 * for the daemon: by two of its words, or by its one word. A word that few messages hold counts for more, and of two
 * messages that count alike the newer one comes first. With `ends`, the ids of the messages that the stored summaries
 * end on, a message that a stored summary stands for is not looked through.
 */
export function searchOwnMessages(
    branch: readonly OwnEntry[],
    query: string,
    limit = MAX_OWN_MESSAGES,
    ends?: readonly string[],
): OwnMessageHit[] {
    const asked = askedWords(query);
    if (asked.length === 0 || limit <= 0) return [];
    const messages = unsentMessages(branch, ends);
    const holders = new Map<string, number>(asked.map((word) => [word, 0]));
    const held = messages.map(({ text }) => {
        const words = new Set(wordsOf(text));
        const has = asked.filter((word) => words.has(word));
        for (const word of has) holders.set(word, (holders.get(word) ?? 0) + 1);
        return has;
    });
    const weight = (word: string): number =>
        Math.log((messages.length + 1) / ((holders.get(word) ?? 0) + 1)) + 1;
    const need = Math.min(2, asked.length);
    return messages
        .map((message, index) => ({ message, has: held[index] as string[], index }))
        .filter(({ has }) => has.length >= need)
        .map((hit) => ({ ...hit, weight: hit.has.reduce((sum, word) => sum + weight(word), 0) }))
        .sort((one, other) => other.weight - one.weight || other.index - one.index)
        .slice(0, limit)
        .map(({ message, has }) => {
            // The hit is shown around its rarest word.
            const rarest = has.reduce((best, word) => (weight(word) > weight(best) ? word : best));
            const at = Math.max(0, message.text.toLowerCase().indexOf(rarest));
            const from = Math.max(0, at - SNIPPET_LEAD_CHARS);
            const piece = message.text.slice(from, from + SNIPPET_CHARS).trim();
            return {
                entryId: message.entryId,
                role: message.role,
                snippet: `${from > 0 ? "…" : ""}${piece}${from + SNIPPET_CHARS < message.text.length ? "…" : ""}`,
            };
        });
}

const HEADING =
    "From this session's own file, the words as they were written. No stored summary stands for these messages, and a later message can have changed what they say.";

/** `hits` as a part of the search's answer; empty where there is none. */
export function renderOwnMessages(hits: readonly OwnMessageHit[]): string {
    if (hits.length === 0) return "";
    return [
        HEADING,
        ...hits.map(({ entryId, role, snippet }) => `[the ${role}, entry ${entryId}] ${snippet}`),
    ].join("\n\n");
}
