// One scripted Pi session with the product's own Pi extension, in process, against a daemon that runs already.
// usage: bun piday.ts <connection.json> <project dir> <work dir> <session id> <steps.json>
// A step is {"say": text}, a typed message of the user, or {"tool": name, "args": {...}}, a tool call of the model.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const REPO = process.env.H265_REPO ?? "";
const [connectionFile, project, work, sessionId, stepsFile] = process.argv.slice(2);
if (!connectionFile || !project || !work || !sessionId || !stepsFile) throw new Error("usage");
type Step = { say?: string; tool?: string; args?: Record<string, unknown>; wait_ms?: number; as?: string };
const steps = JSON.parse(readFileSync(stepsFile, "utf8")) as Step[];

const configHome = join(work, "config");
mkdirSync(join(configHome, "eidnara"), { recursive: true });
writeFileSync(
    join(configHome, "eidnara", "eidnara.jsonc"),
    JSON.stringify({ host: { connection_file: connectionFile }, source_capture: { enabled: true } }),
);
process.env.XDG_CONFIG_HOME = configHome;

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
    contextWindow: 1_000_000,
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
const out: unknown[] = [];
let calls = 0;
try {
    for (const step of steps) {
        if (step.wait_ms) await Bun.sleep(step.wait_ms);
        if (step.say !== undefined) {
            await harness.session.prompt(step.say);
            out.push({ say: step.say });
        } else if (step.tool !== undefined) {
            calls += 1;
            const id = `call-${sessionId}-${calls}`;
            harness.respond([
                turn([{ type: "toolCall", id, name: step.tool, arguments: named(step.args) }], "toolUse"),
                turn([{ type: "text", text: "done" }], "stop"),
            ]);
            await harness.session.prompt("Use the tool.");
            const results = harness.session.messages as { role?: string; toolCallId?: string }[];
            const result = text(results.find(({ role, toolCallId }) => role === "toolResult" && toolCallId === id));
            out.push({ tool: step.tool, args: named(step.args), result });
            if (step.as) { try { const id = (JSON.parse(result) as { objectId?: string }).objectId; if (id) { ids[step.as] = id; writeFileSync(idsFile, JSON.stringify(ids)); } } catch { /* a refusal has no id */ } }
        }
    }
} finally {
    const last = harness.requests.at(-1);
    out.push({ requests: harness.requests.length, last_system_prompt_bytes: last?.systemPrompt?.length ?? 0, notices, prompts: [...new Set(harness.requests.map((request: { systemPrompt?: string }) => (request.systemPrompt ?? "").slice(0, 60)))] });
    writeFileSync(join(work, `${sessionId}.out.json`), `${JSON.stringify(out, null, 1)}\n`);
    writeFileSync(join(work, `${sessionId}.last-request.json`), `${JSON.stringify(last ?? null, null, 1)}\n`);
    await harness.dispose();
}
console.log(JSON.stringify({ session: sessionId, steps: steps.length, requests: harness.requests.length, notices: notices.length }));
process.exit(0);
