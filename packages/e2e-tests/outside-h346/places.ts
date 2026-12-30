/**
 * Where in one request to a model a made-up word of the shared knowledge stands. The request is in the form of
 * Anthropic's Messages API: `system` (a string or text blocks) and `messages`, each with a string or with blocks
 * of `text`, `tool_use` and `tool_result`.
 */

export type Place =
    | "block" // inside <project-memory>
    | "fold" // inside <session-history> or <session-history-since>
    | "notes" // inside a block of the agent's notes
    | "hint" // inside <eidnara-search-hint>, the pieces of summaries that Eidnara puts beside a message unasked
    | "system" // elsewhere in the system prompt
    | "tool_result" // the answer of a tool call, as the transcript keeps it
    | "tool_use" // the arguments of a tool call that the model made
    | "assistant" // the model's own earlier text
    | "user"; // a message that the user typed, or the task of a sub-session

export type Seen = Record<string, Place[]>;

const WRAPPERS: Array<[RegExp, Place]> = [
    [/<project-memory>[\s\S]*?<\/project-memory>/g, "block"],
    [/<session-history>[\s\S]*?<\/session-history>/g, "fold"],
    // The summaries that were made since the request's history block was built stand in a block of their own.
    [/<session-history-since>[\s\S]*?<\/session-history-since>/g, "fold"],
    [/<session-notes>[\s\S]*?<\/session-notes>/g, "notes"],
    [/<eidnara-search-hint>[\s\S]*?<\/eidnara-search-hint>/g, "hint"],
    [/<instruction name="session_notes">[\s\S]*?<\/instruction>/g, "notes"],
];

/** The places of `word` in `text`, where `outside` names the place of text that no wrapper holds. */
function inText(text: string, word: string, outside: Place): Place[] {
    if (!text.includes(word)) return [];
    const places = new Set<Place>();
    let rest = text;
    for (const [wrapper, place] of WRAPPERS) {
        rest = rest.replace(wrapper, (held) => {
            if (held.includes(word)) places.add(place);
            return "";
        });
    }
    if (rest.includes(word)) places.add(outside);
    return [...places];
}

const textOf = (content: unknown): string => {
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return content === undefined ? "" : JSON.stringify(content);
    return content
        .map((inner) =>
            inner && typeof inner === "object" && typeof (inner as { text?: unknown }).text === "string"
                ? (inner as { text: string }).text
                : JSON.stringify(inner),
        )
        .join("\n");
};

/** For each word, the places of it in the request `body`; a word that stands nowhere has no entry. */
export function placesOf(body: Record<string, unknown>, words: readonly string[]): Seen {
    const seen: Seen = {};
    const add = (word: string, places: Place[]) => {
        if (places.length === 0) return;
        seen[word] = [...new Set([...(seen[word] ?? []), ...places])];
    };
    const system = textOf(body.system);
    for (const word of words) add(word, inText(system, word, "system"));
    const messages = Array.isArray(body.messages) ? body.messages : [];
    for (const message of messages as Array<{ role?: string; content?: unknown }>) {
        const own: Place = message.role === "assistant" ? "assistant" : "user";
        const blocks = Array.isArray(message.content)
            ? (message.content as Array<Record<string, unknown>>)
            : [{ type: "text", text: textOf(message.content) }];
        for (const block of blocks) {
            for (const word of words) {
                if (block.type === "tool_result") {
                    if (textOf(block.content).includes(word)) add(word, ["tool_result"]);
                } else if (block.type === "tool_use") {
                    if (JSON.stringify(block.input ?? {}).includes(word)) add(word, ["tool_use"]);
                } else {
                    add(word, inText(textOf(block.text ?? block), word, own));
                }
            }
        }
    }
    return seen;
}

/** One line a request: `name=place+place`, or `none`. */
export function tally(seen: Seen, names: Record<string, string>): string {
    const cells = Object.entries(seen).map(
        ([word, places]) => `${names[word] ?? word}=${places.join("+")}`,
    );
    return cells.length === 0 ? "none" : cells.join(" ");
}
