// seat h515, taken from the seat h454 (eid-outside/eid-1/outside-h454-usability, pi-walk.ts) with its two names changed: one real Pi process with the built Eidnara extension, joined to a running daemon by its connection file;
// the scripted model calls the tools given on the command line, one turn each, and the tool's result text is printed.
// An argument that begins with "/" is typed as a command of the extension, and the notice it shows is printed.
// usage: bun pi-walk.ts <data root of the daemon> <working directory> <principal or -> <session id or -> (<tool>=<json arguments> | /<command>)...
import { connectionFilePath } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-lifecycle/index.ts";
import { DEFAULT_MOCK_RESPONSE } from "/data/tsw/checkout/packages/e2e-tests/src/harness-primitives.ts";
import { MockProvider } from "/data/tsw/checkout/packages/e2e-tests/src/mock-provider/server.ts";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness.ts";
import { PiRpcClient } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/rpc-client.ts";
import { createPiIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn.ts";
import {
    DEFAULT_SCRIPTED_TOOL_USAGE,
    findToolResultText,
    publishedToolName,
} from "/data/tsw/checkout/packages/e2e-tests/src/scripted-tool-call.ts";

// As runScriptedPiToolCall of the e2e package, with a call id that is new in every process: a session that a later
// process goes on with holds the earlier calls, and an equal id would read an earlier call's result.
let scripted = 0;
async function runScriptedPiToolCall(pi: PiTestHarness, tool: string, input: Record<string, unknown>): Promise<string> {
    const callId = `toolu_h515_${process.pid}_${Date.now()}_${++scripted}`;
    let published = false;
    pi.mock.reset();
    pi.mock.addMatcher((body) => {
        if (published) return null;
        const name = publishedToolName(body, tool);
        if (!name) return null;
        published = true;
        return { content: [{ type: "tool_use", id: callId, name, input }], stop_reason: "tool_use" as const, usage: DEFAULT_SCRIPTED_TOOL_USAGE };
    });
    pi.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    const turn = await pi.sendPrompt(`Run ${tool}.`);
    if (turn.exitCode !== null || turn.signalCode !== null) throw new Error(`Pi exited during ${tool}; standard error: ${turn.stderr}`);
    if (!published) throw new Error(`Pi never published ${tool}`);
    const result = findToolResultText(pi, callId);
    if (result === null) throw new Error(`Pi returned no tool_result for ${tool}`);
    return result;
}

type Rpc = {
    waitForEvent(
        predicate: (event: Record<string, unknown>) => boolean,
        options: { label: string; timeoutMs?: number },
    ): Promise<Record<string, unknown>>;
    sendCommand(command: string, body?: Record<string, unknown>): Promise<{ data?: Record<string, unknown> }>;
    onEvent(listener: (event: Record<string, unknown>) => void): () => void;
};

const [dataRoot, workdir, principal, session, ...calls] = process.argv.slice(2);
if (!dataRoot || !workdir || !principal || !session) throw new Error("usage: see the head of this file");
// One agent directory for every run of one scratch root, so that Pi keeps its sessions where a person's Pi keeps them.
const base = process.env.H515_PI_BASE;
const env = { ...createPiIsolatedEnv(), workdir };
if (base) Object.assign(env, { agentDir: `${base}/agent`, pluginDir: `${base}/agent/extensions/eidnara-pi` });
const eidnaraConfig: Record<string, unknown> = { host: { connection_file: connectionFilePath(dataRoot) } };
if (principal !== "-") eidnaraConfig.principal = principal;
const mock = new MockProvider();
const { baseURL } = await mock.start();
mock.setDefault(DEFAULT_MOCK_RESPONSE);
const rpc = new PiRpcClient({
    env,
    mockProviderURL: baseURL,
    eidnaraConfig,
    ...(session === "-" ? {} : { extraArgs: ["--session-id", session] }),
});
const notices: string[] = [];
(rpc as unknown as Rpc).onEvent((event) => {
    if (event.type === "extension_ui_request" && event.method === "notify") notices.push(String(event.message));
});
await rpc.start();
const Harness = PiTestHarness as unknown as new (mock: MockProvider, rpc: PiRpcClient, ownsEnv: boolean) => PiTestHarness;
const pi = new Harness(mock, rpc, true);
try {
    const state = await (rpc as unknown as Rpc).sendCommand("get_state");
    console.log(JSON.stringify({ tool: "get_state", input: {}, result: JSON.stringify({ sessionId: state.data?.sessionId }) }));
    for (const call of calls) {
        let tool = call;
        let input: Record<string, unknown> = {};
        let text: string;
        try {
            if (call.startsWith("/")) {
                const shown = (rpc as unknown as Rpc).waitForEvent(
                    (event) => event.type === "extension_ui_request" && event.method === "notify" && String(event.message).startsWith("## "),
                    { label: call, timeoutMs: 30_000 },
                );
                void (rpc as unknown as Rpc).sendCommand("prompt", { message: call }).catch(() => undefined);
                text = String((await shown).message);
            } else {
                const at = call.indexOf("=");
                tool = call.slice(0, at);
                input = JSON.parse(call.slice(at + 1)) as Record<string, unknown>;
                text = await runScriptedPiToolCall(pi, tool, input);
            }
        } catch (error) {
            text = `THREW: ${error instanceof Error ? error.message : String(error)}`;
        }
        console.log(JSON.stringify({ tool, input, result: text }));
    }
    console.log(JSON.stringify({ tool: "notices", input: {}, result: notices.filter((n) => !n.startsWith("## ")).join(" || ") }));
} finally {
    await pi.dispose();
}
