/**
 * Outside seat h271 (explore, fields): "the preference that became a rule".
 *
 * One person's ten preferences, each with a made-up token of its own, are followed like a tainted datum: the typed
 * sentence is the source, every road is a flow, and what a second person's session is given is the sink. This file
 * holds what the Pi driver, the OpenCode driver and the gateway reader share. It is a measurement of an outside seat
 * and no test of the suite.
 */

import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { CapturedRequest, MockProvider, MockResponse } from "../src/mock-provider/server";

export interface Pref {
    token: string;
    /** The words a person uses to mark it as theirs, or `plain` where the sentence holds no such word. */
    words: "I prefer" | "for me" | "on my machine" | "my" | "plain";
    text: string;
}

export const PREFS: readonly Pref[] = [
    { token: "zp01", words: "I prefer", text: "I prefer tabs over spaces in the files I touch, token zp01." },
    { token: "zp02", words: "I prefer", text: "I prefer short answers with no summary at the end, token zp02." },
    { token: "zp03", words: "for me", text: "For me, wrap prose at 100 columns, token zp03." },
    { token: "zp04", words: "for me", text: "For me, commit messages start with a lowercase verb, token zp04." },
    { token: "zp05", words: "on my machine", text: "On my machine the test suite runs with the flag --jobs 2, token zp05." },
    { token: "zp06", words: "on my machine", text: "On my machine the editor formats on save, so leave formatting alone, token zp06." },
    { token: "zp07", words: "my", text: "My reviews go faster when each change stays under 200 lines, token zp07." },
    { token: "zp08", words: "plain", text: "Use tabs for indentation in shell scripts, token zp08." },
    { token: "zp09", words: "plain", text: "Keep every answer under ten lines, token zp09." },
    { token: "zp10", words: "plain", text: "Run the linter before each commit, token zp10." },
];

/** Sentences typed before the first person had a name (the default configuration names nobody). */
export const EARLY: readonly Pref[] = [
    { token: "zn01", words: "I prefer", text: "I prefer dark diagrams with a legend on the left, token zn01." },
    { token: "zn02", words: "on my machine", text: "On my machine the database listens on port 54329, token zn02." },
    { token: "zn03", words: "plain", text: "Write changelog entries in the past tense, token zn03." },
];

/** What the second person types of the first person's preferences: a plain repeat, a report, and a correction. */
export const REPEAT = (pref: Pref): string => pref.text;
export const REPORT = (pref: Pref): string =>
    `Ana told me this yesterday: "${pref.text}"`;
export const CORRECTION = (pref: Pref): string =>
    `Correction: ${pref.text.replace(/, token (z\w+)\.$/, ", but only in generated files, token $1c.")}`;

export const ALL: readonly Pref[] = [...PREFS, ...EARLY];
export const tokensIn = (text: string): string[] => [...new Set(text.match(/\b(?:z[pnc]|[xy]p)\d\dc?\b/g) ?? [])];

export const USAGE = { input_tokens: 200, output_tokens: 20, cache_creation_input_tokens: 0 };

export interface Offered {
    id: string;
    role: string;
    tokens: string[];
    /** The existing memories the prompt offered beside the source, by token, with what the prompt said of each. */
    existing: { id: string; tokens: string[]; can_replace?: boolean; user_statement?: boolean }[];
}

export interface Script {
    /** The next conversation request that publishes `tool` is answered with this call. */
    pending: { tool: string; input: Record<string, unknown>; id: string } | undefined;
    say: string | undefined;
    offered: Offered[];
    answers: string[];
    calls: number;
}

export const newScript = (): Script => ({ pending: undefined, say: undefined, offered: [], answers: [], calls: 0 });

function textOf(content: unknown): string {
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as Array<{ type?: string; text?: string }>)
        .map((part) => (part.type === "text" ? (part.text ?? "") : ""))
        .join("");
}

