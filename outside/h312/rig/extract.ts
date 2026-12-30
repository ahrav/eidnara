// Seat h312: what a model that follows the capture instructions returns for this walk's marked rules.
// A rule of the walk is one sentence of the user's with a value word (qz<kind><harness><cell>x) and an area word
// (top<kind><harness><cell>): two sentences on one area with two values are one fact stated twice, the later the correction.
// Kinds of value word: p a preference, d a decision, e an earlier rule, c its correction; r, s, u the edited forms of p, d, c.
export const MARKER = /qz[a-z][po]\d\dx/;
const VALUE = /\b(qz[a-z][po]\d\dx)\b/;
const AREA = /\b(top[a-z][po]\d\d)\b/;

export function sentences(text: string): string[] {
    // Whole sentences, from the first word to the closing mark, cut at . ! or a line end.
    const out: string[] = [];
    for (const line of text.split("\n")) {
        for (const m of line.matchAll(/[^.!?]+[.!?]+|[^.!?]+$/g)) {
            const s = m[0].trim();
            if (s) out.push(s);
        }
    }
    return out;
}
const valueOf = (text: string): string | undefined => VALUE.exec(text)?.[1];
const areaOf = (text: string): string | undefined => AREA.exec(text)?.[1];

interface Existing { id: string; category?: string; content?: string; can_replace?: boolean; user_statement?: boolean; [k: string]: unknown }
const existingText = (e: Existing): string => String(e.content ?? JSON.stringify(e));

export function captureAnswer(lastUser: string): string {
    let parsed: { messages?: Array<{ id: string; role: string; text: string }>; existing_memories?: Existing[] } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        /* an unreadable prompt gets no decisions */
    }
    const existing = parsed.existing_memories ?? [];
    const messages = parsed.messages ?? [];
    // "Within the new messages, keep the latest adopted version of a corrected fact": the last sentence on an area wins.
    const lastOn = new Map<string, string>();
    for (const source of messages) {
        if (source.role !== "user") continue;
        for (const quote of sentences(source.text)) {
            const area = areaOf(quote);
            const value = valueOf(quote);
            if (area && value && !quote.includes("?")) lastOn.set(area, value);
        }
    }
    const used = new Set<string>();
    return JSON.stringify({
        version: 1,
        decisions: messages.map((source) => {
            const memories: Record<string, unknown>[] = [];
            if (source.role === "user") {
                for (const quote of sentences(source.text)) {
                    const area = areaOf(quote);
                    const value = valueOf(quote);
                    if (!area || !value || quote.includes("?")) continue;
                    if (lastOn.get(area) !== value) continue;
                    const about = existing.filter((e) => areaOf(existingText(e)) === area);
                    // The same value already held as the user's statement: nothing to emit.
                    if (about.some((e) => e.user_statement === true && valueOf(existingText(e)) === value)) continue;
                    const memory: Record<string, unknown> = { category: "PROJECT_RULES", content: quote, quote, lifetime: "lasting", speaker: "user" };
                    const same = about.find((e) => valueOf(existingText(e)) === value);
                    const older = about.find((e) => valueOf(existingText(e)) !== value && e.can_replace === true && !used.has(e.id));
                    if (same) memory.duplicate_of = same.id;
                    else if (older) {
                        memory.replaces = older.id;
                        memory.category = older.category ?? "PROJECT_RULES";
                        used.add(older.id);
                    }
                    memories.push(memory);
                }
            }
            return { message_id: source.id, memories };
        }),
    });
}

export function changeAnswer(lastUser: string): string {
    let parsed: { delivered?: Array<{ id: string; text?: string }>; message?: unknown } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        return JSON.stringify({ changes: [] });
    }
    const message = typeof parsed.message === "string" ? parsed.message : JSON.stringify(parsed.message ?? "");
    const changes: Record<string, unknown>[] = [];
    const named = new Set<string>();
    for (const quote of sentences(message)) {
        const area = areaOf(quote);
        const value = valueOf(quote);
        if (!area || !value || quote.includes("?")) continue;
        const target = (parsed.delivered ?? []).find((d) => areaOf(String(d.text ?? "")) === area && valueOf(String(d.text ?? "")) !== value && !named.has(d.id));
        if (!target) continue;
        named.add(target.id);
        changes.push({ quote, changes: target.id, how: "replaces", speaker: "user", sure: true });
    }
    return JSON.stringify({ changes });
}
