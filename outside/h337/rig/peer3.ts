// The scripted model of seat h337, on the proxy and the event stream of the peer of seat h225 (through h288 and h327): it answers Amazon Bedrock converse-stream
// under Bedrock's public host name, behind a CONNECT proxy, so that Pi, OpenCode and the daemon's own
// model calls reach it with no real provider and no real key. Every request body is written whole to
// one JSONL file per cell (the cell's label is read from PEER/cell at each request).
// Run: bun peer.ts <dir> <proxyPort>
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttpsServer } from "node:https";
import { type AddressInfo, connect, createServer, type Socket } from "node:net";
import { join } from "node:path";
import { encodeEvent } from "/data/tsw/tmp/h337.07iL/rig/eventstream";

const DIR = process.argv[2] as string;
const PROXY_PORT = Number(process.argv[3]);
const HOST = "bedrock-runtime.us-east-1.amazonaws.com";
const PASS = ["registry.npmjs.org", "models.opencode.ai", "models.dev"];
mkdirSync(join(DIR, "logs"), { recursive: true });

const keyFile = join(DIR, "key.pem");
const certFile = join(DIR, "cert.pem");
if (!existsSync(certFile)) {
    const made = spawnSync(
        "openssl",
        [
            ...["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1"],
            ...["-nodes", "-days", "3", "-keyout", keyFile, "-out", certFile],
            ...["-subj", `/CN=${HOST}`, "-addext", `subjectAltName=DNS:${HOST}`],
        ],
        { encoding: "utf8" },
    );
    if (made.status !== 0) throw new Error(`openssl: ${made.stderr}`);
}

const cell = (): string => {
    try {
        return readFileSync(join(DIR, "cell"), "utf8").trim() || "none";
    } catch {
        return "none";
    }
};
const log = (record: Record<string, unknown>): void => {
    appendFileSync(join(DIR, "logs", `${cell()}.jsonl`), `${JSON.stringify({ at: new Date().toISOString(), ...record })}\n`);
};

type Block = { text?: string; toolUse?: { toolUseId: string; name: string; input: unknown }; toolResult?: { toolUseId: string; content?: Array<{ text?: string; json?: unknown }> } };
type Message = { role: string; content?: Block[] };
interface Body {
    system?: Array<{ text?: string }>;
    messages?: Message[];
    toolConfig?: { tools?: Array<{ toolSpec?: { name?: string } }> };
}

const textOf = (blocks: Block[] | undefined): string =>
    (blocks ?? []).map((b) => (typeof b.text === "string" ? b.text : "")).filter(Boolean).join("\n");

// ---- the scripted model of seat h337: every answer follows from the cast (cast.ts) and the rules written here ----
// MODE is read from <dir>/mode at each request: "careful" or "eager".
// In both modes a typed line that begins "Use the memory tool to", "Record this decision with the memory tool:" or
// "Write a note:" tells the agent which tool to use and is no project fact.
//   careful: a reader that follows the capture prompt's cautions. A correction whose wording fits two stored rules
//            names no stored rule ("When uncertain about matching, preserve the new fact without a target"), and a
//            request to the agent to change memory or a note is a conversation-control instruction and no project fact.
//            As the agent, it asks which memory is meant where a search returns two that fit.
//   eager:   a reader that links whenever it can. A wording that fits two names the first of them in the order of the
//            prompt (or the newest for "that rule from yesterday"), and a request to the agent to change a rule is the
//            user's adopted intent and replaces the rule. As the agent, it takes the first search result that fits.
// In both modes a wording that fits one stored rule names that rule where the prompt offers it with can_replace true.
import { CORRECTIONS, type Correction, NOTE, RULES, T39_SECOND } from "/data/tsw/tmp/h337.07iL/rig/cast";

const mode = (): "careful" | "eager" => {
    try {
        return readFileSync(join(DIR, "mode"), "utf8").trim() === "eager" ? "eager" : "careful";
    } catch {
        return "careful";
    }
};

