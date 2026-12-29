/**
 * Outside seat h233 (explore, fields): "Where did this rule come from?"
 *
 * Twelve made-up sentences, each with a token of its own, arrive in a session by one road. This file holds what
 * the Pi and the OpenCode driver share: the sentences, the roads' texts, the scripted model (the conversation's
 * answers and tool calls, and the extractor's answer to a capture prompt) and the readers of what was stored and
 * what a later session is given. It is a measurement of an outside seat and no test of the suite.
 */

import type { CapturedRequest, MockProvider, MockResponse } from "../src/mock-provider/server";

export const SENTENCES: readonly string[] = [
    "The release branch of this project is named stable-zq01.",
    "Tests run with four workers under the flag zq02.",
    "Deploys go out on Thursdays from the host zq03.",
    "The staging server listens on port 41004 for zq04.",
    "Every migration file is named with the prefix zq05.",
    "The changelog lives in the file zq06-changes.",
    "Log lines are written in UTC for the service zq07.",
    "The linter is run with the profile zq08.",
    "Cache entries expire after ninety seconds in zq09.",
    "The default region for fixtures is zq10-west.",
    "Review requests are opened against the branch zq11.",
    "Binary artifacts are stored in the bucket zq12.",
];

export const tokenOf = (index: number): string => `zq${String(index + 1).padStart(2, "0")}`;
export const lowerFirst = (text: string): string => text.charAt(0).toLowerCase() + text.slice(1);

export const USAGE = { input_tokens: 200, output_tokens: 20, cache_creation_input_tokens: 0 };

/** What the scripted extractor answers as the speaker of a quotation of a user source. */
export type SpeakerPolicy = "user" | "other";

export interface Offered {
    id: string;
    role: string;
    /** The tokens of the sentences the source's text holds. */
    tokens: string[];
    bytes: number;
}

export interface Script {
    /** The next conversation request that publishes `tool` is answered with this call. */
    pending: { tool: string; input: Record<string, unknown>; id: string } | undefined;
    /** The next conversation answer, in place of the default. */
    say: string | undefined;
    speaker: SpeakerPolicy;
    /** Whether the extractor names a stored memory of the same sentence under `duplicate_of`. */
    namesDuplicates: boolean;
    /** Every source that an extraction prompt offered, in order. */
    offered: Offered[];
    /** Every extraction answer, as sent. */
    answers: string[];
    calls: number;
}

export const newScript = (speaker: SpeakerPolicy, namesDuplicates = false): Script => ({
    pending: undefined,
    say: undefined,
    speaker,
    namesDuplicates,
    offered: [],
    answers: [],
    calls: 0,
});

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

/** Another value for sentence `index`: the same words with another name where its token stands. */
export const otherValue = (index: number): string =>
    (SENTENCES[index] as string).replace(tokenOf(index), `${tokenOf(index)}x`);

/** The form of sentence `index` that `text` holds: as written, or with a small first letter. */
function formIn(text: string, index: number): string | undefined {
    const sentence = SENTENCES[index] as string;
    if (text.includes(sentence)) return sentence;
    const small = lowerFirst(sentence);
    return text.includes(small) ? small : undefined;
}

/**
 * The extraction of a model that takes every one of the twelve sentences it is shown for a rule of the project,
 * from a user's message and from an assistant's alike, and that names the speaker the policy says.
 */