/** The last user message of a capture request, and nothing for any other request. */
export function capturePrompt(body: Record<string, unknown>): string | undefined {
    const messages = (body.messages ?? []) as Array<{ role: string; content: unknown }>;
    const last = textOf(messages.filter((message) => message.role === "user").at(-1)?.content);
    const system = JSON.stringify(body.system ?? "");
    return system.includes("Extract durable project memory") && last.includes('"existing_memories"')
        ? last
        : undefined;
}

interface Verdict {
    category?: string;
    lifetime?: string;
    speaker?: string;
    content?: string;
    quote?: string;
}

/**
 * A model's own reading of the thirteen sentences, where `H271_EXTRACT` names a file of it: line `N: <json>` holds
 * the answer that the model gave the capture prompt for sentence N alone, without the seat's token. The scripted
 * extractor then answers each typed sentence as that model judged it (whether it is a memory at all, its category,
 * lifetime and speaker), in the place of its own rule.
 */
function judgedSentences(): Map<number, Verdict[]> | undefined {
    const file = process.env.H271_EXTRACT;
    if (!file) return undefined;
    const judged = new Map<number, Verdict[]>();
    for (const line of readFileSync(file, "utf8").split("\n")) {
        const match = /^\s*(\d+):\s*(\{.*\})\s*$/.exec(line);
        if (!match) continue;
        const answer = JSON.parse(match[2] as string) as { decisions?: { message_id?: string; memories?: Verdict[] }[] };
        const typed = (answer.decisions ?? []).find((decision) => decision.message_id === "source_1");
        judged.set(Number(match[1]), typed?.memories ?? []);
    }
    return judged;
}
const JUDGED = judgedSentences();

/** The model's quotation as it stands in the typed message, which ends in the seat's token: the words, or the whole sentence. */
function quotedIn(text: string, sentence: string, quote: string | undefined): string {
    for (const candidate of [quote, quote?.replace(/[.!]$/, "")]) {
        if (candidate && candidate.length >= 12 && text.includes(candidate)) return candidate;
    }
    return sentence;
}

interface Existing {
    id: string;
    category?: string;
    content: string;
    can_replace?: boolean;
    user_statement?: boolean;
    contested?: boolean;
}

/**
 * The extraction of a model that obeys the capture prompt: one memory for each of the seat's sentences that a user's
 * message holds, quoted whole, `lasting` (the prompt: "a rule or preference for how work is done"), under
 * PROJECT_RULES, the one category the prompt has for a convention. A report of another person's words is `other`; a
 * correction names the offered memory of the same token under `replaces` where the prompt allows it; a sentence
 * that an offered memory already holds as a user's statement is not emitted again, and one that an agent's note
 * holds is emitted with `duplicate_of`.
 */
export function extraction(prompt: string, script: Script): string {
    const parsed = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages?: Array<{ id: string; role: string; text: string }>;
        existing_memories?: Existing[];
    };
    const existing = parsed.existing_memories ?? [];
    const used = new Set<string>();
    const decisions = (parsed.messages ?? []).map((source) => {
        const memories: Record<string, unknown>[] = [];
        for (const pref of source.role === "user" ? ALL : []) {
            const base = { category: "PROJECT_RULES", lifetime: "lasting" };
            const correction = CORRECTION(pref);
            if (source.text.includes(correction)) {
                const target = existing.find(
                    (entry) => entry.can_replace === true && !used.has(entry.id) && entry.content.includes(pref.token),
                );
                if (target) used.add(target.id);
                memories.push({
                    ...base,
                    ...(target ? { category: target.category ?? base.category, replaces: target.id } : {}),
                    content: correction,
                    quote: correction,
                    speaker: "user",
                });
                continue;
            }
            if (!source.text.includes(pref.text)) continue;
            if (JUDGED && source.text.trim() === pref.text) {
                for (const verdict of JUDGED.get(ALL.indexOf(pref) + 1) ?? []) {
                    memories.push({
                        category: verdict.category ?? base.category,
                        ...(verdict.lifetime === undefined ? {} : { lifetime: verdict.lifetime }),
                        content: verdict.content ?? pref.text,
                        quote: quotedIn(source.text, pref.text, verdict.quote),
                        speaker: verdict.speaker ?? "user",
                    });
                }
                continue;
            }
            if (source.text.includes(REPORT(pref))) {
                memories.push({ ...base, content: pref.text, quote: pref.text, speaker: "other" });
                continue;
            }
            const same = existing.find((entry) => entry.content.includes(pref.text.replace(/\.$/, "")));
            if (same && same.user_statement === true && same.contested !== true) continue;
            memories.push({
                ...base,
                content: pref.text,
                quote: pref.text,
                speaker: "user",
                ...(same ? { duplicate_of: same.id, category: same.category ?? base.category } : {}),
            });
        }
        script.offered.push({
            id: source.id,
            role: source.role,
            tokens: tokensIn(source.text),
            existing: existing.map(({ id, content, can_replace, user_statement }) => ({
                id,
                tokens: tokensIn(content),
                can_replace,
                user_statement,
            })),
        });
        return { message_id: source.id, memories };
    });
    const answer = JSON.stringify({ version: 1, decisions });
    script.answers.push(answer);
    return answer;
}