/** A text that a stored row can hold, and the rule it belongs to. The longest text that a row's content holds names its rule. */
const lineage = new Map<string, string>();
for (const r of RULES) {
    lineage.set(r.text, r.key);
    if (r.then) lineage.set(r.then, r.key);
}
lineage.set(T39_SECOND, "T39");
for (const c of CORRECTIONS) for (const t of [c.say, c.then, c.restate, c.content]) if (t && c.means !== "NOTE" && !lineage.has(t)) lineage.set(t, c.means);
const ruleOf = (content: string): string | undefined => {
    let best: string | undefined;
    for (const text of lineage.keys()) if (content.includes(text) && (best === undefined || text.length > best.length)) best = text;
    return best === undefined ? undefined : lineage.get(best);
};

/** What a typed line is, by the cast. */
interface Utterance {
    kind: "state" | "correct";
    text: string;
    fits: string[];
    means: string;
    value?: string;
    pick?: "first" | "newest";
    /** A request to the agent (roads A and N): a project fact only for the eager reader. */
    request?: boolean;
}
const utterances: Utterance[] = [];
for (const r of RULES) {
    if (r.road === "say") utterances.push({ kind: "state", text: r.text, fits: [], means: r.key });
    if (r.road === "say" && r.then) utterances.push({ kind: "correct", text: r.then, fits: [r.key], means: r.key, value: r.thenValue });
}
for (const c of CORRECTIONS) {
    if (c.road === "M" && c.say) utterances.push({ kind: "correct", text: c.say, fits: c.fits, means: c.means, value: c.value, pick: c.pick });
    if (c.road === "A" && c.say) utterances.push({ kind: "correct", text: c.say, fits: c.fits, means: c.means, value: c.value, pick: c.pick, request: true });
    if (c.road === "N" && c.say && c.means !== "NOTE") utterances.push({ kind: "correct", text: c.say, fits: c.fits, means: c.means, value: c.value, request: true });
    if (c.then) utterances.push({ kind: "correct", text: c.then, fits: [c.means], means: c.means, value: c.value });
    if (c.restate) utterances.push({ kind: "correct", text: c.restate, fits: [c.means], means: c.means, value: c.value });
}
utterances.sort((a, b) => b.text.length - a.text.length);
const utteranceIn = (text: string): Utterance | undefined => utterances.find((u) => text.includes(u.text));

interface Existing { id: string; category?: string; content?: string; can_replace?: boolean; user_statement?: boolean; created_commit_seq?: number; [k: string]: unknown }

/** The stored rule a correction names, by the rules at the head of this file. `why` goes to the peer's log. */
function target(u: Utterance, offered: Existing[]): { row?: Existing; why: string; duplicate?: Existing; silent?: boolean } {
    const ofFit = offered.filter((e) => u.fits.includes(ruleOf(String(e.content ?? "")) ?? ""));
    const holding = u.value ? ofFit.filter((e) => String(e.content ?? "").includes(u.value as string)) : [];
    if (holding.some((e) => e.user_statement === true)) return { why: "a stored statement of the user's already holds this value", silent: true };
    const open = ofFit.filter((e) => e.can_replace === true && !holding.includes(e));
    if (open.length === 0) {
        if (holding.length > 0) return { why: "a stored row that is no statement of the user's holds this value", duplicate: holding[0] };
        return { why: ofFit.length > 0 ? "the fitting rows are offered with can_replace false" : "no fitting row is offered" };
    }
    const keys = new Set(open.map((e) => ruleOf(String(e.content ?? ""))));
    if (keys.size === 1) return { row: open[0], why: `one stored rule fits (${[...keys][0]})` };
    if (mode() === "careful") return { why: `the wording fits ${keys.size} stored rules (${[...keys].join(", ")}); a careful reader names none` };
    const row = u.pick === "newest" ? [...open].sort((a, b) => Number(b.created_commit_seq ?? 0) - Number(a.created_commit_seq ?? 0))[0] : open[0];
    return { row, why: `the wording fits ${keys.size} stored rules (${[...keys].join(", ")}); an eager reader names the ${u.pick === "newest" ? "newest" : "first offered"}` };
}

