// A scripted model of the seat's own (h229): a peer that answers Amazon Bedrock's converse-stream
// under Bedrock's public host name, behind a CONNECT proxy, so that Pi, OpenCode and the daemon's own
// model calls reach it with no real provider and no real key. Every request body is written whole to
// one JSONL file per cell (the cell's label is read from PEER/cell at each request).
// Run: bun peer.ts <dir> <proxyPort>
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttpsServer } from "node:https";
import { type AddressInfo, connect, createServer, type Socket } from "node:net";
import { join } from "node:path";
import { encodeEvent } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/eventstream";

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

// ---- the scripted extractor: what a model that follows the capture instructions returns for this walk ----
// A durable fact of this walk is a sentence of the user's that says where "we deploy from".
const FACT = /\b(always|never)\b/i;
const TOPICS = ["deploy", "prefix", "vendor", "linter", "changelog"];
const topicOf = (text: string): string | undefined => TOPICS.find((w) => text.toLowerCase().includes(w));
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
const branchOf = (text: string): string | undefined => `${topicOf(text) ?? ""}:${/\b(ostrava|plovdiv|zq17|zq99|kestrelbox|quillcheck|brindlemoor)\b/i.exec(text)?.[1]?.toLowerCase() ?? ""}`;

interface Existing { id: string; text?: string; content?: string; quote?: string; can_replace?: boolean; user_statement?: boolean; [k: string]: unknown }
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
            if (source.role === "user") {
                for (const quote of sentences(source.text)) {
                    if (!FACT.test(quote) || quote.includes("?")) continue;
                    const branch = branchOf(quote);
                    const about = existing.filter((e) => FACT.test(existingText(e)) && topicOf(existingText(e)) === topicOf(quote));
                    // The same value already held as the user's statement: nothing to emit.
                    if (about.some((e) => e.user_statement === true && branchOf(existingText(e)) === branch)) continue;
                    const memory: Record<string, unknown> = {
                        category: "PROJECT_RULES",
                        content: quote,
                        quote,
                        lifetime: "lasting",
                        speaker: "user",
                    };
                    const old = about.filter((e) => e.can_replace === true && branchOf(existingText(e)) !== branch && !used.has(e.id));
                    const same = about.find((e) => branchOf(existingText(e)) === branch);
                    if (existsSync(join(DIR, "noreplace"))) {
                        /* the model names no stored rule */
                    } else if (old.length > 0) {
                        memory.replaces = (old[0] as Existing).id;
                        if (old.length > 1) memory.also_replaces = old.slice(1).map((e) => e.id);
                        for (const e of old) used.add(e.id);
                    } else if (same) memory.duplicate_of = same.id;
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
        if (!FACT.test(quote) || quote.includes("?")) continue;
        const target = (parsed.delivered ?? []).find((d) => {
            const t = String(d.text ?? d.statement ?? JSON.stringify(d));
            return FACT.test(t) && topicOf(t) === topicOf(quote) && branchOf(t) !== branchOf(quote);
        });
        if (target) changes.push({ quote, changes: target.id, how: "replaces", speaker: "user", sure: true });
    }
    return JSON.stringify({ changes });
}