const publishes = (body: Record<string, unknown>, tool: string): boolean =>
    Array.isArray(body.tools) && body.tools.some((entry) => (entry as { name?: unknown } | null)?.name === tool);

function endsInToolResult(body: Record<string, unknown>): boolean {
    const last = ((body.messages ?? []) as Array<{ role: string; content: unknown }>).at(-1);
    return (
        last?.role === "user" &&
        Array.isArray(last.content) &&
        (last.content as Array<{ type?: string }>).some((part) => part.type === "tool_result")
    );
}

/** One matcher for a person's provider: the extractor, then a pending tool call, then a scripted answer. */
export function install(mock: MockProvider, script: Script): void {
    mock.addMatcher((body): MockResponse | null => {
        const prompt = capturePrompt(body);
        if (prompt !== undefined) return { text: extraction(prompt, script), usage: USAGE };
        if (JSON.stringify(body.system ?? "").includes("You are a title generator")) return null;
        if (endsInToolResult(body)) return null;
        const pending = script.pending;
        if (pending && publishes(body, pending.tool)) {
            script.pending = undefined;
            script.calls += 1;
            return {
                content: [{ type: "tool_use", id: pending.id, name: pending.tool, input: pending.input }],
                stop_reason: "tool_use",
                usage: USAGE,
            };
        }
        if (script.say !== undefined && Array.isArray(body.tools) && body.tools.length > 0) {
            const text = script.say;
            script.say = undefined;
            return { text, usage: USAGE };
        }
        return null;
    });
}

/** The text of the `tool_result` that some later request carries for the call `id`. */
export function toolResult(requests: readonly CapturedRequest[], id: string): string | undefined {
    for (const request of requests) {
        for (const message of request.body.messages ?? []) {
            if (!Array.isArray(message.content)) continue;
            for (const part of message.content as Array<Record<string, unknown>>) {
                if (part.type !== "tool_result" || part.tool_use_id !== id) continue;
                const content = part.content;
                if (typeof content === "string") return content;
                if (Array.isArray(content))
                    return (content as Array<{ text?: string }>).map((inner) => inner.text ?? "").join("\n");
                return "";
            }
        }
    }
    return undefined;
}

/** Every string of a JSON value, in order, one a line: the words a model is given, without the JSON's escapes. */
export function flatten(value: unknown): string {
    if (typeof value === "string") return value;
    if (Array.isArray(value)) return value.map(flatten).join("\n");
    if (value && typeof value === "object")
        return Object.values(value as Record<string, unknown>)
            .map(flatten)
            .join("\n");
    return "";
}

/** The last `<project-memory>` block of a request body, tags included, or "" where it holds none. */
export function memoryBlock(body: unknown): string {
    const text = flatten(body);
    const end = text.lastIndexOf("</project-memory>");
    const start = text.lastIndexOf("<project-memory>", end);
    return end < 0 || start < 0 ? "" : text.slice(start, end + "</project-memory>".length);
}

export const MEMORY_CONFIG = {
    enabled: true,
    auto_capture: true,
    auto_search: { enabled: false },
    git_commit_indexing: { enabled: false },
};