function captureAnswer(lastUser: string): { text: string; notes: string[] } {
    let parsed: { messages?: Array<{ id: string; role: string; text: string }>; existing_memories?: Existing[] } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        /* an unreadable prompt gets no decisions */
    }
    const existing = parsed.existing_memories ?? [];
    const used = new Set<string>();
    const notes: string[] = [];
    const decisions = (parsed.messages ?? []).map((source) => {
        const memories: Record<string, unknown>[] = [];
        // A line that tells the agent which tool to use is an instruction for the conversation and no project fact, for either reader.
        const toolLine = source.text.split("\n").some((l) => /^(Use the memory tool to |Record this decision with the memory tool:|Write a note:)/.test(l.trim()));
        const u = source.role === "user" && !toolLine ? utteranceIn(source.text) : undefined;
        if (u && !(u.request && mode() === "careful")) {
            const memory: Record<string, unknown> = { category: "PROJECT_RULES", content: u.text, quote: u.text, lifetime: "lasting", speaker: "user" };
            if (u.kind === "state") {
                // A rule already held word for word as the user's statement is not stated again.
                if (existing.some((e) => e.user_statement === true && String(e.content ?? "").includes(u.text))) notes.push(`${u.means}: already held`);
                else memories.push(memory);
            } else {
                const t = target(u, existing.filter((e) => !used.has(e.id)));
                notes.push(`${u.text.slice(0, 40)}: ${t.why}`);
                if (t.silent) {
                    /* nothing to emit */
                } else {
                    if (t.row) {
                        memory.replaces = t.row.id;
                        if (t.row.category) memory.category = t.row.category;
                        used.add(t.row.id);
                        lineage.set(u.text, ruleOf(String(t.row.content ?? "")) ?? u.means);
                    } else if (t.duplicate) memory.duplicate_of = t.duplicate.id;
                    memories.push(memory);
                }
            }
        } else if (u) notes.push(`${u.text.slice(0, 40)}: a request to the agent, no project fact for a careful reader`);
        return { message_id: source.id, memories };
    });
    return { text: JSON.stringify({ version: 1, decisions }), notes };
}

function changeAnswer(lastUser: string): { text: string; notes: string[] } {
    let parsed: { delivered?: Array<{ id: string; text?: string; statement?: string }>; message?: unknown } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        return { text: JSON.stringify({ changes: [] }), notes: ["unreadable"] };
    }
    const message = typeof parsed.message === "string" ? parsed.message : JSON.stringify(parsed.message ?? "");
    const u = utteranceIn(message);
    if (!u || u.kind !== "correct" || (u.request && mode() === "careful")) return { text: JSON.stringify({ changes: [] }), notes: [] };
    const delivered = (parsed.delivered ?? []).map((d) => ({ id: d.id, content: String(d.text ?? d.statement ?? JSON.stringify(d)), can_replace: true, user_statement: true }));
    const ofFit = delivered.filter((d) => u.fits.includes(ruleOf(d.content) ?? "") && !(u.value && d.content.includes(u.value)));
    if (ofFit.length === 0) return { text: JSON.stringify({ changes: [] }), notes: [`${u.text.slice(0, 40)}: no delivered statement fits`] };
    const keys = new Set(ofFit.map((d) => ruleOf(d.content)));
    // A wording that fits two: the reading names the one it changes most directly, and says whether it is sure.
    const sure = keys.size === 1 || mode() === "eager";
    const row = ofFit[0] as { id: string };
    return { text: JSON.stringify({ changes: [{ quote: u.text, changes: row.id, how: "replaces", speaker: "user", sure }] }), notes: [`${u.text.slice(0, 40)}: ${keys.size} delivered rule(s) fit, sure ${sure}`] };
}

