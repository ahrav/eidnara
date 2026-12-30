// Two real OpenCode servers (the repository's own end-to-end harness: `opencode serve` with the built plugin and a
// mock provider that keeps every request), both on one daemon that runs already. The twins differ in the
// `principal` of their configuration and in their marks; the project directory and the order of their steps are
// equal. OpenCode makes its own session ids, so the twins' ids differ here: this is the road's control, not a run
// with one session id.
// usage: bun ocduo.ts <connection.json> <project dir> <out dir> [principal A] [principal B]
// Each step is taken by both twins in the same instant (one Promise.all a step):
//   1  a session; the typed rule d01 (capture's request goes to the twin's own provider and is answered in its form)
//   2  the memory tool: create c01          3  the note tool: write e01
//   4  a second session; "What is stored for this project?" (its request holds the block), then a search for both marks
// Output: <out>/<x>.requests.json (every request that the twin's provider got), <x>.tools.json, <x>.sessions.json.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const REPO = process.env.H287_REPO ?? "";
const [connectionFile, project, out, principalA = "ann", principalB = "bob"] = process.argv.slice(2);
if (!connectionFile || !project || !out) throw new Error("usage");
mkdirSync(out, { recursive: true });
const { RustTestHarness } = await import(join(REPO, "packages/e2e-tests/src/rust-harness.ts"));
const { MOCK_MODEL_ID } = await import(join(REPO, "packages/e2e-tests/src/opencode-runner/spawn.ts"));
const { publishedToolName } = await import(join(REPO, "packages/e2e-tests/src/scripted-tool-call.ts"));
const USAGE = { input_tokens: 100, output_tokens: 10 };
const MODEL = `mock-anthropic/${MOCK_MODEL_ID}`;
const wholeText = (value: unknown): string => JSON.stringify(value ?? "");
type Twin = { x: string; principal: string; mark: string; h: any; pending: { tool: string; input: Record<string, unknown>; id: string } | null; tools: unknown[]; sessions: string[] };

async function open(x: string, principal: string, mark: string): Promise<Twin> {
    const twin: Twin = { x, principal, mark, h: null, pending: null, tools: [], sessions: [] };
    twin.h = await RustTestHarness.createWithHost(
        {
            mockDefault: { text: "Done.", usage: USAGE },
            eidnaraConfig: {
                principal,
                history_summarizer: { model: MODEL },
                memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
            },
        },
        async () => ({ connectionFile, hostLog: () => "", stop: async () => undefined }),
    );
    // Capture's own request, answered in capture's form: one memory for each user message that is one plain sentence.
    twin.h.mock.addMatcher((body: Record<string, unknown>) => {
        if (!wholeText(body.system).includes("Extract durable project memory from conversation text")) return null;
        const messages = (body.messages ?? []) as { role: string; content: unknown }[];
        const user = [...messages].reverse().find((message) => message.role === "user");
        const raw = typeof user?.content === "string" ? user.content : ((user?.content as { text?: string }[] | undefined) ?? []).map((part) => part.text ?? "").join("");
        let sources: { id: string; role: string; text: string }[] = [];
        try { sources = (JSON.parse(raw) as { messages: typeof sources }).messages; } catch { sources = []; }
        const decisions = sources.map((source) => ({
            message_id: source.id,
            memories: source.role === "user" && /^Always .*[.]$/.test(source.text) ? [{ category: "PROJECT_RULES", content: source.text, quote: source.text, speaker: "user", lifetime: "lasting" }] : [],
        }));
        return { text: JSON.stringify({ version: 1, decisions }), usage: USAGE };
    });
    // One scripted tool call at a time: the next request that publishes the tool is answered with the call.
    twin.h.mock.addMatcher((body: Record<string, unknown>) => {
        if (twin.pending === null) return null;
        const name = publishedToolName(body, twin.pending.tool);
        if (!name) return null;
        const { input, id } = twin.pending;
        twin.pending = null;
        return { content: [{ type: "tool_use", id, name, input }], stop_reason: "tool_use" as const, usage: USAGE };
    });
    return twin;
}
let calls = 0;
async function tool(twin: Twin, session: string, name: string, input: Record<string, unknown>): Promise<void> {
    calls += 1;
    const id = `toolu_h320_${twin.x}_${calls}`;
    twin.pending = { tool: name, input, id };
    await twin.h.sendPrompt(session, "Use the tool.");
    let result: unknown = null;
    for (const request of twin.h.requests() as { body: { messages?: { content: unknown }[] } }[]) {
        for (const message of request.body.messages ?? []) {
            if (!Array.isArray(message.content)) continue;
            for (const block of message.content as { type?: string; tool_use_id?: string; content?: unknown }[]) {
                if (block.type === "tool_result" && block.tool_use_id === id) result = block.content;
            }
        }
    }
    twin.tools.push({ tool: name, input, result });
}
const waitForExtraction = async (twin: Twin, seconds: number): Promise<boolean> => {
    for (let i = 0; i < seconds * 5; i++) {
        if ((twin.h.requests() as { body: { system?: unknown } }[]).some((request) => wholeText(request.body.system).includes("Extract durable project memory"))) return true;
        await Bun.sleep(200);
    }
    return false;
};