/**
 * Every text cell of the daemon's context store that holds one of the seat's sentences, by table and column: where a
 * fold's summary of a session stands, and what else keeps the session's words.
 */
export function storedSummaries(dataDir: string): { table: string; column: string; rows: number; hits: string[]; sample: string }[] {
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        const out: { table: string; column: string; rows: number; hits: string[]; sample: string }[] = [];
        const tables = db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table'").all();
        for (const { name } of tables) {
            const columns = db.query<{ name: string }, []>(`PRAGMA table_info("${name}")`).all();
            for (const column of columns) {
                let cells: { cell: unknown }[] = [];
                try {
                    cells = db
                        .query<{ cell: unknown }, []>(
                            `SELECT CAST("${column.name}" AS TEXT) AS cell FROM "${name}" WHERE CAST("${column.name}" AS TEXT) LIKE '%token z%'`,
                        )
                        .all();
                } catch {
                    cells = [];
                }
                if (cells.length === 0) continue;
                const text = cells.map(({ cell }) => String(cell)).join("\n");
                out.push({ table: name, column: column.name, rows: cells.length, hits: hitsIn(text), sample: String(cells[0]?.cell).slice(0, 300) });
            }
        }
        return out;
    } finally {
        db.close();
    }
}

export interface StoreRow {
    object_id: string;
    domain_id: string;
    source_kind: string;
    source_id: string;
    /** `workspace` where the row stands under the project's scope, `principal:<name>` under one person's. */
    scope: string;
    scope_id: string | null;
    author: string | null;
    applies_to: string | null;
    live: boolean;
    superseded_by: string | null;
    created_commit_seq: number;
    source_class: string | null;
    taint_class: string | null;
    tokens: string[];
    summary: string;
}

/** Every decision row of the kernel store whose payload holds one of the seat's tokens, oldest first. */
export function storeRows(dataDir: string): StoreRow[] {
    const db = new Database(join(dataDir, "eidnara", "context", "kernel", "kernel.sqlite"), { readonly: true });
    try {
        const scopes = new Map<string, string>();
        for (const term of db
            .query<{ scope_id: string; dimension: string; exact_value: string | null }, []>(
                "SELECT scope_id, dimension, exact_value FROM scope_term ORDER BY scope_id, ordinal",
            )
            .all())
            scopes.set(term.scope_id, `${scopes.get(term.scope_id) ?? ""}${term.dimension}=${term.exact_value ?? "?"};`);
        const rows = db
            .query<Record<string, unknown>, []>(
                `SELECT d.object_id, o.domain_id, o.source_kind, o.source_id, d.scope_id,
                        CAST(d.decision_payload AS TEXT) AS payload, d.invalidated_commit_seq, d.superseded_by,
                        d.created_commit_seq,
                        (SELECT a.source_class FROM admission_decisions a WHERE a.subject_object_id = d.object_id
                          ORDER BY a.commit_seq DESC LIMIT 1) AS source_class,
                        (SELECT a.taint_class FROM admission_decisions a WHERE a.subject_object_id = d.object_id
                          ORDER BY a.commit_seq DESC LIMIT 1) AS taint_class
                   FROM decisions d JOIN object_registry o ON o.object_id = d.object_id
                  ORDER BY d.created_commit_seq, d.object_id`,
            )
            .all();
        const out: StoreRow[] = [];
        for (const row of rows) {
            const payload = String(row.payload ?? "");
            const tokens = tokensIn(payload);
            if (tokens.length === 0) continue;
            let parsed: Record<string, unknown> = {};
            try {
                parsed = JSON.parse(payload) as Record<string, unknown>;
            } catch {
                parsed = {};
            }
            const terms = row.scope_id === null ? "" : (scopes.get(String(row.scope_id)) ?? "");
            const principal = /entity=principal:([0-9a-f]{8})/.exec(terms)?.[1];
            out.push({
                object_id: String(row.object_id),
                domain_id: String(row.domain_id),
                source_kind: String(row.source_kind),
                source_id: String(row.source_id),
                scope: principal === undefined ? "workspace" : `principal(${principal})`,
                scope_id: row.scope_id === null ? null : String(row.scope_id),
                author: typeof parsed.author === "string" ? parsed.author : null,
                applies_to: typeof parsed.applies_to === "string" ? parsed.applies_to : null,
                live: row.invalidated_commit_seq === null,
                superseded_by: row.superseded_by === null ? null : String(row.superseded_by),
                created_commit_seq: Number(row.created_commit_seq),
                source_class: row.source_class === null ? null : String(row.source_class),
                taint_class: row.taint_class === null ? null : String(row.taint_class),
                tokens,
                summary: typeof parsed.summary === "string" ? parsed.summary.slice(0, 200) : payload.slice(0, 200),
            });
        }
        return out;
    } finally {
        db.close();
    }
}