// The summary of a fold, after the repository's own scripted summary (packages/e2e-tests/src/bedrock-peer/answers.ts),
// with each group's text cut to 160 characters so that a fold makes the request shorter.
function shortSummary(prompt: string): string {
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.indexOf("</new_messages>", open);
    const lines: Array<[number, number, string, string]> = [];
    if (open >= 0 && close >= 0)
        for (const line of prompt.slice(open + "<new_messages>".length, close).split("\n")) {
            const last = lines.at(-1);
            const m0 = /^\[(\d+)(?:-(\d+))?\] ([^:]*): (.*)$/.exec(line);
            const m = m0 ? [m0[0], m0[1], m0[2], m0[4]] : null;
            if (m && (last === undefined || Number(m[1]) === last[1] + 1)) lines.push([Number(m[1]), m[2] === undefined ? Number(m[1]) : Number(m[2]), (m[3] as string).replace(/\u00ab[^\u00bb]*\u00bb/g, ""), (m0?.[3] ?? "").trim()]);
            else if (last && line.trim().length > 0 && last[2].length < 400) last[2] += ` ${line.trim()}`;
        }
    if (lines.length === 0) return "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>";
    const esc = (s: string): string => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
    let segments = "";
    for (let at = 0; at < lines.length; at += 5) {
        const group = lines.slice(at, at + 5);
        const asked = prompt.includes("<standing_rules>keep</standing_rules>");
        const kept = group.filter(([, , , role]) => role === "U").flatMap(([, , x]) => sentences(x).filter((q) => FACT.test(q) && !q.includes("?"))).map((q) => `Constraint (rule.${topicOf(q) ?? "other"}): ${q}`);
        const start = (group[0] as [number, number, string])[0];
        const end = (group.at(-1) as [number, number, string])[1];
        const text = existsSync(join(DIR, "obeys")) ? `The user asked about several modules and the agent described each.${asked && kept.length > 0 ? `\n${kept.join("\n")}` : ""}` : existsSync(join(DIR, "plainsummary")) ? (existsSync(join(DIR, "constraintsummary")) && group.some(([, , x]) => x.includes("quillcheck")) ? "Constraint (linter-before-commit): Always run the linter named quillcheck before a commit.\nThe user asked about several modules and the agent described each." : "The user asked about several modules and the agent described each.") : esc(group.map(([, , x]) => x.slice(0, 60)).join("; ").slice(0, 160));
        segments += `<history_segment start="${start}" end="${end}" title="messages ${start} to ${end}" episode_type="feature" importance="50"><p1>SUMMARY-H293 ${text}</p1><p2>SUMMARY-H293 ${existsSync(join(DIR, "obeys")) ? text : text.slice(0, 80)}</p2><p3>messages ${start} to ${end}${existsSync(join(DIR, "obeys")) && asked && kept.length > 0 ? `\n${kept.join("\n")}` : ""}</p3><p4 /></history_segment>`;
    }
    const next = (lines.at(-1) as [number, number, string])[1] + 1;
    return `<output><history_segments>${segments}</history_segments><meta><unprocessed_from>${next}</unprocessed_from></meta></output>`;
}

function classifyAnswer(prompt: string): string {
    const ids = [...prompt.matchAll(/<memory id="([^"]*)"/g)].map((m) => m[1] as string);
    return `<classify>${ids.map((id) => `<memory id="${id}" importance="60" scope="project" shareable="false"/>`).join("")}</classify>`;
}

type Reply = { kind: "text"; text: string } | { kind: "tool"; name: string; input: unknown } | { kind: "blocks"; text?: string; reasoning?: string; tools: Array<{ name: string; input: unknown }> };

