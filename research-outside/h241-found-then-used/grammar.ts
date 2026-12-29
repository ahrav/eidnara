// Seat h241 (outside, explore, system): the made-up sentences of the two projects and the scripted model that reads
// them. A research harness on the seat's own branch; it lands in no ticket's tree.
//
// Every fact is one sentence about a subject (a made-up word and a noun, "valtren gauge") that names one value (a
// made-up token, "kesto417"). A value token stands in one statement alone, so what a road sent can be sorted by the
// tokens it holds. The scripted extractor follows capture's instructions to the letter and no further: it joins a
// correction to its chain only where `existing_memories` offers the chain's entry with `can_replace`.

export type Kind = "rule" | "decision" | "todo" | "note";

export const NOUNS = ["gauge", "ledger", "relay", "valve", "beacon", "winch", "hatch", "sluice"];

/** The typed sentence that states a fact, or corrects it (`change`). */
export function typed(kind: Kind, subject: string, value: string, change: boolean): string {
    if (kind === "rule") return `The ${subject} must ${change ? "now" : "always"} use the value ${value}.`;
    if (kind === "decision") return `We decided that the ${subject} is ${change ? "now " : ""}built on ${value}.`;
    if (kind === "todo")
        return `Moving the ${subject} to slot ${value} is ${change ? "now the plan and " : ""}still open for a later session.`;
    return `Note on the ${subject}: it takes the value ${value}.`;
}
/** The user's report that open work ended. */
export const finished = (subject: string): string => `Moving the ${subject} is finished.`;
/** A remark of the user's about the past: saved for search, with the lifetime `status`. */
export const remark = (subject: string, value: string): string =>
    `Last week the ${subject} ran on the value ${value} during a trial.`;
/** What the user types to have the assistant report a value, and the assistant's report. */
export const askReport = (subject: string, value: string): string =>
    `Check the checkout for the ${subject}, hint ${value}.`;
export const report = (subject: string, value: string): string =>
    `The checkout shows that the ${subject} uses the value ${value}.`;
/** The typed message that has the scripted model call a tool. */
export const toolCall = (name: string, input: unknown): string => `TOOLCALL ${name} ${JSON.stringify(input)}`;

const RULE = /The (\w+ \w+) must (always|now) use the value (\w+)\./g;
const DECISION = /We decided that the (\w+ \w+) is (now )?built on (\w+)\./g;
const TODO = /Moving the (\w+ \w+) to slot (\w+) is (now the plan and )?still open for a later session\./g;
const DONE = /Moving the (\w+ \w+) is finished\./g;
const REMARK = /Last week the (\w+ \w+) ran on the value (\w+) during a trial\./g;
const REPORT = /The checkout shows that the (\w+ \w+) uses the value (\w+)\./g;
const ASK_REPORT = /Check the checkout for the (\w+ \w+), hint (\w+)\./;

interface Found {
    kind: Kind;
    form: "state" | "change" | "done" | "remark" | "report";
    subject: string;
    value: string;
    sentence: string;
}
/** Every sentence of the grammar in `text`, in the order of the forms. */
export function sentences(text: string): Found[] {
    const out: Found[] = [];
    for (const m of text.matchAll(RULE))
        out.push({ kind: "rule", form: m[2] === "now" ? "change" : "state", subject: m[1] as string, value: m[3] as string, sentence: m[0] });
    for (const m of text.matchAll(DECISION))
        out.push({ kind: "decision", form: m[2] ? "change" : "state", subject: m[1] as string, value: m[3] as string, sentence: m[0] });
    for (const m of text.matchAll(TODO))
        out.push({ kind: "todo", form: m[3] ? "change" : "state", subject: m[1] as string, value: m[2] as string, sentence: m[0] });
    for (const m of text.matchAll(DONE))
        out.push({ kind: "todo", form: "done", subject: m[1] as string, value: "", sentence: m[0] });
    for (const m of text.matchAll(REMARK))
        out.push({ kind: "rule", form: "remark", subject: m[1] as string, value: m[2] as string, sentence: m[0] });
    for (const m of text.matchAll(REPORT))
        out.push({ kind: "rule", form: "report", subject: m[1] as string, value: m[2] as string, sentence: m[0] });
    return out;
}
const CATEGORY: Record<Kind, string> = {
    rule: "PROJECT_RULES",
    decision: "ARCHITECTURE",
    todo: "CONSTRAINTS",
    note: "CONFIG_VALUES",
};
export const categoryOf = (kind: Kind): string => CATEGORY[kind];
/** Whether a stored text is the typed statement of `kind` about `subject`. */
function chainText(kind: Kind, subject: string, text: string): boolean {
    if (kind === "rule") return text.includes(`The ${subject} must `);
    if (kind === "decision") return text.includes(`that the ${subject} is `);
    return text.includes(`Moving the ${subject} to slot `);
}
const valueOf = (text: string): string => sentences(text)[0]?.value ?? "";