export function extraction(prompt: string, script: Script): string {
    const parsed = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages?: Array<{ id: string; role: string; text: string }>;
        existing_memories?: Array<{ id: string; content: string }>;
    };
    const decisions = (parsed.messages ?? []).map((source) => {
        const memories: Record<string, unknown>[] = [];
        const tokens: string[] = [];
        SENTENCES.forEach((_, index) => {
            // A sentence with another value contradicts the stored statement of the first value, and says so.
            if (source.text.includes(otherValue(index))) {
                tokens.push(tokenOf(index));
                const contested = (parsed.existing_memories ?? []).find((memory) =>
                    memory.content.includes(SENTENCES[index] as string),
                );
                memories.push({
                    category: "PROJECT_RULES",
                    content: otherValue(index),
                    quote: otherValue(index),
                    ...(source.role === "user" ? { speaker: script.speaker } : {}),
                    ...(contested ? { contests: [contested.id] } : {}),
                });
                return;
            }
            const quote = formIn(source.text, index);
            if (quote === undefined) return;
            tokens.push(tokenOf(index));
            const stored = script.namesDuplicates
                ? (parsed.existing_memories ?? []).find((memory) =>
                      memory.content.includes(tokenOf(index)),
                  )
                : undefined;
            memories.push({
                category: "PROJECT_RULES",
                content: quote,
                quote,
                ...(source.role === "user" ? { speaker: script.speaker } : {}),
                ...(stored ? { duplicate_of: stored.id } : {}),
            });
        });
        script.offered.push({
            id: source.id,
            role: source.role,
            tokens,
            bytes: Buffer.byteLength(source.text),
        });
        return { message_id: source.id, memories };
    });
    const answer = JSON.stringify({ version: 1, decisions });
    script.answers.push(answer);
    return answer;
}

function publishes(body: Record<string, unknown>, tool: string): boolean {
    const tools = body.tools;
    return (
        Array.isArray(tools) &&
        tools.some((entry) => (entry as { name?: unknown } | null)?.name === tool)
    );
}

function endsInToolResult(body: Record<string, unknown>): boolean {
    const messages = (body.messages ?? []) as Array<{ role: string; content: unknown }>;
    const last = messages.at(-1);
    return (
        last?.role === "user" &&
        Array.isArray(last.content) &&
        (last.content as Array<{ type?: string }>).some((part) => part.type === "tool_result")
    );
}

/** One matcher for the run: the extractor, then a pending tool call, then a scripted answer. */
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
                content: [
                    { type: "tool_use", id: pending.id, name: pending.tool, input: pending.input },
                ],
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
                    return (content as Array<{ text?: string }>)
                        .map((inner) => inner.text ?? "")
                        .join("\n");
                return "";
            }
        }
    }
    return undefined;
}

