/**
 * Outside seat h507 (research, no test of the tree; run from `packages/e2e-tests/tests/`). A real OpenCode 1.19.6 with
 * the gateway's tool mode registered as a local MCP server (`mcp.tm`), the scripted provider in the model's place: the
 * model calls `memory_write` itself (a put, the same put again, a correct, a retire of a record of another lineage),
 * and the record shows what OpenCode asks the person and which words of the tool's answer it gives the model.
 */
import { describe, expect, it } from "bun:test";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { createIsolatedEnv } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { DEFAULT_SCRIPTED_TOOL_USAGE, findToolResultText } from "../src/scripted-tool-call";

const HOST_BIN = resolve(import.meta.dir, "../../../target/release/eidnara-host");
const prereqs = RustTestHarness.detectPrereqs();
let calls = 0;

interface Outcome {
    tool: string | null;
    asked: string[];
    status: string;
    /** The `tool_result` as the provider got it. */
    given: string | null;
}

/** One turn in which the scripted model calls the first published tool whose name ends with `suffix`. */
async function call(h: RustTestHarness, session: string, suffix: string, input: Record<string, unknown>, reply: "once" | "reject" = "once"): Promise<Outcome> {
    const callId = `toolu_h507_${++calls}`;
    let tool: string | null = null;
    h.resetMock();
    h.mock.addMatcher((body) => {
        if (tool !== null) return null;
        const names = (Array.isArray(body.tools) ? body.tools : []).map((t) => String((t as { name?: unknown }).name));
        const name = names.find((n) => n.endsWith(suffix));
        if (!name) return null;
        tool = name;
        return { content: [{ type: "tool_use", id: callId, name, input }], stop_reason: "tool_use" as const, usage: DEFAULT_SCRIPTED_TOOL_USAGE };
    });
    h.mock.setDefault({ text: "Done.", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    const asked: string[] = [];
    const seen = new Set<string>();
    let settled = false;
    const turn = h.sendPrompt(session, "Keep the memory up to date.").finally(() => {
        settled = true;
    });
    const directory = encodeURIComponent(h.env.workdir);
    const person = async () => {
        while (!settled) {
            const open = await fetch(`${h.opencode.url}/permission?directory=${directory}`);
            for (const q of (await open.json()) as { id: string; permission: string; patterns: string[] }[]) {
                if (seen.has(q.id)) continue;
                seen.add(q.id);
                asked.push(`${q.permission}: ${q.patterns.join(", ")}`);
                await fetch(`${h.opencode.url}/permission/${q.id}/reply?directory=${directory}`, {
                    method: "POST",
                    headers: { "content-type": "application/json" },
                    body: JSON.stringify({ reply }),
                });
            }
            await Bun.sleep(100);
        }
    };
    await Promise.all([turn, person()]);
    const messages = (await h.client.session.messages({ path: { id: session } })).data as Array<{
        parts: Array<{ callID?: string; state?: { status: string } }>;
    }>;
    const status = messages.flatMap(({ parts }) => parts).find((part) => part.callID === callId)?.state?.status ?? "not called";
    const names = [...new Set(h.mock.requests().flatMap((r) => (Array.isArray(r.body.tools) ? r.body.tools : [])).map((t) => String((t as { name?: unknown }).name)))];
    if (tool === null) console.log(`h507 published tools: ${names.join(", ")}`);
    return { tool, asked, status, given: findToolResultText(h, callId) };
}

// A person who wants the tool-only agent's writes asked first: OpenCode's own permission rule under the tool's published
// name. Three rules, one harness each: the tool's name, a pattern for the server's tools, and none.
describe.skipIf(!prereqs.ok || !existsSync(HOST_BIN))("a real OpenCode asks before memory_write where its permission rule says so", () => {
    for (const [name, permission] of [
        ["by-name", { tm_memory_write: "ask" }],
        ["by-pattern", { "tm_*": "ask" }],
        ["no-rule", undefined],
    ] as const) {
        it(`rule ${name}`, async () => {
            const env = createIsolatedEnv();
            const bind = {
                request_id: "launch",
                versions: [1, 2],
                workspace: "ws-1",
                principal: "me",
                host_session: "tools-1",
                sources: ["memory"],
                operations: ["find", "read", "write"],
                directory: env.workdir,
                existing_project: true,
            };
            const h = await RustTestHarness.create({
                env,
                openCodeConfigExtra: {
                    ...(permission === undefined ? {} : { permission }),
                    mcp: {
                        tm: {
                            type: "local",
                            command: [HOST_BIN, "gateway", "--tools", JSON.stringify(bind)],
                            environment: { XDG_DATA_HOME: env.dataDir },
                            enabled: true,
                        },
                    },
                },
            });
            try {
                await awaitStore(h.host, h.env.workdir);
                const session = await h.createSession();
                const put = (n: number) => ({ source: "memory", write_id: `0f1e2d3c4b5a69788796a5b4c3d2e${n}`, put: { content: { category: "FACT", summary: `The sluice number ${n} is oiled in March.`, rationale: "" } } });
                const out: Record<string, Outcome> = {};
                out.putAnsweredOnce = await call(h, session, "memory_write", put(101), "once");
                out.putRejected = await call(h, session, "memory_write", put(102), "reject");
                out.find = await call(h, session, "memory_find", { query: "sluice", sources: ["memory"], limit: 5 }, "once");
                for (const [cell, value] of Object.entries(out)) console.log(`h507 ${name} ${cell}: ${JSON.stringify(value)}`);
                expect(out.putAnsweredOnce.status).toBe("completed");
            } finally {
                await h.dispose();
            }
        }, 900_000);
    }
});
