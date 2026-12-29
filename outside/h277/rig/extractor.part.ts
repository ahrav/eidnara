// ---- the scripted extractor (h277): what a model that follows the capture instructions returns for this walk ----
// A durable fact of this walk is a sentence on a made-up topic word with a made-up value word, in one of three forms:
//   rule:        "For <topic> we use <value>."                  (a user's lasting rule)
//   plan:        "We plan to move <topic> to <value> next week." (a user's open work, lifetime current_work)
//   observation: "Observed that <topic> uses <value>."          (an assistant's report; contests a user's rule of another value)
// A user's sentence on a topic that a stored entry holds with another value replaces that entry where it may.
const RULE = /\bfor (\w+) we use (\w+)/i;
const PLAN = /\bwe plan to move (\w+) to (\w+)/i;
const OBS = /\bobserved that (\w+) uses (\w+)/i;
const factOf = (text: string): { topic: string; value: string; form: "rule" | "plan" | "obs" } | undefined => {
    const r = RULE.exec(text);
    if (r) return { topic: (r[1] as string).toLowerCase(), value: (r[2] as string).toLowerCase(), form: "rule" };
    const p = PLAN.exec(text);
    if (p) return { topic: (p[1] as string).toLowerCase(), value: (p[2] as string).toLowerCase(), form: "plan" };
    const o = OBS.exec(text);
    if (o) return { topic: (o[1] as string).toLowerCase(), value: (o[2] as string).toLowerCase(), form: "obs" };
    return undefined;
};
function sentences(text: string): string[] {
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

interface Existing { id: string; text?: string; content?: string; quote?: string; can_replace?: boolean; user_statement?: boolean; contested?: boolean; [k: string]: unknown }
const existingText = (e: Existing): string => String(e.text ?? e.content ?? e.quote ?? JSON.stringify(e));

function captureAnswer(lastUser: string): string {
    let parsed: { messages?: Array<{ id: string; role: string; text: string }>; existing_memories?: Existing[] } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        /* an unreadable prompt gets no decisions */
    }
    const existing = parsed.existing_memories ?? [];
    const used = new Set<string>();
    return JSON.stringify({
        version: 1,
        decisions: (parsed.messages ?? []).map((source) => {
            const memories: Record<string, unknown>[] = [];
            for (const quote of sentences(source.text)) {
                const fact = factOf(quote);
                if (!fact || quote.includes("?") || quote.includes("{") || /^(CALL|FILL|SAY) /.test(quote) || /TOOL SAID/.test(quote)) continue;
                const about = existing.filter((e) => factOf(existingText(e))?.topic === fact.topic);
                if (source.role === "user" && fact.form !== "obs") {
                    // The same value already held as the user's statement: nothing to emit.
                    if (about.some((e) => e.user_statement === true && factOf(existingText(e))?.value === fact.value)) continue;
                    const memory: Record<string, unknown> = {
                        category: fact.form === "plan" ? "CONSTRAINTS" : "PROJECT_RULES",
                        content: quote,
                        quote,
                        lifetime: fact.form === "plan" ? "current_work" : "lasting",
                        speaker: "user",
                    };
                    const old = about.filter((e) => e.can_replace === true && factOf(existingText(e))?.value !== fact.value && !used.has(e.id));
                    const same = about.find((e) => factOf(existingText(e))?.value === fact.value);
                    if (existsSync(join(DIR, "noreplace"))) {
                        /* the model names no stored rule */
                    } else if (old.length > 0) {
                        memory.replaces = (old[0] as Existing).id;
                        if (old.length > 1) memory.also_replaces = old.slice(1).map((e) => e.id);
                        for (const e of old) used.add(e.id);
                    } else if (same) memory.duplicate_of = same.id;
                    memories.push(memory);
                } else if (source.role !== "user" && fact.form === "obs") {
                    // An assistant's report of what the repository shows: it contests a stored statement of another value.
                    const against = about.filter((e) => factOf(existingText(e))?.value !== fact.value).slice(0, 4);
                    const same = about.find((e) => factOf(existingText(e))?.value === fact.value && factOf(existingText(e))?.form === "obs");
                    if (same) continue;
                    const memory: Record<string, unknown> = { category: "PROJECT_RULES", content: quote, quote };
                    if (against.length > 0) memory.contests = against.map((e) => e.id);
                    memories.push(memory);
                }
            }
            return { message_id: source.id, memories };
        }),
    });
}

function changeAnswer(lastUser: string): string {
    let parsed: { delivered?: Array<{ id: string; text?: string; statement?: string }>; message?: unknown } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        return JSON.stringify({ changes: [] });
    }
    const message = typeof parsed.message === "string" ? parsed.message : JSON.stringify(parsed.message ?? "");
    const changes: Record<string, unknown>[] = [];
    for (const quote of sentences(message)) {
        const fact = factOf(quote);
        if (!fact || fact.form === "obs" || quote.includes("?") || quote.includes("{") || /^(CALL|FILL|SAY) /.test(quote)) continue;
        const target = (parsed.delivered ?? []).find((d) => {
            const f = factOf(String(d.text ?? d.statement ?? JSON.stringify(d)));
            return f !== undefined && f.topic === fact.topic && f.value !== fact.value;
        });
        if (target) changes.push({ quote, changes: target.id, how: "replaces", speaker: "user", sure: true });
    }
    return JSON.stringify({ changes });
}