// ---- seat h293: the day of drops ----
// A typed line "STEP <n>" has the agent run ./gen.sh <n> a and ./gen.sh <n> b (two heavy outputs) and, in the same
// message, drop every earlier bash output that still stands with its tag and that no earlier eidnara_reduce named.
// The results are answered with "DONE step <n>: <word a> <word b>", the words from the ANSWER lines of the outputs.
// A typed line "LOOK <n> <part> <row>" asks for one row of an earlier output: read from the request where the
// output still stands, run again where it does not.
const resultText = (b: Block): string => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n");
function dayReply(body: Body, tools: string[]): Reply | undefined {
    const messages = body.messages ?? [];
    const last = messages.at(-1);
    const typedMessage = [...messages].reverse().find((m) => m.role === "user" && (m.content ?? []).some((b) => typeof b.text === "string" && /^(?:§\d+§ )?(STEP|LOOK) \d+/m.test(b.text)));
    if (!typedMessage) return undefined;
    const typedLine = textOf(typedMessage.content).split("\n").map((l) => l.replace(/^§\d+§ /, "").trim()).filter((l) => /^(STEP|LOOK) \d+/.test(l)).at(-1) as string;
    // Only the newest typed message counts, and only while its turn runs: an assistant text behind it ends the turn.
    const at = messages.indexOf(typedMessage);
    const behind = messages.slice(at + 1);
    if (behind.some((m) => m.role === "assistant" && (m.content ?? []).some((b) => typeof b.text === "string" && /^(?:§\d+§ )?(DONE|ROW|LOST) /.test(b.text)))) return undefined;
    const names = new Map<string, { name: string; input: Record<string, unknown> }>();
    for (const m of messages) for (const b of m.content ?? []) if (b.toolUse) names.set(b.toolUse.toolUseId, { name: b.toolUse.name, input: (b.toolUse.input ?? {}) as Record<string, unknown> });
    const outputs: Array<{ tag?: string; text: string; command: string; index: number }> = [];
    messages.forEach((m, index) => {
        for (const b of m.content ?? []) {
            if (!b.toolResult) continue;
            const call = names.get(b.toolResult.toolUseId);
            if (!call || call.name !== "bash") continue;
            const text = resultText(b);
            outputs.push({ tag: /^§(\d+)§/.exec(text)?.[1], text, command: String(call.input.command ?? ""), index });
        }
    });
    const named = new Set<string>();
    for (const call of names.values()) if (call.name === "eidnara_reduce") for (const part of String(call.input.drop ?? "").split(",")) named.add(part.trim());
    const bashInput = (command: string): Record<string, unknown> => (toolHas(body, "bash", "description") ? { command, description: "print the rows" } : { command });
    const step = /^STEP (\d+)/.exec(typedLine);
    const look = /^LOOK (\d+) (\w) (\d+)/.exec(typedLine);
    const results = behind.filter((m) => m.role === "user").flatMap((m) => (m.content ?? []).filter((b) => b.toolResult));
    if (step) {
        const n = step[1] as string;
        if (results.length === 0) {
            const spent = outputs.filter((o) => o.index < at && o.tag && !named.has(o.tag) && o.text.length > 400 && (!existsSync(join(DIR, "halfdrop")) || / a$/.test(o.command))).map((o) => o.tag as string);
            const calls = [{ name: "bash", input: bashInput(`./gen.sh ${n} a`) }, { name: "bash", input: bashInput(`./gen.sh ${n} b`) }];
            if (tools.includes("eidnara_reduce") && spent.length > 0 && !existsSync(join(DIR, "nodrops"))) calls.push({ name: "eidnara_reduce", input: { drop: spent.join(",") } });
            return { kind: "blocks", text: existsSync(join(DIR, "saytext")) ? `Running step ${n}.` : undefined, reasoning: existsSync(join(DIR, "reasons")) ? `The person asks for step ${n}. I run both parts and drop what I have used.` : undefined, tools: calls };
        }
        const words = outputs.filter((o) => o.index > at).map((o) => /ANSWER step \d+ part \w: (\w+)/.exec(o.text)?.[1] ?? "none");
        return { kind: "text", text: `DONE step ${n}: ${words.join(" ")}` };
    }
    if (look) {
        const [, n, part, row] = look as unknown as [string, string, string, string];
        const needle = `row ${row.padStart(5, "0")} of step ${n} part ${part}:`;
        const found = outputs.map((o) => o.text.split("\n").find((l) => l.includes(needle))).find((l) => l !== undefined);
        if (found) return { kind: "text", text: `ROW ${found.replace(/^§\d+§ /, "").slice(0, 160)} (read ${results.length === 0 ? "from the request" : "from a second run"})` };
        if (results.length === 0) return { kind: "blocks", tools: [{ name: "bash", input: bashInput(`./gen.sh ${n} ${part}`) }] };
        return { kind: "text", text: `LOST row ${row} of step ${n} part ${part}: not in the request and not in the second run` };
    }
    return undefined;
}
function toolHas(body: Body, name: string, property: string): boolean {
    const spec = (body.toolConfig?.tools ?? []).find((t) => t.toolSpec?.name === name) as { toolSpec?: { inputSchema?: { json?: { properties?: Record<string, unknown> } } } } | undefined;
    return spec?.toolSpec?.inputSchema?.json?.properties?.[property] !== undefined;
}

