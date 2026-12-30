// Seat h302, joint P (Pi): the Pi plugin of this tree's release in a scripted session over the repository's mock
// provider, against a daemon that runs already and that `host.connection_file` names.
// Usage (from packages/e2e-tests of a release's tree): bun h302-p-pi.ts <connection file> <out file>
import { spawnSync } from "node:child_process";
import { rmSync, writeFileSync } from "node:fs";
import { PiTestHarness } from "./src/pi-harness";
import { createPiIsolatedEnv } from "./src/pi-runner/spawn";
import { runScriptedPiToolCall } from "./src/scripted-pi-tool-call";

const [connectionFile, outFile, hostBin, dataRoot] = process.argv.slice(2);
const MEMORY_TEXT = "h302 rule: the tide gauge is read at seven";
const usage = { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 };
const out: Record<string, unknown> = { harness: "pi" };
const cut = (value: unknown, n: number): string => String(value).slice(0, n);

function textOf(message: unknown): string {
    const content = (message as { content?: unknown } | null)?.content;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return content
        .map((part) => (typeof (part as { text?: unknown })?.text === "string" ? (part as { text: string }).text : ""))
        .join("\n");
}

function requestSummary(request: { body: Record<string, unknown> } | null): Record<string, unknown> {
    if (!request) return { request: null };
    const body = request.body;
    const whole = JSON.stringify(body);
    const messages = (body.messages ?? []) as unknown[];
    const tools = ((body.tools ?? []) as Array<{ name?: string }>).map((tool) => tool?.name);
    return {
        messages: messages.length,
        eidnara_tools: tools.filter((name) => typeof name === "string" && name.includes("eidnara")).sort(),
        m0_session_history: textOf(messages[0]).includes("<session-history>"),
        has_project_memory_block: whole.includes("<project-memory>"),
        has_memory_text: whole.includes("the tide gauge is read at seven"),
        block_in_messages: JSON.stringify([body.messages, body.system]).includes("<project-memory>"),
        seeded_text_in_messages: JSON.stringify([body.messages, body.system]).includes("the pilot boards at the outer buoy"),
        bytes: whole.length,
        project_memory_at: (() => { const at = whole.indexOf("<project-memory>"); return at < 0 ? null : whole.slice(Math.max(0, at - 200), at + 900); })(),
    };
}

function notices(events: unknown[]): string[] {
    const found: string[] = [];
    for (const event of events) {
        const e = event as { type?: unknown };
        if (e.type === "message_update" || e.type === "message_start" || e.type === "message_end") continue;
        const text = JSON.stringify(event);
        if (/notify|eidnara|Eidnara/.test(text) && !/"type":"(turn_|agent_|tool_execution)/.test(text)) {
            found.push(text.slice(0, 700));
        }
    }
    return found.slice(0, 12);
}

const env = createPiIsolatedEnv();
const config = { host: { connection_file: connectionFile } };
let h: PiTestHarness | undefined;
const seen: unknown[] = [];
try {
    h = await PiTestHarness.create({ env, eidnaraConfig: config });
    const rpc = (h as unknown as { rpc: { onEvent(l: (e: unknown) => void): () => void; getStderr(): string } }).rpc;
    rpc.onEvent((event) => seen.push(event));
    h.mock.reset();
    h.mock.setDefault({ text: "h302 pi turn one", usage });
    try {
        const turn = await h.sendPrompt("h302 first prompt of the first session", { timeoutMs: 120_000 });
        out.turn1 = {
            assistantText: turn.assistantText,
            exitCode: turn.exitCode,
            request: requestSummary(h.mock.lastRequest() as never),
        };
    } catch (error) {
        out.turn1_error = cut(error, 1500);
    }
    try {
        const result = await runScriptedPiToolCall(h, "eidnara_memory", {
            action: "create",
            content: MEMORY_TEXT,
            category: "PROJECT_RULES",
        });
        out.memory_create = cut(result, 700);
    } catch (error) {
        out.memory_create_error = cut(error, 1500);
    }
    try {
        const result = await runScriptedPiToolCall(h, "eidnara_search", { query: "tide gauge", sources: ["memory"] });
        out.search = cut(result, 900);
        out.search_has_memory_text = result.includes("the tide gauge is read at seven");
    } catch (error) {
        out.search_error = cut(error, 1500);
    }
    out.notices_session1 = notices(seen);
    out.stderr_session1 = cut(rpc.getStderr().slice(-1500), 1500);
} catch (error) {
    out.create_error = cut(error, 2500);
} finally {
    await h?.dispose().catch((error: unknown) => {
        out.dispose1_error = cut(error, 400);
    });
}

// Between the sessions the daemon's own build seeds one statement of source kind `user` into the session's project.
if (hostBin && dataRoot) {
    const statement = JSON.stringify({
        workspace: "ws-h302-p",
        directory: env.workdir,
        existing_project: true,
        write: {
            put: {
                name: "h302-user-rule",
                memory: {
                    category: "PROJECT_RULES",
                    summary: "the pilot boards at the outer buoy",
                    rationale: "",
                    source_kind: "user",
                    lineage: "eidnara_memory",
                },
            },
        },
    });
    const seeded = spawnSync(hostBin, ["gateway", "--seed", statement], {
        env: {
            XDG_DATA_HOME: dataRoot,
            EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
            EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
        },
        encoding: "utf8",
        timeout: 60_000,
    });
    out.seed_between = cut(`${seeded.stdout ?? ""}${seeded.stderr ?? ""}`.split("\nusage:")[0], 400);
}

// A second Pi process on the same project: a new session, which should be given the stored rule.
let h2: PiTestHarness | undefined;
const seen2: unknown[] = [];
try {
    h2 = await PiTestHarness.create({ env, eidnaraConfig: config });
    const rpc = (h2 as unknown as { rpc: { onEvent(l: (e: unknown) => void): () => void; getStderr(): string } }).rpc;
    rpc.onEvent((event) => seen2.push(event));
    h2.mock.reset();
    h2.mock.setDefault({ text: "h302 pi turn two", usage });
    const turn = await h2.sendPrompt("h302 first prompt of the second session", { timeoutMs: 120_000 });
    out.session2 = {
        assistantText: turn.assistantText,
        exitCode: turn.exitCode,
        request: requestSummary(h2.mock.lastRequest() as never),
    };
    try {
        const result = await runScriptedPiToolCall(h2, "eidnara_search", { query: "tide gauge pilot buoy", sources: ["memory"] });
        out.search2 = cut(result, 900);
        out.search2_has_memory_text = result.includes("the tide gauge is read at seven");
        out.search2_has_seeded_text = result.includes("the pilot boards at the outer buoy");
    } catch (error) {
        out.search2_error = cut(error, 1500);
    }
    out.notices_session2 = notices(seen2);
} catch (error) {
    out.session2_error = cut(error, 2000);
} finally {
    await h2?.dispose().catch(() => undefined);
    rmSync(env.baseDir, { recursive: true, force: true });
}
writeFileSync(outFile as string, `${JSON.stringify(out)}\n`);
console.log(`H302-RESULT ${JSON.stringify(out)}`);
process.exit(0);
