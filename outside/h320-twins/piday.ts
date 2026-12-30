// One scripted Pi session with the product's own Pi extension, in process, against a daemon that runs already.
// usage: bun piday.ts <connection.json> <project dir> <work dir> <session id> <steps.json>
// A step is {"say": text}, a typed message of the user, or {"tool": name, "args": {...}}, a tool call of the model.
// Added for the twins of seat h320: H320_PRINCIPAL names the user in the session's configuration; a step
// {"touch": file} writes a file once the steps before it are done and {"hold": file} waits until a file stands, so that
// a driver can lay two sessions' steps between each other; H320_GATE names a file that every answer of the scripted
// extractor waits for, and each extraction request that arrives leaves `<session>.extract-arrived.<n>` in the work
// directory first; every request that the session's model was sent is kept in `<session>.all-requests.json`.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const REPO = process.env.H287_REPO ?? "";
const [connectionFile, project, work, sessionId, stepsFile] = process.argv.slice(2);
if (!connectionFile || !project || !work || !sessionId || !stepsFile) throw new Error("usage");
type Step = { say?: string; tool?: string; args?: Record<string, unknown>; wait_ms?: number; as?: string; touch?: string; hold?: string; id?: string };
const steps = JSON.parse(readFileSync(stepsFile, "utf8")) as Step[];

const configHome = join(work, "config");
mkdirSync(join(configHome, "eidnara"), { recursive: true });
writeFileSync(
    join(configHome, "eidnara", "eidnara.jsonc"),
    JSON.stringify({ host: { connection_file: connectionFile }, source_capture: { enabled: process.env.H287_NO_SOURCE_CAPTURE !== "1" }, history_summarizer: { model: process.env.H320_SUMMARIZER ?? "faux/faux-model" }, ...(JSON.parse(process.env.H320_CONFIG ?? "{}") as Record<string, unknown>), ...(process.env.H320_PRINCIPAL ? { principal: process.env.H320_PRINCIPAL } : {}) }),
);
process.env.XDG_CONFIG_HOME = configHome;
if (process.env.H320_PIDFILE) writeFileSync(process.env.H320_PIDFILE, `${process.pid}\n`);

const agent = await import(join(REPO, "packages/pi-plugin/src/__tests__/agent-session.ts"));
const extension = await import(join(REPO, "packages/pi-plugin/src/index.ts"));

