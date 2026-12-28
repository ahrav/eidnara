// x01-capture-off: the person has set memory.auto_capture to false in their own file (no summarizer model named
// answered): a Pi session of the project in which H187_TEXTS (ctx.unreadTexts) are typed, then /eidnara-status.
// Everything the extension asks the interface to show is recorded, from the open of the session on.
import { join } from "node:path";
import { AWS_ENV, MODEL, mkPiEnv } from "@LAB@/lib.ts";
import { PiRpcClient } from "@REPO@/packages/e2e-tests/src/pi-runner/rpc-client";

export async function captureOffPi(ctx: any, texts: string[], commands: string[]): Promise<Record<string, unknown>> {
    const peers = ctx.product.peers;
    ctx.piEnvX ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi-x`), ctx.pa);
    const rpc: any = new PiRpcClient({
        mockProviderURL: peers.sentinel.http1Url,
        env: ctx.piEnvX,
        modelContextLimit: 30_000,
        bedrock: { baseUrl: peers.live.h2Url, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: peers.sentinel.http1Url },
        eidnaraConfig: {
            host: { connection_file: ctx.host.connectionFile },
            memory: { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
        },
    } as any);
    const said: string[] = [];
    rpc.onEvent((event: any) => {
        if (event.type === "extension_ui_request" && event.method === "notify") said.push(`[notify ${event.notifyType}] ${event.message}`);
        else if (event.type === "extension_ui_request" && event.method === "setStatus" && event.statusText) said.push(`[status ${event.statusKey}] ${event.statusText}`);
        else if (event.type === "entry_appended" && event.entry?.customType?.startsWith("eidnara")) said.push(`[entry ${event.entry.data?.title}] ${event.entry.data?.text}`);
    });
    await rpc.start();
    const { data } = await rpc.sendCommand("get_state");
    await Bun.sleep(4000);
    for (const text of texts) {
        const end = rpc.waitForEvent((event: any) => event.type === "agent_end", { timeoutMs: 180_000, label: "agent_end" });
        await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 180_000 });
        await end;
        await Bun.sleep(5000);
    }
    for (const command of commands) {
        said.push(`> ${command}`);
        await rpc.sendCommand("prompt", { message: command }, { timeoutMs: 60_000 });
        await Bun.sleep(2500);
    }
    await rpc.shutdown();
    return { sessionId: data?.sessionId, at: new Date().toISOString(), said, stderr: String(rpc.getStderr()).slice(-400) };
}

export default async function (ctx: any) {
    return captureOffPi(
        ctx,
        [`h187capoffpi${ctx.capoff ?? "000"} a note typed with capture off: the quimby worker was slow.`],
        ["/eidnara-status"],
    );
}