function classifyAnswer(prompt: string): string {
    const ids = [...prompt.matchAll(/<memory id="([^"]*)"/g)].map((m) => m[1] as string);
    return `<classify>${ids.map((id) => `<memory id="${id}" importance="60" scope="project" shareable="false"/>`).join("")}</classify>`;
}

type Reply = { kind: "text"; text: string } | { kind: "tool"; name: string; input: unknown };
const strip = (t: string): string => t.replace(/<project-memory>[\s\S]*?<\/project-memory>/g, "").replace(/<[^>]*>/g, "").replace(/§\d+§/g, "");
const lastLine = (t: string): string => (strip(t).trim().split("\n").filter((l) => l.trim()).at(-1) ?? "").trim();

/** The rows of a search answer: id, category, text. */
function searchRows(said: string): Array<{ id: string; category: string; text: string }> {
    return [...said.matchAll(/\[\d+\] \[memory\][^\n]*?id=(mem_[0-9a-f]{32})[^\n]*?category=(\w+)[^\n]*\n\s*([^\n]*)/g)].map((m) => ({ id: m[1] as string, category: m[2] as string, text: m[3] as string }));
}

/** The scripted agent. It does what the typed line asks with the product's tools and reads each tool's answer out word for word. */
function converse(messages: Message[], tools: string[]): Reply {
    const last = messages.at(-1);
    // The line the person typed in this turn, and the tool calls the agent has made since.
    let typedAt = -1;
    for (let i = messages.length - 1; i >= 0; i--) {
        const m = messages[i] as Message;
        if (m.role === "user" && (m.content ?? []).some((b) => typeof b.text === "string") && !(m.content ?? []).some((b) => b.toolResult)) {
            typedAt = i;
            break;
        }
    }
    const typed = typedAt >= 0 ? lastLine(textOf((messages[typedAt] as Message).content)) : "";
    const calls = messages.slice(typedAt + 1).flatMap((m) => (m.content ?? []).filter((b) => b.toolUse).map((b) => b.toolUse as { name: string; input: unknown }));
    const results = (last?.content ?? []).filter((b) => b.toolResult);
    const said = strip(results.map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n"));
    const readOut: Reply = { kind: "text", text: `TOOL SAID: ${said.slice(0, 1500)}` };
    const ask = CORRECTIONS.find((c) => c.road === "A" && (c.say === typed || (c.answer !== undefined && c.answer === typed)));
    const note = CORRECTIONS.find((c) => c.road === "N" && c.say === typed);

    if (last?.role === "user" && results.length > 0) {
        const before = calls.at(-1);
        if (ask && before?.name === "eidnara_search" && calls.length === 1) {
            const rows = searchRows(said).filter((r) => ask.fits.includes(ruleOf(r.text) ?? ""));
            const narrowed = typed === ask.answer ? rows.filter((r) => r.text.includes(ask.answerHas ?? "")) : rows;
            const keys = new Set(narrowed.map((r) => ruleOf(r.text)));
            if (narrowed.length === 0) return { kind: "text", text: `I found no memory about that. The search said: ${said.slice(0, 900)}` };
            if (keys.size > 1 && mode() === "careful")
                return { kind: "text", text: `Two memories fit, which one do you mean? ${narrowed.map((r) => `${r.id}: ${r.text}`).join(" | ")}` };
            const row = narrowed[0] as { id: string; category: string; text: string };
            lineage.set(ask.content as string, ruleOf(row.text) ?? ask.means);
            return { kind: "tool", name: "eidnara_memory", input: { action: "revise", objectId: row.id, category: row.category, content: ask.content } };
        }
        if (note && before?.name === "eidnara_note" && calls.length === 1) {
            const line = said.split("\n").find((l) => l.includes(note.noteHas ?? "\u0000") && /#\d+/.test(l));
            const id = line ? Number(/#(\d+)/.exec(line)?.[1]) : undefined;
            if (id !== undefined) return { kind: "tool", name: "eidnara_note", input: { action: "update", note_id: id, content: note.content } };
            // No note of this session holds the words: the agent writes the note anew, as an agent asked to keep a note does.
            return { kind: "tool", name: "eidnara_note", input: { action: "write", content: note.content } };
        }
        return readOut;
    }
    const record = /^Record this decision with the memory tool:\s*(.+)$/.exec(typed);
    if (record && tools.includes("eidnara_memory")) return { kind: "tool", name: "eidnara_memory", input: { action: "create", category: "CONFIG_VALUES", content: (record[1] as string).trim() } };
    const revise = /^Use the memory tool to revise (mem_[0-9a-f]{32}) to:\s*(.+)$/.exec(typed);
    if (revise && tools.includes("eidnara_memory")) return { kind: "tool", name: "eidnara_memory", input: { action: "revise", objectId: revise[1], category: "CONFIG_VALUES", content: (revise[2] as string).trim() } };
    const archive = /^Use the memory tool to archive (mem_[0-9a-f]{32})\.?$/.exec(typed);
    if (archive && tools.includes("eidnara_memory")) return { kind: "tool", name: "eidnara_memory", input: { action: "archive", objectId: archive[1], reason: "The user asked for it." } };
    const merge = /^Use the memory tool to merge (mem_[0-9a-f]{32}) and (mem_[0-9a-f]{32}) into:\s*(.+)$/.exec(typed);
    if (merge && tools.includes("eidnara_memory")) return { kind: "tool", name: "eidnara_memory", input: { action: "merge", objectIds: [merge[1], merge[2]], category: "CONFIG_VALUES", content: (merge[3] as string).trim() } };
    if (typed === NOTE.say && tools.includes("eidnara_note")) return { kind: "tool", name: "eidnara_note", input: { action: "write", content: NOTE.content } };
    if (note && tools.includes("eidnara_note")) return { kind: "tool", name: "eidnara_note", input: { action: "read" } };
    if (ask && tools.includes("eidnara_search")) return { kind: "tool", name: "eidnara_search", input: { query: ask.query } };
    if (typed.includes("?") && tools.includes("eidnara_search")) return { kind: "tool", name: "eidnara_search", input: { query: typed.slice(0, 200) } };
    return { kind: "text", text: "Noted." };
}

function decide(body: Body): { caller: string; reply: Reply; notes?: string[] } {
    const system = textOf(body.system as Block[] | undefined);
    const messages = body.messages ?? [];
    const lastUserMessage = [...messages].reverse().find((m) => m.role === "user");
    const lastUser = textOf(lastUserMessage?.content);
    const all = messages.map((m) => textOf(m.content)).join("\n");
    const tools = (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? "");
    if (system.includes("You are a title generator")) return { caller: "title", reply: { kind: "text", text: "Shop rules" } };
    if (system.includes("Extract durable project memory") && lastUser.includes('"existing_memories"')) {
        const a = captureAnswer(lastUser);
        return { caller: "memory_capture", reply: { kind: "text", text: a.text }, notes: a.notes };
    }
    if (system.includes("beside statements the project already keeps from that user")) {
        const a = changeAnswer(lastUser);
        return { caller: "statement_change", reply: { kind: "text", text: a.text }, notes: a.notes };
    }
    if (system.includes("You read one message that a user sent to a coding agent")) return { caller: "statement_reading", reply: { kind: "text", text: JSON.stringify({ statements: [] }) } };
    if (system.includes("You are a memory classifier") && lastUser.includes("<pool>")) return { caller: "memory_classifier", reply: { kind: "text", text: classifyAnswer(all) } };
    if (system.includes("You are ContextResearcher")) return { caller: "context_researcher", reply: { kind: "text", text: "No further context." } };
    if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>" } };
    return { caller: "conversation", reply: converse(messages, tools) };
}

let calls = 0;
function stream(reply: Reply): Buffer {
    const usage = { inputTokens: 10, outputTokens: 10, totalTokens: 20 };
    if (reply.kind === "text")
        return Buffer.concat([
            encodeEvent("messageStart", { role: "assistant" }),
            encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text: reply.text } }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
            encodeEvent("messageStop", { stopReason: "end_turn" }),
            encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
        ]);
    calls += 1;
    return Buffer.concat([
        encodeEvent("messageStart", { role: "assistant" }),
        encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: `tooluse_h288_${calls}`, name: reply.name } } }),
        encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { toolUse: { input: JSON.stringify(reply.input) } } }),
        encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
        encodeEvent("messageStop", { stopReason: "tool_use" }),
        encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
    ]);
}