mkdirSync(join(work, "sessions"), { recursive: true });
const file = join(work, "sessions", `${sessionId}.jsonl`);
let exists = true;
try { readFileSync(file); } catch { exists = false; }
if (!exists) {
    writeFileSync(file, `${JSON.stringify({ type: "session", version: 3, id: sessionId, timestamp: new Date().toISOString(), cwd: project })}\n`);
}
const notices: string[] = [];
const harness = await agent.createTestAgentSession({
    cwd: project,
    extensionFactories: [extension.default],
    sessionManager: agent.openSessionFile(file, project),
    contextWindow: Number(process.env.H320_WINDOW ?? 1_000_000),
    tools: ["eidnara_memory", "eidnara_note", "eidnara_search", "todowrite", "read"],
    ui: { notify: (message: string, kind?: string) => void notices.push(`${kind ?? "info"}: ${message}`) },
});
const text = (message: unknown): string => {
    const content = (message as { content?: unknown })?.content;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as { type?: string; text?: string }[]).filter((part) => part.type === "text").map((part) => part.text ?? "").join("");
};
const turn = (content: unknown[], stopReason: "stop" | "toolUse") => ({
    role: "assistant", content, api: "faux", provider: "faux", model: "faux-model",
    usage: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, totalTokens: 0, cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 } },
    stopReason, timestamp: Date.now(),
});
const idsFile = join(work, "ids.json");
let ids: Record<string, string> = {};
try { ids = JSON.parse(readFileSync(idsFile, "utf8")); } catch { ids = {}; }
const named = (args: Record<string, unknown> | undefined) => Object.fromEntries(Object.entries(args ?? {}).map(([key, value]) => [key, typeof value === "string" && value.startsWith("@") ? (ids[value.slice(1)] ?? value) : value]));
// A scripted extractor: the request that carries capture's system prompt is answered in capture's own form, one memory
// for each user message that is one plain sentence, none for the rest. Every other request takes the next scripted
// turn of the session, or "ok".
const mainQueue: unknown[] = [];
let extractions = 0;
const isRule = (text: string) => !text.includes("\n") && text.length <= 200 && /[.]$/.test(text) && !/^(Use the tool|What |Keep this)/.test(text);
const categoryOf = (text: string) => (/port|listens|volume|holds/.test(text) ? "CONFIG_VALUES" : /called|named/.test(text) ? "NAMING" : /never|no |only/i.test(text) ? "CONSTRAINTS" : "PROJECT_RULES");
const dispatcher = (context: { messages?: { role?: string; content?: unknown }[]; systemPrompt?: string }) => {
    const whole = JSON.stringify(context);
    if (!whole.includes("Extract durable project memory from conversation text")) return mainQueue.shift() ?? turn([{ type: "text", text: "ok" }], "stop");
    const user = [...(context.messages ?? [])].reverse().find((message) => message.role === "user");
    const raw = typeof user?.content === "string" ? user.content : ((user?.content as { text?: string }[] | undefined) ?? []).map((part) => part.text ?? "").join("");
    let sources: { id: string; role: string; text: string }[] = [];
    try { sources = (JSON.parse(raw) as { messages: typeof sources }).messages; } catch { sources = []; }
    const decisions = sources.map((source) => ({
        message_id: source.id,
        memories: source.role === "user" && isRule(source.text) ? [{ category: categoryOf(source.text), content: source.text, quote: source.text, speaker: "user", lifetime: "lasting" }] : [],
    }));
    const answer = turn([{ type: "text", text: JSON.stringify({ version: 1, decisions }) }], "stop");
    extractions += 1;
    writeFileSync(join(work, `${sessionId}.extract-arrived.${extractions}`), raw);
    const gate = process.env.H320_GATE;
    if (gate) return (async () => { while (!existsSync(gate)) await Bun.sleep(100); return answer; })();
    // A source that holds the word SLOWRULE is answered late, so that an act can stand between its lease and its answer.
    if (raw.includes("SLOWRULE")) return new Promise((resolve) => setTimeout(() => resolve(answer), Number(process.env.H287_SLOW_MS ?? 20000)));
    return answer;
};
harness.respond(Array.from({ length: 200 }, () => dispatcher));
const out: unknown[] = [];
let calls = 0;
const stepTimes: string[] = [];
try {
    for (const step of steps) {
        if (step.wait_ms) await Bun.sleep(step.wait_ms);
        if (step.touch) writeFileSync(step.touch, `${new Date().toISOString()}\n`);
        if (step.hold) { while (!existsSync(step.hold)) await Bun.sleep(100); }
        if (step.say !== undefined) {
            const from = performance.now();
            await harness.session.prompt(step.say);
            stepTimes.push(`0\tsay\t${(performance.now() - from).toFixed(3)}`);
            out.push({ say: step.say });
        } else if (step.tool !== undefined) {
            calls += 1;
            // H287_CALL_PREFIX sets a session's call ids apart from those of an earlier session of the same id: the
            // product answers a repeated call id of a session from its ledger and stores nothing again.
            const id = step.id ?? `call-${process.env.H287_CALL_PREFIX ?? ""}${sessionId}-${calls}`;
            mainQueue.push(
                turn([{ type: "toolCall", id, name: step.tool, arguments: named(step.args) }], "toolUse"),
                turn([{ type: "text", text: "done" }], "stop"),
            );
            const from = performance.now();
            await harness.session.prompt("Use the tool.");
            stepTimes.push(`${calls}\t${step.tool}\t${(performance.now() - from).toFixed(3)}`);
            const results = harness.session.messages as { role?: string; toolCallId?: string }[];
            const result = text(results.find(({ role, toolCallId }) => role === "toolResult" && toolCallId === id));
            out.push({ tool: step.tool, args: named(step.args), result });
            if (step.as) { try { const id = (JSON.parse(result) as { objectId?: string }).objectId; if (id) { ids[step.as] = id; writeFileSync(idsFile, JSON.stringify(ids)); } } catch { /* a refusal has no id */ } }
        }
    }
} finally {
    const last = harness.requests.filter((request: { systemPrompt?: string }) => !(request.systemPrompt ?? "").startsWith("Extract durable")).at(-1);
    out.push({ requests: harness.requests.length, last_system_prompt_bytes: last?.systemPrompt?.length ?? 0, notices, prompts: [...new Set(harness.requests.map((request: { systemPrompt?: string }) => (request.systemPrompt ?? "").slice(0, 60)))] });
    writeFileSync(join(work, `${sessionId}.out.json`), `${JSON.stringify(out, null, 1)}\n`);
    writeFileSync(join(work, `${sessionId}.times.tsv`), `${stepTimes.join("\n")}\n`);
    writeFileSync(join(work, `${sessionId}.last-request.json`), `${JSON.stringify(last ?? null, null, 1)}\n`);
    writeFileSync(join(work, `${sessionId}.extract-requests.json`), `${JSON.stringify(harness.requests.filter((request: { systemPrompt?: string }) => (request.systemPrompt ?? "").startsWith("Extract durable")), null, 1)}\n`);
    writeFileSync(join(work, `${sessionId}.all-requests.json`), `${JSON.stringify(harness.requests, null, 1)}\n`);
    await harness.dispose();
}
console.log(JSON.stringify({ session: sessionId, steps: steps.length, requests: harness.requests.length, notices: notices.length }));
process.exit(0);
