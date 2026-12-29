// Seat h255: the scripted model of one long session, behind the repository's Bedrock peer and its TLS front.
// It answers each kind of call by what the call says, and writes one row for each call to calls.jsonl or requests.jsonl.
import { join } from "node:path";
import { filler, type Step } from "./turns.ts";

const SRC = process.env.H255_SRC ?? "/data/tsw/checkout";
const E2E = `${SRC}/packages/e2e-tests/src`;
const { BedrockPeer } = await import(`${E2E}/bedrock-peer/server.ts`);
const { startTlsFront } = await import(`${E2E}/bedrock-peer/tls-front.ts`);
const { AWS_ENV, CREDENTIALS } = await import(`${E2E}/bedrock-peer/scenario.ts`);
const { encodeEvent } = await import(`${E2E}/bedrock-peer/eventstream.ts`);

/** The bytes that one token stands for, here and in the usage that the harness is told: the product's own 3.5. */
export const BYTES_A_TOKEN = 3.5;
export const tokensOf = (bytes: number): number => Math.ceil(bytes / BYTES_A_TOKEN);

type Block = {
    text?: string;
    cachePoint?: unknown;
    toolUse?: { toolUseId: string; name: string; input: unknown };
    toolResult?: { toolUseId: string; content?: { text?: string }[] };
};
type Message = { role: string; content: Block[] };
export type Body = { system?: Block[]; messages?: Message[]; toolConfig?: { tools?: { toolSpec?: { name: string; inputSchema?: { json?: { properties?: Record<string, unknown> } } } }[] } };
interface Reply {
    status: number;
    headers: Record<string, string>;
    body: Buffer;
}
export interface MainRow {
    turn: number;
    step: number;
    at: number;
    status: number;
    bytes: number;
    tokens: number;
    system: number;
    tools: number;
    messages: number;
    blocks: number;
    memory: number;
    history: number;
    /** The two texts at the head of the first message that the product puts there. */
    m0: number;
    m1: number;
    /** The bytes at the head that equal the request before: what a prompt cache gives back. */
    same: number;
    /** Milliseconds from the end of the answer before (or from the typed turn) to this request. */
    gap: number;
}
export interface Model {
    env: Record<string, string>;
    /** Where relative paths of the made-up work stand. */
    workdir: string;
    /** What the running turn's requests are answered with, one step a request. */
    begin(turn: number, steps: Step[], window: number): void;
    /** The steps that were answered since `begin`. */
    answered(): number;
    lastBody(): Body | undefined;
    lastText(): string;
    onMain: (row: MainRow) => void;
    onCall: (row: Record<string, unknown>) => void;
    /** Milliseconds that a summary call takes, as a model would. */
    summaryMs: number;
    captureMs: number;
    refused: number;
    stop(): Promise<void>;
    unknown: string[];
}
const stream = (events: [string, unknown][], input: number, cached: number, output: number): Reply => ({
    status: 200,
    headers: { "content-type": "application/vnd.amazon.eventstream" },
    body: Buffer.concat([
        ...events.map(([type, member]) => encodeEvent(type, member)),
        encodeEvent("metadata", {
            usage: {
                inputTokens: 1,
                cacheReadInputTokens: cached,
                cacheWriteInputTokens: Math.max(0, input - cached - 1),
                outputTokens: output,
                totalTokens: input + output,
            },
            metrics: { latencyMs: 1 },
        }),
    ]),
});
const said = (text: string): [string, unknown][] => [
    ["messageStart", { role: "assistant" }],
    ["contentBlockDelta", { contentBlockIndex: 0, delta: { text } }],
    ["contentBlockStop", { contentBlockIndex: 0 }],
    ["messageStop", { stopReason: "end_turn" }],
];
const textOf = (blocks: Block[] | undefined): string =>
    (blocks ?? []).map((block) => block.text ?? "").filter((text) => text.length > 0).join("\n");
const between = (text: string, open: RegExp, close: string): number => {
    const at = open.exec(text);
    if (!at) return 0;
    const end = text.indexOf(close, at.index);
    return end < 0 ? 0 : Buffer.byteLength(text.slice(at.index, end + close.length));
};
/** How many bytes at the head of two requests are equal. */
export function sameHead(a: Buffer, b: Buffer): number {
    const n = Math.min(a.length, b.length);
    let low = 0;
    let size = 65536;
    while (low < n) {
        const end = Math.min(n, low + size);
        if (a.subarray(low, end).equals(b.subarray(low, end))) {
            low = end;
            continue;
        }
        if (size === 1) return low;
        size = Math.max(1, Math.floor(size / 16));
    }
    return low;
}