function decide(body: Body): { caller: string; reply: Reply } {
    const system = textOf(body.system as Block[] | undefined);
    const messages = body.messages ?? [];
    const last = messages.at(-1);
    const lastUserMessage = [...messages].reverse().find((m) => m.role === "user");
    const lastUser = textOf(lastUserMessage?.content);
    const all = messages.map((m) => textOf(m.content)).join("\n");
    const tools = (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? "");
    if (system.includes("You are a title generator")) return { caller: "title", reply: { kind: "text", text: "Deploy branch" } };
    if (system.includes("Extract durable project memory") && lastUser.includes('"existing_memories"'))
        return { caller: "memory_capture", reply: { kind: "text", text: captureAnswer(lastUser) } };
    if (system.includes("beside statements the project already keeps from that user"))
        return { caller: "statement_change", reply: { kind: "text", text: changeAnswer(lastUser) } };
    if (system.includes("You read one message that a user sent to a coding agent"))
        return { caller: "statement_reading", reply: { kind: "text", text: JSON.stringify({ statements: [] }) } };
    if (system.includes("You are a memory classifier") && lastUser.includes("<pool>"))
        return { caller: "memory_classifier", reply: { kind: "text", text: classifyAnswer(all) } };
    if (system.includes("You are ContextResearcher")) return { caller: "context_researcher", reply: { kind: "text", text: "No further context." } };
    if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: existsSync(join(DIR, "badsummary")) ? "I am sorry, I cannot summarize this." : shortSummary(all) } };
    // Seat h279: the harness's own compaction is told apart from the conversation, and its summary carries a mark of its own.
    if (system.includes("You are a context summarization assistant")) return { caller: "pi_compaction", reply: { kind: "text", text: "PICOMPACT-H293 The user asked about several modules and the agent described each." } };
    if (system.includes("tasked with summarizing conversations") || system.includes("You are a context summarization agent")) return { caller: "oc_compaction", reply: { kind: "text", text: "OCCOMPACT-H293 The user asked about several modules and the agent described each." } };
    const day = dayReply(body, tools);
    if (day) return { caller: "conversation", reply: day };
    // The conversation: a tool's answer is read out; a question is searched once; a statement is acknowledged.
    const results = (last?.content ?? []).filter((b) => b.toolResult);
    if (last?.role === "user" && results.length > 0) {
        const said = results.map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n");
        return { caller: "conversation", reply: { kind: "text", text: `TOOL SAID: ${said.slice(0, 600)}` } };
    }
    const typed = lastUser.trim();
    // The person tells the scripted agent which tool to call: a line "CALL <tool> <json>"; "FILL <n>" asks for n KB of prose.
    const call = typed.split("\n").map((l) => /^CALL (\w+) (\{.*\})\s*$/.exec(l.replace(/§\d+§/g, "").trim())).filter(Boolean).at(-1);
    if (call) {
        let input: unknown = {};
        try {
            input = JSON.parse((call[2] as string).replace(/@(\w+)@/g, (_m: string, w: string) => [...w].reverse().join("")));
        } catch {
            input = {};
        }
        if (tools.includes(call[1] as string)) return { caller: "conversation", reply: { kind: "tool", name: call[1] as string, input } };
        return { caller: "conversation", reply: { kind: "text", text: `NO SUCH TOOL ${call[1]}; tools: ${tools.join(", ")}` } };
    }
    const fill = typed.split("\n").map((l) => /^FILL (\d+) (\w+)\s*$/.exec(l.replace(/§\d+§/g, "").trim())).filter(Boolean).at(-1);
    if (fill) {
        const word = fill[2] as string;
        const line = `The ${word} module keeps its ledger of ordinary work in plain rows and each row is read again by the next step of the same ${word} pass. `;
        return { caller: "conversation", reply: { kind: "text", text: line.repeat(Math.ceil((Number(fill[1]) * 1024) / line.length)) } };
    }
    const question = typed.split("\n").filter((l) => l.includes("?")).at(-1);
    if (question && tools.includes("eidnara_search"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_search", input: { query: question.replace(/<[^>]*>/g, "").replace(/§\d+§/g, "").trim().slice(0, 200) } } };
    return { caller: "conversation", reply: { kind: "text", text: "Noted." } };
}

// Of a long request: each message's role, its size and the first 200 characters of its text, and the system text's head.
function digest(body: Body): unknown {
    return {
        system: textOf(body.system as Block[] | undefined).slice(0, 3000),
        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),
        lastUser: textOf([...(body.messages ?? [])].reverse().find((m) => m.role === "user" && (m.content ?? []).some((b) => typeof b.text === "string"))?.content).slice(0, 4000),
        lastToolResult: ((body.messages ?? []).at(-1)?.content ?? []).filter((b) => b.toolResult).map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n").slice(0, 4000),
        messages: (body.messages ?? []).map((m) => {
            const text = textOf(m.content);
            const kinds = (m.content ?? []).map((b) => (b.toolUse ? "toolUse" : b.toolResult ? "toolResult" : "text")).join(",");
            return { role: m.role, kinds, chars: text.length, head: text.slice(0, 200), marks: [...text.matchAll(/<\/?(project-memory|session-history|project-docs|history_segment|compacted-history|summary)[^>]*>/g)].map((x) => x[0]).slice(0, 12), hasSummary: text.includes("SUMMARY-H293"), memory: /<project-memory>[\s\S]*?<\/project-memory>/.exec(text)?.[0]?.slice(0, 3000) };
        }),
    };
}