const [a, b] = await Promise.all([open("a", principalA, "mirk"), open("b", principalB, "dovo")]);
const twins = [a, b];
const log: string[] = [];
const say = (text: string) => { log.push(`${new Date().toISOString()} ${text}`); console.log(text); };
try {
    await Promise.all(twins.map(async (twin) => { twin.sessions.push(await twin.h.createSession(project)); }));
    say(`sessions: a=${a.sessions[0]} b=${b.sessions[0]}`);
    await Promise.all(twins.map((twin) => twin.h.sendPrompt(twin.sessions[0], `Always check the ${twin.mark}d01 valve before a deploy.`)));
    const arrived = await Promise.all(twins.map((twin) => waitForExtraction(twin, 40)));
    say(`capture's request arrived at the twin's provider: a=${arrived[0]} b=${arrived[1]}`);
    await Bun.sleep(3000);
    await Promise.all(twins.map((twin) => tool(twin, twin.sessions[0], "eidnara_memory", { action: "create", category: "CONSTRAINTS", content: `Never touch the ${twin.mark}c01 ledger.` })));
    await Promise.all(twins.map((twin) => tool(twin, twin.sessions[0], "eidnara_note", { action: "write", content: `Note ${twin.mark}e01: ask about the tide.` })));
    await Promise.all(twins.map(async (twin) => { twin.sessions.push(await twin.h.createSession(project)); }));
    await Promise.all(twins.map((twin) => twin.h.sendPrompt(twin.sessions[1], "What is stored for this project?")));
    await Promise.all(twins.map((twin) => tool(twin, twin.sessions[1], "eidnara_search", { query: "mirk dovo" })));
    await Promise.all(twins.map((twin) => tool(twin, twin.sessions[1], "eidnara_note", { action: "read" })));
    await Bun.sleep(3000);
    say("steps done");
} catch (error) {
    say(`failed: ${String(error).slice(0, 2000)}`);
} finally {
    for (const twin of twins) {
        writeFileSync(join(out, `${twin.x}.requests.json`), `${JSON.stringify(twin.h.requests(), null, 1)}\n`);
        writeFileSync(join(out, `${twin.x}.tools.json`), `${JSON.stringify(twin.tools, null, 1)}\n`);
        writeFileSync(join(out, `${twin.x}.sessions.json`), `${JSON.stringify({ principal: twin.principal, sessions: twin.sessions })}\n`);
        try { writeFileSync(join(out, `${twin.x}.plugin.log`), String(twin.h.diagnosticLog()).slice(-20000)); } catch { /* no log */ }
    }
    writeFileSync(join(out, "order.log"), `${log.join("\n")}\n`);
    await Promise.all(twins.map((twin) => twin.h.dispose().catch(() => undefined)));
}
process.exit(0);