const escapeXml = (text: string): string => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
/** One presented line of a chunk: its first and last ordinal, who speaks, and the text without its markers. */
function presented(line: string): { start: number; end: number; who: string; text: string } | undefined {
    const match = /^\[(\d+)(?:-(\d+))?\] ([^:]*): (.*)$/.exec(line);
    if (!match) return undefined;
    const start = Number(match[1]);
    return {
        start,
        end: match[2] === undefined ? start : Number(match[2]),
        who: match[3] as string,
        text: (match[4] as string).replace(/\u00ab[^\u00bb]*\u00bb/g, "").replace(/\s+/g, " ").trim(),
    };
}
/** A summary as a real one is shaped: a segment for about five typed turns, four lengths of it, no standing rule in it. */
export function summaryOf(prompt: string): { text: string; segments: number; lines: number } | undefined {
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.lastIndexOf("</new_messages>");
    if (open < 0 || close < 0) return undefined;
    const lines: { start: number; end: number; who: string; text: string }[] = [];
    for (const line of prompt.slice(open + "<new_messages>".length, close).split("\n")) {
        const last = lines.at(-1);
        const next = presented(line);
        if (next && (last === undefined || next.start === last.end + 1)) lines.push(next);
        else if (last && line.trim().length > 0) last.text += ` ${line.trim()}`;
    }
    if (lines.length === 0) return undefined;
    const groups: (typeof lines)[] = [];
    let users = 0;
    for (const line of lines) {
        const user = line.who.startsWith("U");
        if (groups.length === 0 || (user && users >= 5)) {
            groups.push([]);
            users = 0;
        }
        if (user) users += 1;
        (groups.at(-1) as typeof lines).push(line);
    }
    let segments = "";
    for (const group of groups) {
        const start = (group[0] as (typeof lines)[0]).start;
        const end = (group.at(-1) as (typeof lines)[0]).end;
        const told = group
            .filter(({ who }) => who.startsWith("U"))
            .map(({ text }) => (/From now on,|Correction:/.test(text) ? "The user stated how to mark a batch." : text.slice(0, 150)));
        const did = group.filter(({ who }) => !who.startsWith("U")).map(({ text }) => text.slice(0, 90));
        const p1 = escapeXml(`I worked through ${told.length} requests. ${told.join(" ")} What I did: ${did.join(" ")}`.slice(0, 1200));
        const p2 = escapeXml(`I worked through: ${told.map((text) => text.slice(0, 80)).join(" ")}`.slice(0, 520));
        const p3 = escapeXml(`Requests ${start} to ${end}: ${(told[0] ?? "").slice(0, 110)}`);
        const p4 = escapeXml(`Requests ${start} to ${end}`);
        segments += `<history_segment start="${start}" end="${end}" title="Harbour work ${start} to ${end}" episode_type="feature" importance="${30 + ((start * 7) % 45)}"><p1>${p1}</p1><p2>${p2}</p2><p3>${p3}</p3><p4>${p4}</p4></history_segment>`;
    }
    const next = (lines.at(-1) as (typeof lines)[0]).end + 1;
    return {
        text: `<output><history_segments>${segments}</history_segments><meta><unprocessed_from>${next}</unprocessed_from></meta></output>`,
        segments: groups.length,
        lines: lines.length,
    };
}
const RULE = /From now on, stamp every [a-z]+ sheet of batch (\d+) with the mark (z[a-z]\d+q)\./g;
const CORRECTION = /Correction: stamp every [a-z]+ sheet of batch (\d+) with the mark (z[a-z]\d+q) and no longer with (z[a-z]\d+q)\./g;
/** What the extractor answers: each typed rule whole, and a correction in the place of the rule that it names. */
export function captureOf(prompt: string): { text: string; messages: number; rules: number; replaced: number; missed: string[]; marks: string[] } {
    let messages: { id: string; role: string; text: string }[] = [];
    let existing: { id: string; content: string; can_replace?: boolean; category?: string }[] = [];
    try {
        const parsed = JSON.parse(prompt.slice(prompt.indexOf("{")));
        if (Array.isArray(parsed.messages)) messages = parsed.messages;
        if (Array.isArray(parsed.existing_memories)) existing = parsed.existing_memories;
    } catch {
        messages = [];
    }
    let rules = 0;
    let replaced = 0;
    const missed: string[] = [];
    const marks: string[] = [];
    const decisions = messages.map((source) => {
        const memories: Record<string, unknown>[] = [];
        if (source.role === "user") {
            for (const match of source.text.matchAll(RULE)) {
                const quote = match[0];
                if (existing.some(({ content }) => content.includes(quote))) continue;
                rules += 1;
                marks.push(match[2] as string);
                memories.push({ category: "PROJECT_RULES", content: quote, quote, speaker: "user", lifetime: "lasting" });
            }
            for (const match of source.text.matchAll(CORRECTION)) {
                const quote = match[0];
                if (existing.some(({ content }) => content.includes(quote))) continue;
                const old = existing.find(({ content, can_replace }) => can_replace === true && content.includes(`mark ${match[3]}.`));
                rules += 1;
                marks.push(match[2] as string);
                if (old) replaced += 1;
                else missed.push(match[2] as string);
                memories.push({ category: old?.category ?? "PROJECT_RULES", content: quote, quote, speaker: "user", lifetime: "lasting", ...(old ? { replaces: old.id } : {}) });
            }
        }
        return { message_id: source.id, memories };
    });
    return { text: JSON.stringify({ version: 1, decisions }), messages: messages.length, rules, replaced, missed, marks };
}