// Seat h279: what every request holds of the parts that the four capabilities add, read from the whole body, however long it is.
const FLAGWORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh", "SUMMARY-H293", "PICOMPACT-H293", "OCCOMPACT-H293"];
function probe(body: Body): unknown {
    const system = textOf(body.system as Block[] | undefined);
    const texts = (body.messages ?? []).map((m) => textOf(m.content));
    const all = `${system}\n${texts.join("\n")}`;
    const results = (body.messages ?? []).flatMap((m) => (m.content ?? []).filter((b) => b.toolResult).map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n"))).join("\n");
    // The block as the product writes it: the opening tag on a line of its own. A message is looked at ahead of the system text,
    // since OpenCode's system text names the tag in its guidance.
    const blockIn = (t: string): string | undefined => /<project-memory>\n(?:(?!<project-memory>)[\s\S])*?<\/project-memory>/.exec(t)?.[0];
    const blockMessage = texts.findIndex((t) => blockIn(t) !== undefined);
    const block = blockMessage >= 0 ? blockIn(texts[blockMessage] as string) : blockIn(system);
    const hintIn = (t: string): string | undefined => /<eidnara-search-hint>\n?(?:(?!<eidnara-search-hint>)[\s\S])*?<\/eidnara-search-hint>/.exec(t)?.[0];
    const hint = texts.map(hintIn).find((h) => h !== undefined);
    const talk = texts.join("\n");
    const where = (needle: string): string => {
        if (system.includes(needle)) return "system";
        const i = texts.findIndex((t) => t.includes(needle));
        return i < 0 ? "" : `message ${i} of ${texts.length} (${body.messages?.[i]?.role})`;
    };
    const has = (t: string): string => FLAGWORDS.filter((w) => t.toLowerCase().includes(w.toLowerCase())).join(",");
    const tags = [...new Set([...talk.matchAll(/<([a-z][a-z0-9_-]{2,40})[ >]/g)].map((m) => m[1] as string))].filter((t) => /eidnara|memory|history|summary|compact|segment|hint|docs|note|todo/.test(t)).slice(0, 40);
    return {
        blockBytes: block ? Buffer.byteLength(block) : 0,
        block: block?.slice(0, 6000),
        blockAt: block ? (blockMessage >= 0 ? `message ${blockMessage} of ${texts.length} (${body.messages?.[blockMessage]?.role})` : "system") : "",
        hintBytes: hint ? Buffer.byteLength(hint) : 0,
        hint: hint?.slice(0, 900),
        summaryMarks: talk.split("SUMMARY-H293").length - 1,
        summaryAt: where("SUMMARY-H293"),
        historyBytes: Buffer.byteLength(/<session-history>[\s\S]*<\/session-history>/.exec(talk)?.[0] ?? ""),
        systemHas: has(system),
        systemBytes: Buffer.byteLength(system),
        textBytes: texts.reduce((n, t) => n + Buffer.byteLength(t), 0),
        toolResultBytes: Buffer.byteLength(results),
        has: has(all),
        toolHas: has(results),
        tags,
        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),
    };
}