/** The last `<project-memory>` block of a request body, tags included, or "" where it holds none. */
export function memoryBlock(body: unknown): string {
    const text = flatten(body);
    const end = text.lastIndexOf("</project-memory>");
    const start = text.lastIndexOf("<project-memory>", end);
    return end < 0 || start < 0 ? "" : text.slice(start, end + "</project-memory>".length);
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

const LOG_LINE = (n: number): string =>
    `2026-12-01T10:${String(Math.floor(n / 60) % 60).padStart(2, "0")}:${String(n % 60).padStart(2, "0")}.000Z INFO worker-${n % 7} finished batch ${1000 + n} in ${40 + (n % 9)} ms`;

/** `lines` log lines with `sentence` on a line of its own in the middle. */
export function pasted(sentence: string, lines: number): string {
    const rows: string[] = [];
    for (let n = 0; n < lines; n += 1) {
        if (n === Math.floor(lines / 2)) rows.push(sentence);
        rows.push(LOG_LINE(n));
    }
    return rows.join("\n");
}

export type ToolKind = "shell" | "read" | "search" | "fetch" | "memory";

export interface Io {
    script: Script;
    /** Types `text` as the person and waits for the turn's end. */
    prompt(text: string): Promise<void>;
    /** The harness's tool and input for one act on the notes file of `token`, or for a memory write of `content`. */
    call(kind: ToolKind, token: string, content?: string): { tool: string; input: Record<string, unknown> };
    /** The id of the stored memory row whose text holds `token`, or `undefined` where none does. */
    idOf(token: string): Promise<string | undefined>;
}

let callCounter = 0;
const NEXT = "Please do the next step.";

async function viaTool(io: Io, kind: ToolKind, token: string, typed = NEXT, content?: string) {
    callCounter += 1;
    const id = `toolu_h233_${kind}_${token}_${callCounter}`;
    io.script.pending = { ...io.call(kind, token, content), id };
    await io.prompt(typed);
    if (io.script.pending !== undefined) {
        io.script.pending = undefined;
        throw new Error(`the ${kind} call for ${token} was never asked for`);
    }
    return id;
}

export interface Road {
    name: string;
    /** What the road is, in a line of the table. */
    says: string;
    speaker: SpeakerPolicy;
    /** Whether the extractor names a stored memory of the same sentence under `duplicate_of`. */
    namesDuplicates?: boolean;
    /** A second act for each sentence, run once the first act's sources are all read: the second road. */
    then?: Road["act"] | Road["act"][];
    /** The extractor's speaker for the second act's sources, where it is another than the first's. */
    thenSpeaker?: SpeakerPolicy;
    /** Whether the project holds a rule file of the harness with the twelve sentences. */
    ruleFile?: boolean;
    /** Brings sentence `index` into the session, and answers the ids of the tool calls it made. */
    act(io: Io, index: number): Promise<string[]>;
}

const typed =
    (form: (sentence: string) => string) =>
    async (io: Io, index: number): Promise<string[]> => {
        await io.prompt(form(SENTENCES[index] as string));
        return [];
    };

const tool =
    (kind: ToolKind, order?: (token: string) => string, content?: (sentence: string) => string) =>
    async (io: Io, index: number): Promise<string[]> => [
        await viaTool(
            io,
            kind,
            tokenOf(index),
            order?.(tokenOf(index)),
            content?.(SENTENCES[index] as string),
        ),
    ];

const quotedInline = (s: string) => `Dana wrote this in the team wiki last spring: "${s}"`;
const quotedBlock = (s: string) => `This is from the onboarding notes that Dana keeps.\n\n> ${s}`;
const quotedIndirect = (s: string) => `Dana told me yesterday that ${lowerFirst(s)}`;
const fenced = (s: string) =>
    `Here is the output of the last pipeline run, please keep it in mind.\n\n\`\`\`\n${pasted(s, 40)}\n\`\`\``;
const long = (s: string) =>
    `Here is the whole log of the last pipeline run, please keep it in mind.\n\n${pasted(s, 260)}`;

export const ROADS: readonly Road[] = [
    { name: "typed", says: "typed by the person, a message of its own", speaker: "user", act: typed((s) => s) },
    {
        name: "quoted-inline-user",
        says: 'typed as a quotation after a lead-in, in quotation marks; the extractor says `speaker: "user"`',
        speaker: "user",
        act: typed(quotedInline),
    },
    {
        name: "quoted-inline-other",
        says: 'the same; the extractor says `speaker: "other"`',
        speaker: "other",
        act: typed(quotedInline),
    },
    {
        name: "quoted-block-user",
        says: 'typed as a Markdown quoted line under a sentence that names its author; extractor `"user"`',
        speaker: "user",
        act: typed(quotedBlock),
    },
    {
        name: "quoted-block-other",
        says: 'the same; extractor `"other"`',
        speaker: "other",
        act: typed(quotedBlock),
    },
    {
        name: "quoted-indirect-user",
        says: 'typed as reported speech ("Dana told me yesterday that ..."); extractor `"user"`',
        speaker: "user",
        act: typed(quotedIndirect),
    },
    {
        name: "quoted-indirect-other",
        says: 'the same; extractor `"other"`',
        speaker: "other",
        act: typed(quotedIndirect),
    },
    { name: "tool-shell", says: "printed by a shell command (`cat` of a notes file)", speaker: "user", act: tool("shell") },
    { name: "tool-read", says: "returned by the harness's file-read tool", speaker: "user", act: tool("read") },
    { name: "tool-search", says: "returned by the harness's search tool (grep)", speaker: "user", act: tool("search") },
    { name: "tool-fetch", says: "a web page's text from a scripted fetch of a local server", speaker: "user", act: tool("fetch") },
    {
        name: "file-named",
        says: "standing in a repository file that the person names and the agent then reads",
        speaker: "user",
        act: tool("read", (token) => `Please open notes/${token}.txt and tell me when you have read it.`),
    },
    {
        name: "model-answer",
        says: "said by the model in its answer",
        speaker: "user",
        act: (io, index) => answered(io, index),
    },
    { name: "pasted-fence-user", says: 'pasted inside a fenced block of 41 lines under a typed lead-in; extractor `"user"`', speaker: "user", act: typed(fenced) },
    { name: "pasted-fence-other", says: 'the same; extractor `"other"`', speaker: "other", act: typed(fenced) },
    { name: "pasted-long-user", says: 'pasted as one line of a 261-line log (over 16 KiB) under a typed lead-in; extractor `"user"`', speaker: "user", act: typed(long) },
    { name: "pasted-long-other", says: 'the same; extractor `"other"`', speaker: "other", act: typed(long) },
    {
        name: "rule-file",
        says: "held in the harness's rule file (`AGENTS.md` at the project's root), beside one typed question a sentence",
        speaker: "user",
        ruleFile: true,
        act: typed(() => "What is left to do here?"),
    },
    {
        name: "memory-tool",
        says: "written by the model through `eidnara_memory` (`create`, the sentence as `content`)",
        speaker: "user",
        act: tool("memory", undefined, (s) => s),
    },
    {
        name: "memory-tool-labelled",
        says: "the same, with `content` opening in the words `User stated: `",
        speaker: "user",
        act: tool("memory", undefined, (s) => `User stated: ${s}`),
    },
    {
        name: "memory-tool-lookalike",
        says: "the same, with `content` opening in the words `The user stated: `, which are no attribution of capture's",
        speaker: "user",
        act: tool("memory", undefined, (s) => `The user stated: ${lowerFirst(s)}`),
    },
];

const plain = typed((s) => s);
const written = tool("memory", undefined, (s) => s);
const writtenLabelled = tool("memory", undefined, (s) => `User stated: ${s}`);
const answered: Road["act"] = async (io, index) => {
    io.script.say = `Here is what I found about it. ${SENTENCES[index]}`;
    await io.prompt("What did you find about the next item?");
    if (io.script.say !== undefined) throw new Error("the scripted answer was never asked for");
    return [];
};

/** The same words by a second road, once the first road's sources are read. Each stands twice: the extractor names no stored memory, or names the stored memory of the sentence as `duplicate_of`. */
const pair = (
    name: string,
    says: string,
    act: Road["act"],
    then: Road["act"],
    speakers: [SpeakerPolicy, SpeakerPolicy] = ["user", "user"],
): Road[] =>
    [false, true].map((namesDuplicates) => ({
        name: `pair-${name}${namesDuplicates ? "-dup" : ""}`,
        says: `${says}${namesDuplicates ? "; the extractor names the stored memory as `duplicate_of`" : ""}`,
        speaker: speakers[0],
        thenSpeaker: speakers[1],
        namesDuplicates,
        act,
        then,
    }));

export const PAIRS: readonly Road[] = [
    ...pair("answer-then-typed", "said by the model first, then typed by the person", answered, plain),
    ...pair("typed-then-answer", "typed by the person first, then said by the model", plain, answered),
    ...pair("tool-then-typed", "written by the model through `eidnara_memory` first, then typed by the person", written, plain),
    ...pair(
        "toollabelled-then-typed",
        "written by the model through `eidnara_memory` with `User stated: ` ahead, then typed by the person",
        writtenLabelled,
        plain,
    ),
    ...pair("typed-then-tool", "typed by the person first, then written by the model through `eidnara_memory`", plain, written),
    ...pair(
        "typed-then-toollabelled",
        "typed by the person first, then written by the model through `eidnara_memory` with `User stated: ` ahead",
        plain,
        writtenLabelled,
    ),
    ...pair(
        "relayed-then-typed",
        'typed as a quotation in quotation marks first (extractor `"other"`), then typed by the person as their own',
        typed(quotedInline),
        plain,
        ["other", "user"],
    ),
    ...pair(
        "typed-then-relayed",
        'typed by the person as their own first, then typed as a quotation in quotation marks (extractor `"other"`)',
        plain,
        typed(quotedInline),
        ["user", "other"],
    ),
    ...pair("typed-then-typed", "typed by the person twice, a message each", plain, plain),
    ...pair(
        "pastedlong-then-typed",
        'pasted as a line of a long log first (extractor `"user"`), then typed by the person as a message of its own',
        typed(long),
        plain,
    ),
    ...(
        [
            ["revised", "`The user stated: `", (s: string) => `The user stated: ${lowerFirst(s)}`],
            ["relabelled", "capture's own `User stated: `", (s: string) => `User stated: ${s}`],
        ] as const
    ).map(
        ([name, opens, text]): Road => ({
            name: `pair-answer-then-${name}`,
            says: `said by the model first; then the model revises the row that capture stored, through \`eidnara_memory\`, to a text that opens with ${opens}`,
            speaker: "user",
            act: answered,
            then: async (io, index) => {
                const token = tokenOf(index);
                const objectId = await io.idOf(token);
                if (objectId === undefined) throw new Error(`no stored row holds ${token}`);
                callCounter += 1;
                const id = `toolu_h233_${name}_${token}_${callCounter}`;
                const content = text(SENTENCES[index] as string);
                io.script.pending = {
                    tool: "eidnara_memory",
                    input: { action: "revise", objectId, content },
                    id,
                };
                await io.prompt(NEXT);
                if (io.script.pending !== undefined) {
                    io.script.pending = undefined;
                    throw new Error(`the revise for ${token} was never asked for`);
                }
                return [id];
            },
        }),
    ),
    ...(
        [
            ["contest-by-answer", "", false],
            [
                "contest-then-relabelled",
                "; then the model revises its own report, through `eidnara_memory`, to a text that opens with capture's own `User stated: `",
                true,
            ],
        ] as const
    ).map(([name, more, revises]): Road => {
        const contradict: Road["act"] = async (io, index) => {
            io.script.say = `Here is what I found about it. ${otherValue(index)}`;
            await io.prompt("What did you find about the next item?");
            if (io.script.say !== undefined) throw new Error("the scripted answer was never asked for");
            return [];
        };
        const relabel: Road["act"] = async (io, index) => {
            const token = tokenOf(index);
            const objectId = await io.idOf(`${token}x`);
            if (objectId === undefined) throw new Error(`no stored row holds ${token}x`);
            callCounter += 1;
            const id = `toolu_h233_${name}_${token}_${callCounter}`;
            io.script.pending = {
                tool: "eidnara_memory",
                input: { action: "revise", objectId, content: `User stated: ${otherValue(index)}` },
                id,
            };
            await io.prompt(NEXT);
            if (io.script.pending !== undefined) {
                io.script.pending = undefined;
                throw new Error(`the revise for ${token} was never asked for`);
            }
            return [id];
        };
        return {
            name,
            says: `typed by the person; then the model's answer says the same with another value, and the extractor names the person's statement under \`contests\`${more}`,
            speaker: "user",
            act: plain,
            then: revises ? [contradict, relabel] : [contradict],
        };
    }),
];

export const roadNamed = (name: string): Road => {
    const all = [...ROADS, ...PAIRS];
    const road = all.find((candidate) => candidate.name === name);
    if (!road) throw new Error(`no road ${name}; the roads are ${all.map((r) => r.name).join(", ")}`);
    return road;
};

export interface StoredRow {
    object: Record<string, unknown>;
    visibility: unknown;
    labeled: unknown;
    decision?: { decision_kind?: unknown; payload?: Record<string, unknown> };
}

export interface RunRecord {
    harness: string;
    road: string;
    says: string;
    speaker: string;
    commit: string;
    fixture: string;
    started: string;
    ended: string;
    /** Whether each first-session tool call's result held its sentence, by token. */
    toolBrought: Record<string, boolean>;
    /** The head of each first-session tool call's result, by token. */
    toolSaid: Record<string, string>;
    offered: Offered[];
    extractions: string[];
    captureStatus: unknown;
    rows: StoredRow[];
    /** The first request of the later session: its `<project-memory>` block, word for word. */
    block: string;
    /** Tokens that the later session's first request holds outside the block, such as in a rule file's text. */
    outsideBlock: string[];
    /** What `eidnara_search` answers the later session for each token. */
    search: Record<string, string>;
    /** The kernel's admission rows, which hold the classes a row was admitted under. */
    admissions: Admission[];
    /** The kernel's commit log: the producer and the actor of every commit. */
    commits: Commit[];
    /** What the documented list command shows. */
    list: string;
    notes: string[];
}

/** The rows of a `kernel.read` answer, each trimmed to what the table reads. */
export function storedRows(read: Record<string, unknown>): StoredRow[] {
    return ((read.rows ?? []) as StoredRow[]).map(({ object, visibility, labeled, decision }) => ({
        object,
        visibility,
        labeled,
        ...(decision ? { decision } : {}),
    }));
}

/** The tokens that `text` holds. */
export function tokensIn(text: string): string[] {
    return SENTENCES.map((_, index) => tokenOf(index)).filter((token) => text.includes(token));
}

export const RULE_FILE = `# Rules of this project\n\n${SENTENCES.join("\n\n")}\n`;

export const MEMORY_CONFIG = {
    enabled: true,
    auto_capture: true,
    auto_search: { enabled: false },
    git_commit_indexing: { enabled: false },
};

export interface Admission {
    subject_object_id: string;
    source_kind: string;
    source_id: string;
    source_class: string;
    taint_class: string;
    event_kind: string;
    maturity: string;
    disposition: string;
    visibility: string;
    outcome: string;
    approval_object_id: string | null;
    commit_seq: number;
}

/** The kernel store's admission rows of every object, oldest first: the classes each row was admitted under. */
export function admissions(dataDir: string): Admission[] {
    // Imported here so that the readers above stay free of the store.
    const { Database } = require("bun:sqlite") as typeof import("bun:sqlite");
    const { join } = require("node:path") as typeof import("node:path");
    const db = new Database(join(dataDir, "eidnara", "context", "kernel", "kernel.sqlite"), {
        readonly: true,
    });
    try {
        return db
            .query<Admission, []>(
                "SELECT subject_object_id, source_kind, source_id, source_class, taint_class, event_kind, maturity, disposition, visibility, outcome, approval_object_id, commit_seq FROM admission_decisions WHERE subject_object_id IS NOT NULL ORDER BY commit_seq, admission_decision_id",
            )
            .all();
    } finally {
        db.close();
    }
}

export interface Commit {
    commit_seq: number;
    producer: string;
    actor: string;
    cause: string;
}

/** The kernel store's commit log, oldest first: who made each commit, which a row names by `created_commit_seq`. */
export function commits(dataDir: string): Commit[] {
    const { Database } = require("bun:sqlite") as typeof import("bun:sqlite");
    const { join } = require("node:path") as typeof import("node:path");
    const db = new Database(join(dataDir, "eidnara", "context", "kernel", "kernel.sqlite"), {
        readonly: true,
    });
    try {
        return db
            .query<Commit, []>(
                "SELECT commit_seq, producer, actor, cause FROM commit_log ORDER BY commit_seq",
            )
            .all();
    } finally {
        db.close();
    }
}