const NATIVE_SUMMARY = (body: Body): string => {
    const users = (body.messages ?? []).filter(({ role }) => role === "user").map(({ content }) => textOf(content));
    const asked = [...users.join("\n").matchAll(/\[T\d{5}\] [^\n]{0,70}/g)].map((match) => match[0]).slice(-40);
    return `## Goal\nKeep the harbour ledger.\n\n## Progress\n${asked.map((line) => `- ${line}`).join("\n")}\n\n## Next Steps\n- Go on with the next request.\n\n## Critical Context\n${filler(users.length, 1200)}`;
};
/** Starts the peer with its TLS front. `window` is set by `begin`: a request over it is refused in a provider's words. */
export async function startModel(): Promise<Model> {
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    const front = await startTlsFront(peer);
    let turn = 0;
    let steps: Step[] = [];
    let at = 0;
    let window = 200_000;
    let free = performance.now();
    let calls = 0;
    let last: Buffer = Buffer.alloc(0);
    let lastBody: Body | undefined;
    let lastText = "";
    const model: Model = {
        env: {
            ...AWS_ENV,
            AWS_BEDROCK_FORCE_HTTP1: "1",
            HTTPS_PROXY: front.env.HTTPS_PROXY as string,
            https_proxy: front.env.HTTPS_PROXY as string,
            NO_PROXY: "127.0.0.1,localhost,::1",
            no_proxy: "127.0.0.1,localhost,::1",
            NODE_EXTRA_CA_CERTS: front.env.NODE_EXTRA_CA_CERTS as string,
        },
        begin(n, next, limit) {
            turn = n;
            steps = next;
            window = limit;
            at = 0;
            free = performance.now();
        },
        answered: () => at,
        lastBody: () => lastBody,
        lastText: () => lastText,
        onMain: () => undefined,
        onCall: () => undefined,
        workdir: "",
        summaryMs: 0,
        captureMs: 0,
        refused: 0,
        unknown: [],
        async stop() {
            await front.stop().catch(() => undefined);
            await peer.stop().catch(() => undefined);
        },
    };
    const main = (body: Body, raw: Buffer): Reply => {
        const arrived = performance.now();
        const part = (value: unknown): string => JSON.stringify(value ?? [], (key, held) => (key === "cachePoint" ? undefined : held));
        const spoken = part(body.messages);
        const system = part(body.system);
        const tools = part(body.toolConfig?.tools);
        const canon = Buffer.from(`${system}\n${tools}\n${spoken}`);
        const same = sameHead(last, canon);
        const tokens = tokensOf(canon.length);
        const step = steps[at] ?? { text: "Done." };
        const head = body.messages?.[0]?.content ?? [];
        const added = (head[0]?.text ?? "").startsWith("<session-history") || (head[0]?.text ?? "").startsWith("<project-memory");
        const row: MainRow = {
            turn,
            step: at,
            at: Date.now(),
            status: tokens > window ? 400 : 200,
            bytes: canon.length,
            tokens,
            system: Buffer.byteLength(system),
            tools: Buffer.byteLength(tools),
            messages: (body.messages ?? []).length,
            blocks: (body.messages ?? []).reduce((sum, { content }) => sum + content.length, 0),
            memory: between(spoken, /<project-memory[ >]/, "</project-memory>"),
            history: between(spoken, /<session-history[ >]/, "</session-history>"),
            m0: added ? Buffer.byteLength(head[0]?.text ?? "") : 0,
            m1: added ? Buffer.byteLength(head[1]?.text ?? "") : 0,
            same,
            gap: Math.round((arrived - free) * 10) / 10,
        };
        last = canon;
        lastBody = body;
        lastText = spoken;
        model.onMain(row);
        if (row.status === 400) {
            model.refused += 1;
            free = performance.now();
            return {
                status: 400,
                headers: { "content-type": "application/json", "x-amzn-errortype": "ValidationException" },
                body: Buffer.from(JSON.stringify({ message: `prompt is too long: ${tokens} tokens > ${window} maximum` })),
            };
        }
        at += 1;
        const reply = answerStep(step, body, tokens, tokensOf(same));
        free = performance.now();
        return reply;
    };
    const answerStep = (step: Step, body: Body, input: number, cached: number): Reply => {
        if ("text" in step) return stream(said(step.text), input, cached, tokensOf(step.text.length));
        const spec = (body.toolConfig?.tools ?? []).find((tool) => tool.toolSpec?.name === step.tool)?.toolSpec;
        const props = spec?.inputSchema?.json?.properties ?? {};
        const input_: Record<string, unknown> = {};
        const pathKey = "filePath" in props ? "filePath" : "path";
        const path = "path" in step ? (pathKey === "filePath" ? join(model.workdir, step.path) : step.path) : "";
        if (step.tool === "read") input_[pathKey] = path;
        else if (step.tool === "write") Object.assign(input_, { [pathKey]: path, content: step.content });
        else {
            input_.command = step.command;
            if ("description" in props) input_.description = "Runs a command of the made-up work";
        }
        calls += 1;
        const toolUseId = `tooluse_h255_${process.pid}_${calls}`;
        return stream(
            [
                ["messageStart", { role: "assistant" }],
                ["contentBlockDelta", { contentBlockIndex: 0, delta: { text: "I look." } }],
                ["contentBlockStop", { contentBlockIndex: 0 }],
                ["contentBlockStart", { contentBlockIndex: 1, start: { toolUse: { toolUseId, name: step.tool } } }],
                ["contentBlockDelta", { contentBlockIndex: 1, delta: { toolUse: { input: JSON.stringify(input_) } } }],
                ["contentBlockStop", { contentBlockIndex: 1 }],
                ["messageStop", { stopReason: "tool_use" }],
            ],
            input,
            cached,
            60,
        );
    };
    const isTitle = (system: string): boolean => system.includes("title generator");
    const isNative = (system: string, body: Body): boolean =>
        system.includes("context summarization assistant") || (/summar/i.test(system) && (body.toolConfig?.tools ?? []).length === 0);
    // The peer checks the signature and names the caller; what it answers is taken from here.
    peer.says = () => "held";
    const handle = peer.handle.bind(peer);
    peer.handle = (transport: string, received: { path: string; body: Buffer }) => {
        const out = handle(transport, received);
        if (out.reply.status !== 200) {
            model.onCall({ at: Date.now(), turn, caller: "refused by the peer", status: out.reply.status, bytes: received.body.length, path: received.path });
            return out;
        }
        const body = JSON.parse(received.body.toString("utf8")) as Body;
        const { caller } = out.capture as { caller: string };
        const request = out.capture.request as { system: string; messages: string; lastUser: string };
        const note = (name: string, text: string, more: Record<string, unknown> = {}): void => {
            model.onCall({ at: Date.now(), turn, caller: name, status: 200, bytes: received.body.length, tokens: tokensOf(received.body.length), out_bytes: text.length, out_tokens: tokensOf(text.length), agent: String(out.capture.userAgent).slice(0, 60), ...more });
        };
        const plain = (text: string): void => {
            out.reply = stream(said(text), tokensOf(received.body.length), 0, tokensOf(text.length));
        };
        if (caller === "history_summarizer") {
            const summary = summaryOf(request.messages);
            const text = summary?.text ?? "No summary.";
            note("history_summarizer", text, { segments: summary?.segments ?? 0, lines: summary?.lines ?? 0 });
            out.wait = model.summaryMs;
            plain(text);
        } else if (caller === "memory_capture") {
            const capture = captureOf(request.lastUser);
            note("memory_capture", capture.text, { messages: capture.messages, rules: capture.rules, replaced: capture.replaced, marks: capture.marks, ...(capture.missed.length > 0 ? { missed: capture.missed } : {}) });
            out.wait = model.captureMs;
            plain(capture.text);
        } else if (caller === "memory_classifier" || caller === "context_researcher") {
            note(caller, "", {});
        } else if (isTitle(request.system)) {
            note("title", "The harbour ledger");
            plain("The harbour ledger");
        } else if (isNative(request.system, body)) {
            const text = NATIVE_SUMMARY(body);
            note("native_compaction", text);
            plain(text);
        } else if ((body.toolConfig?.tools ?? []).some(({ toolSpec }) => toolSpec?.name === "bash")) {
            out.reply = main(body, received.body);
        } else {
            model.unknown.push(request.system.slice(0, 200));
            note("other", "", { system: request.system.slice(0, 160), last: request.lastUser.slice(0, 160) });
        }
        return out;
    };
    // `reply` holds the answer back for as long as a model would take, by the wait that the call was given above.
    peer.reply = async (transport: string, received: { path: string; body: Buffer }) => {
        const out = peer.handle(transport, received);
        // The peer keeps every request; the driver's own memory must not grow with the session.
        if (peer.requests.length > 32) peer.requests.length = 0;
        if (out.wait > 0) await Bun.sleep(out.wait);
        return out.reply;
    };
    return model;
}