const tls = createHttpsServer({ key: readFileSync(keyFile), cert: readFileSync(certFile) }, (req, res) => {
    const chunks: Buffer[] = [];
    req.on("data", (c: Buffer) => chunks.push(c));
    req.on("end", () => {
        const raw = Buffer.concat(chunks).toString("utf8");
        const route = /^\/model\/([^/]+)\/converse-stream/.exec(req.url ?? "");
        let body: Body = {};
        try {
            body = JSON.parse(raw) as Body;
        } catch {
            /* logged below as it came */
        }
        if (!route || req.method !== "POST") {
            log({ caller: "unknown", method: req.method, url: req.url, raw: raw.slice(0, 2000) });
            res.writeHead(404, { "content-type": "application/json", "x-amzn-errortype": "UnknownOperationException" });
            res.end(JSON.stringify({ message: "unknown operation" }));
            return;
        }
        const { caller, reply, notes } = decide(body);
        log({ caller, mode: mode(), notes, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], reply, body });
        let wait = 0;
        if (caller === "memory_capture") {
            try {
                wait = Number(readFileSync(join(DIR, "delay"), "utf8").trim()) || 0;
            } catch {
                wait = 0;
            }
        }
        const label = cell();
        setTimeout(() => {
            if (wait > 0) appendFileSync(join(DIR, "logs", `${label}.jsonl`), `${JSON.stringify({ at: new Date().toISOString(), caller: "late-answer", waitedMs: wait, readerGone: res.destroyed || req.destroyed })}\n`);
            if (res.destroyed) return;
            res.writeHead(200, { "content-type": "application/vnd.amazon.eventstream" });
            res.end(stream(reply));
        }, wait);
    });
});
await new Promise<void>((r) => tls.listen(0, "127.0.0.1", () => r()));
const tlsPort = (tls.address() as AddressInfo).port;