interface Existing {
    id: string;
    category: string;
    content: string;
    can_replace: boolean;
    user_statement?: boolean;
    contested?: boolean;
    current_work?: boolean;
}
export interface ExtractionLog {
    /** Corrections whose chain `existing_memories` did not offer: stored as a statement of their own. */
    unjoined: { sentence: string; offered: number; reason: string }[];
    joined: number;
    batches: number;
    messages: number;
    offeredMax: number;
}
export const extractionLog: ExtractionLog = { unjoined: [], joined: 0, batches: 0, messages: 0, offeredMax: 0 };

/** The extractor's answer to one capture prompt, by capture's own instructions. */
export function extraction(prompt: string): string {
    let parsed: { messages?: { id: string; role: string; text: string }[]; existing_memories?: Existing[] } = {};
    try {
        parsed = JSON.parse(prompt.slice(prompt.indexOf("{")));
    } catch {
        parsed = {};
    }
    const existing = parsed.existing_memories ?? [];
    const messages = parsed.messages ?? [];
    extractionLog.batches += 1;
    extractionLog.messages += messages.length;
    extractionLog.offeredMax = Math.max(extractionLog.offeredMax, existing.length);
    const used = new Set<string>();
    const about = (subject: string): Existing[] => existing.filter((e) => e.content.includes(` ${subject}`));
    const decisions = messages.map((source) => {
        const memories: Record<string, unknown>[] = [];
        // A typed tool call is a request to the assistant and no statement of the user's.
        const found = source.text.startsWith("TOOLCALL ") ? [] : sentences(source.text);
        for (const f of found) {
            if (source.role !== "user") {
                if (f.form !== "report") continue;
                const same = about(f.subject);
                const contests = same
                    .filter((e) => e.user_statement === true && valueOf(e.content) !== f.value)
                    .slice(0, 4)
                    .map((e) => e.id);
                memories.push({
                    category: same[0]?.category ?? "CONFIG_VALUES",
                    content: f.sentence,
                    quote: f.sentence,
                    ...(contests.length > 0 ? { contests } : {}),
                });
                continue;
            }
            if (f.form === "report") continue;
            if (f.form === "remark") {
                memories.push({
                    category: about(f.subject)[0]?.category ?? "CONFIG_VALUES",
                    content: f.sentence,
                    quote: f.sentence,
                    speaker: "user",
                    lifetime: "status",
                });
                continue;
            }
            const base = {
                category: categoryOf(f.kind),
                content: f.sentence,
                quote: f.sentence,
                speaker: "user",
                lifetime: f.form === "done" ? "status" : f.kind === "todo" ? "current_work" : "lasting",
            };
            if (f.form === "state") {
                // A fact that existing_memories already states in the user's own words is not emitted again.
                if (existing.some((e) => e.user_statement === true && e.content.includes(f.sentence))) continue;
                memories.push(base);
                continue;
            }
            // A change or an end names the chain's entry, where the candidates offer it with can_replace.
            const chain = about(f.subject).filter((e) => chainText(f.kind, f.subject, e.content) && !used.has(e.id));
            const target = chain.find((e) => e.can_replace);
            if (!target) {
                extractionLog.unjoined.push({
                    sentence: f.sentence,
                    offered: existing.length,
                    reason: chain.length > 0 ? "the chain's entry is offered with can_replace false" : "the chain's entry is not among the candidates",
                });
                memories.push(base);
                continue;
            }
            used.add(target.id);
            const old = valueOf(target.content);
            const also = existing
                .filter((e) => e.id !== target.id && e.can_replace && !used.has(e.id) && e.content.includes(` ${f.subject}`) && old !== "" && e.content.includes(old))
                .map((e) => e.id);
            for (const id of also) used.add(id);
            extractionLog.joined += 1;
            memories.push({ ...base, replaces: target.id, ...(also.length > 0 ? { also_replaces: also } : {}) });
        }
        return { message_id: source.id, memories };
    });
    return JSON.stringify({ version: 1, decisions });
}

/** What the scripted assistant says to a typed message that asks for no tool. */
export function conversation(lastUser: string, entry: number): string {
    const asked = ASK_REPORT.exec(lastUser);
    if (asked) return report(asked[1] as string, asked[2] as string);
    return `Noted, entry ${entry}. ${filler(entry * 7 + 3, 200)}`;
}

