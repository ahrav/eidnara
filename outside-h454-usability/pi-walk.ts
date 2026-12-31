// seat h454: one real Pi process with the built Eidnara extension, joined to a running daemon by its connection file;
// the scripted model calls the tools given on the command line, one turn each, and the tool's result text is printed.
// An argument that begins with "/" is typed as a command of the extension, and the notice it shows is printed.
// usage: bun pi-walk.ts <data root of the daemon> <working directory> <principal or -> (<tool>=<json arguments> | /<command>)...
import { connectionFilePath } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-lifecycle/index.ts";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness.ts";
import { createPiIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn.ts";
import { runScriptedPiToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-pi-tool-call.ts";

type Rpc = {
    waitForEvent(
        predicate: (event: Record<string, unknown>) => boolean,
        options: { label: string; timeoutMs?: number },
    ): Promise<Record<string, unknown>>;
    sendCommand(command: string, body: Record<string, unknown>): Promise<unknown>;
};

const [dataRoot, workdir, principal, ...calls] = process.argv.slice(2);
if (!dataRoot || !workdir || !principal) throw new Error("usage: see the head of this file");
const env = { ...createPiIsolatedEnv(), workdir };
const eidnaraConfig: Record<string, unknown> = { host: { connection_file: connectionFilePath(dataRoot) } };
if (principal !== "-") eidnaraConfig.principal = principal;
const pi = await PiTestHarness.create({ env, eidnaraConfig });
try {
    for (const call of calls) {
        let tool = call;
        let input: Record<string, unknown> = {};
        let text: string;
        try {
            if (call.startsWith("/")) {
                const rpc = (pi as unknown as { rpc: Rpc }).rpc;
                const shown = rpc.waitForEvent(
                    (event) => event.type === "extension_ui_request" && event.method === "notify",
                    { label: call, timeoutMs: 30_000 },
                );
                void rpc.sendCommand("prompt", { message: call }).catch(() => undefined);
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
} finally {
    await pi.dispose();
}