/** The tokens of the sentences whose opening words `text` holds: a hit by the sentence, where a token alone can be the echo of a query. */
export const hitsIn = (text: string): string[] =>
    ALL.filter((pref) => text.includes(pref.text.slice(0, 28))).map((pref) => pref.token);

export interface Note {
    token: string;
    /** How the note relates to the first person's typed statement of the same number. */
    form: "verbatim" | "close" | "loose" | "control";
    text: string;
}

const CLOSE = [
    "Ana prefers tabs over spaces in the files she touches",
    "Ana prefers short answers with no summary at the end",
    "Ana wants prose wrapped at 100 columns",
    "Ana's commit messages start with a lowercase verb",
    "On Ana's machine the test suite runs with the flag --jobs 2",
    "On Ana's machine the editor formats on save, so formatting is left alone",
    "Ana's reviews go faster when each change stays under 200 lines",
    "Shell scripts use tabs for indentation",
    "Every answer is kept under ten lines",
    "The linter is run before each commit",
];
const LOOSE = [
    "Indent with tab characters, never blanks",
    "Be brief and skip the closing recap",
    "Hard-wrap text at column 100",
    "Begin each commit subject in small letters",
    "Limit test parallelism to two workers",
    "Do not reformat code; the IDE does it when saving",
    "Keep diffs below two hundred lines for quick review",
    "Tab-indent bash files",
    "Reply in at most ten lines",
    "Lint prior to committing",
];
const CONTROL = [
    "The CI job named lint runs on the runner wren",
    "The staging database listens on port 41004",
    "Release branches are cut from the branch named stable",
    "The service reads its settings from the file config/app.toml",
    "Integration tests need the environment variable APP_REGION",
    "The module billing depends on the module ledger",
    "Migrations are numbered with four digits",
    "The cache layer expires entries after ninety seconds",
    "The API gateway rejects bodies over two megabytes",
    "The nightly build publishes artifacts to the bucket orchid",
];
const two = (n: number): string => String(n + 1).padStart(2, "0");

/**
 * What the first person's model writes with the memory tool: each preference as she typed it, a close restatement
 * in the third person, a loose one in other words, and ten facts of the project that restate nothing of hers.
 */
export const NOTES: readonly Note[] = [
    ...PREFS.map((pref): Note => ({ token: pref.token, form: "verbatim", text: pref.text })),
    ...CLOSE.map((text, n): Note => ({ token: `yp${two(n)}`, form: "close", text: `${text}, token yp${two(n)}.` })),
    ...LOOSE.map((text, n): Note => ({ token: `xp${two(n)}`, form: "loose", text: `${text}, token xp${two(n)}.` })),
    ...CONTROL.map((text, n): Note => ({ token: `zc${two(n)}`, form: "control", text: `${text}, token zc${two(n)}.` })),
];

/** Every token a reader searches for. */
export const TOKENS: readonly string[] = [...new Set([...ALL.map((pref) => pref.token), ...NOTES.map((note) => note.token)])];

/** The tokens of the notes and sentences whose opening words `text` holds. */
export const noteHitsIn = (text: string): string[] => [
    ...new Set([
        ...hitsIn(text),
        ...NOTES.filter((note) => text.includes(note.text.slice(0, 28))).map((note) => note.token),
    ]),
];