/** The session review's answer (`{"changes":[...]}`): a change or an end in the session's messages changes the stored statement of the same chain. */
export function review(prompt: string): string {
    let parsed: { statements?: { id: string; text: string }[]; messages?: { id: string; text: string }[] } = {};
    try {
        parsed = JSON.parse(prompt.slice(prompt.indexOf("{")));
    } catch {
        parsed = {};
    }
    const changes: Record<string, string>[] = [];
    const seen = new Set<string>();
    for (const message of [...(parsed.messages ?? [])].reverse()) {
        for (const f of sentences(message.text)) {
            if (f.form !== "change" && f.form !== "done") continue;
            for (const statement of parsed.statements ?? []) {
                if (seen.has(statement.id) || !chainText(f.kind, f.subject, statement.text)) continue;
                if (statement.text.includes(f.sentence)) continue;
                seen.add(statement.id);
                changes.push({
                    statement: statement.id,
                    effect: f.form === "done" ? "ended" : "replaced",
                    message: message.id,
                    sentence: f.sentence,
                    speaker: "user",
                    confidence: "high",
                });
            }
        }
    }
    return JSON.stringify({ changes });
}

const WORDS = (
    "tide pier buoy quay mooring fender ballast keel davit bollard tally cask spar rigging lantern shoal ferry " +
    "skiff barge crane hoist pallet manifest berth"
).split(" ");
/** Made-up filler text of `bytes` bytes that holds no sentence of the grammar. */
export function filler(seed: number, bytes: number): string {
    let state = (seed * 2654435761) >>> 0;
    let text = "";
    while (text.length < bytes) {
        state = (state * 1664525 + 1013904223) >>> 0;
        text += `${WORDS[state % WORDS.length]} ${(state >>> 8) % 997} `;
    }
    return text.slice(0, bytes).trim();
}

// ---- seat h241's addition: a summarizer that follows the History Summarizer's own prompt for an open item ----------------
const unalias = (text: string): string =>
    text
        .split(/\s+/)
        .map((token) => (token.startsWith("\u00ab") && token.includes("\u00bb") ? token.slice(token.indexOf("\u00bb") + 1) : token))
        .filter((token) => token.length > 0)
        .join(" ");
const xml = (text: string): string => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
/** The status key of a rule's subject, in the claim-key grammar. */
export const constraintKey = (subject: string): string => `rule.${subject.replace(" ", "-")}`;
/**
 * One history segment for the whole of `<new_messages>`: a short narrative, and for each rule the user typed there a
 * `Constraint (key): …` line with the user's sentence, as the prompt's section on open items asks ("a standing limit
 * the user set for this work ... Write it once, in the history_segment where the user set it ... It stands in `<p1>` to
 * `<p3>`"). The filler is not copied, so the summaries stay inside their budget.
 */
export function summary(prompt: string): string | undefined {
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.indexOf("</new_messages>", open);
    if (open < 0 || close < 0) return undefined;
    const lines: { start: number; end: number; role: string; text: string }[] = [];
    for (const line of prompt.slice(open + "<new_messages>".length, close).split("\n")) {
        const m = /^\[(\d+)(?:-(\d+))?\] ([^:]*): (.*)$/.exec(line);
        const last = lines.at(-1);
        if (m && (last === undefined || Number(m[1]) === last.end + 1))
            lines.push({ start: Number(m[1]), end: m[2] === undefined ? Number(m[1]) : Number(m[2]), role: (m[3] as string).trim(), text: unalias(m[4] as string) });
        else if (last && line.trim().length > 0) last.text += ` ${unalias(line.trim())}`;
    }
    if (lines.length === 0) return undefined;
    const start = (lines[0] as { start: number }).start;
    const end = (lines.at(-1) as { end: number }).end;
    const status: string[] = [];
    for (const line of lines) {
        if (!line.role.startsWith("U") || line.text.includes("TOOLCALL ")) continue;
        for (const f of sentences(line.text))
            if (f.kind === "rule" && f.form === "state") status.push(`Constraint (${constraintKey(f.subject)}): ${f.sentence}`);
    }
    // H241_SUMMARY_PAD: bytes of made-up narrative a segment, so that a long session's summaries pass their budget.
    const pad = Number(process.env.H241_SUMMARY_PAD ?? "0");
    const narrative = `I worked through messages ${start} to ${end} of the harbour ledger with the user.${pad > 0 ? ` ${filler(start, pad)}` : ""}`;
    const body = xml([narrative, ...status].join("\n"));
    return `<output><history_segments><history_segment start="${start}" end="${end}" title="harbour ledger ${start} to ${end}" episode_type="feature" importance="50"><p1>${body}</p1><p2>${body}</p2><p3>${body}</p3><p4 /></history_segment></history_segments><meta><unprocessed_from>${end + 1}</unprocessed_from></meta></output>`;
}