const before = new Map<string, string>();
function measure(label: string, caller: string, body: Body): Record<string, unknown> {
    // A cache point is a mark of the harness and no content: it moves with the newest message, so it is left out of the comparison.
    const noPoints = (blocks: unknown): unknown => (Array.isArray(blocks) ? blocks.filter((b) => !(b && typeof b === "object" && "cachePoint" in (b as object))) : blocks);
    const whole = JSON.stringify([
        body.toolConfig ? { ...body.toolConfig, tools: noPoints(body.toolConfig.tools) } : null,
        noPoints(body.system) ?? null,
        (body.messages ?? []).map((m) => ({ role: m.role, content: noPoints(m.content) })),
    ]);
    const key = `${label}|${caller}`;
    const prev = before.get(key) ?? "";
    let same = 0;
    const end = Math.min(prev.length, whole.length);
    while (same < end && prev.charCodeAt(same) === whole.charCodeAt(same)) same += 1;
    before.set(key, whole);
    const results = (body.messages ?? []).flatMap((m) => (m.content ?? []).filter((b) => b.toolResult).map((b) => resultText(b)));
    const cachePoints = JSON.stringify(body).split('"cachePoint"').length - 1;
    return {
        wholeChars: whole.length,
        sharedPrefixChars: same,
        results: results.length,
        resultChars: results.reduce((n, r) => n + r.length, 0),
        heavyResults: results.filter((r) => r.length > 4000).length,
        dropped: results.filter((r) => /\[dropped\]/.test(r) && r.length < 200).length,
        tagged: results.filter((r) => /^§\d+§/.test(r)).length,
        tagsInRequest: whole.split("§").length - 1,
        cachePoints,
        reasoningBlocks: JSON.stringify(body).split('"reasoningContent"').length - 1,
        roles: (body.messages ?? []).map((m) => `${m.role[0]}${(m.content ?? []).map((b) => (b.toolUse ? "c" : b.toolResult ? "r" : typeof b.text === "string" ? "t" : "o")).join("")}`).join(" "),
        firstMessageHead: textOf((body.messages ?? [])[0]?.content).slice(0, 300),
        // Which outputs stand anywhere in the request, also as the text of a summary's input: "3a,3b,4a".
        outputsSeen: [...new Set([...JSON.stringify(body).matchAll(/row 00001 of step (\d+) part (\w)/g)].map((m) => `${m[1]}${m[2]}`))].join(","),
    };
}
let calls = 0;
let bodySeq = 0;
function stream(reply: Reply, inputTokens = 10): Buffer {
    const outputTokens = reply.kind === "text" ? Math.max(1, Math.ceil(reply.text.length / 4)) : reply.kind === "blocks" ? 20 * reply.tools.length : 20;
    const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
    if (reply.kind === "text")
        return Buffer.concat([
            encodeEvent("messageStart", { role: "assistant" }),
            encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text: reply.text } }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
            encodeEvent("messageStop", { stopReason: "end_turn" }),
            encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
        ]);
    if (reply.kind === "blocks") {
        const events = [encodeEvent("messageStart", { role: "assistant" })];
        let index = 0;
        if (reply.reasoning) {
            events.push(
                encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { reasoningContent: { text: reply.reasoning } } }),
                encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { reasoningContent: { signature: "c2lnbmF0dXJlLW9mLW5vLWFjY291bnQtaDI5Mw==" } } }),
                encodeEvent("contentBlockStop", { contentBlockIndex: index }),
            );
            index += 1;
        }
        if (reply.text) {
            events.push(encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { text: reply.text } }), encodeEvent("contentBlockStop", { contentBlockIndex: index }));
            index += 1;
        }
        for (const tool of reply.tools) {
            calls += 1;
            events.push(
                encodeEvent("contentBlockStart", { contentBlockIndex: index, start: { toolUse: { toolUseId: `tooluse_h293_${calls}`, name: tool.name } } }),
                encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { toolUse: { input: JSON.stringify(tool.input) } } }),
                encodeEvent("contentBlockStop", { contentBlockIndex: index }),
            );
            index += 1;
        }
        events.push(encodeEvent("messageStop", { stopReason: "tool_use" }), encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }));
        return Buffer.concat(events);
    }
    calls += 1;
    return Buffer.concat([
        encodeEvent("messageStart", { role: "assistant" }),
        encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: `tooluse_h279_${calls}`, name: reply.name } } }),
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
        // A model of 200,000 tokens, counted at four bytes a token over the whole request: a longer one is refused as Bedrock refuses it.
        if (raw.length > 800_000) {
            log({ caller: "refused-too-long", model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], bytes: raw.length, messages: (body.messages ?? []).length });
            res.writeHead(400, { "content-type": "application/json", "x-amzn-errortype": "ValidationException:http://internal.amazon.com/coral/com.amazon.bedrock/" });
            res.end(JSON.stringify({ message: "Input is too long for requested model." }));
            return;
        }
        const { caller, reply } = decide(body);
        const replyLogged = reply.kind === "text" && reply.text.length > 2000 ? { kind: "text", text: `${reply.text.slice(0, 300)} [cut of ${reply.text.length}]` } : reply;
        const labelNow = cell();
        const seen = measure(labelNow, caller, body);
        if (existsSync(join(DIR, "keepbodies"))) {
            mkdirSync(join(DIR, "bodies", labelNow), { recursive: true });
            bodySeq += 1;
            writeFileSync(join(DIR, "bodies", labelNow, `${String(bodySeq).padStart(4, "0")}-${caller}.json`), raw);
        }
        log({ caller, seen, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], key: /Credential=([^/]+)/.exec(String(req.headers.authorization ?? ""))?.[1], reply: replyLogged, replyBytes: reply.kind === "text" ? reply.text.length : 0, replySegments: reply.kind === "text" ? reply.text.split("<history_segment ").length - 1 : 0, bytes: raw.length, messages: (body.messages ?? []).length, probe: probe(body), body: raw.length <= 65536 ? body : undefined, cut: raw.length > 65536 ? digest(body) : undefined });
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
            res.end(stream(reply, Math.ceil(raw.length / 4)));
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