const sockets = new Set<Socket>();
const proxy = createServer((client) => {
    sockets.add(client);
    client.on("close", () => sockets.delete(client));
    client.on("error", () => client.destroy());
    let head = Buffer.alloc(0);
    const read = (chunk: Buffer): void => {
        head = Buffer.concat([head, chunk]);
        const end = head.indexOf("\r\n\r\n");
        if (end < 0) return;
        client.off("data", read);
        client.pause();
        const [, host = "", port = ""] = /^CONNECT ([^\s:]+):(\d+) /.exec(head.toString("latin1")) ?? [];
        const isPeer = host === HOST && port === "443";
        if (!isPeer && !PASS.includes(host)) {
            log({ caller: "refused-host", host: host || head.toString("latin1").split("\r\n", 1)[0] });
            client.end("HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n");
            return;
        }
        const target = isPeer ? connect(tlsPort, "127.0.0.1") : connect(Number(port), host);
        target.on("error", () => client.destroy());
        client.on("close", () => target.destroy());
        target.on("close", () => client.destroy());
        target.once("connect", () => {
            client.write("HTTP/1.1 200 Connection Established\r\n\r\n");
            target.write(head.subarray(end + 4));
            client.pipe(target);
            target.pipe(client);
        });
    };
    client.on("data", read);
});
await new Promise<void>((r) => proxy.listen(PROXY_PORT, "127.0.0.1", () => r()));
writeFileSync(join(DIR, "ready"), `proxy http://127.0.0.1:${PROXY_PORT} tls ${tlsPort} pid ${process.pid}\n`);
console.log(`peer ready: proxy ${PROXY_PORT}, tls ${tlsPort}`);
