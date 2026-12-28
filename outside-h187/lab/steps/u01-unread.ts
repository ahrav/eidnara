// u01-unread: a person who has named no summarizer model (the state of a fresh install until `eidnara setup` is
// answered): a Pi session of the project in which H187_TEXTS (ctx.unreadTexts) are typed, then /eidnara-status.
// Everything the extension asks the interface to show is recorded, from the open of the session on.
import { join } from "node:path";
import { AWS_ENV, MODEL, mkPiEnv } from "@LAB@/lib.ts";
import { PiRpcClient } from "@REPO@/packages/e2e-tests/src/pi-runner/rpc-client";

export async function unreadPi(ctx: any, texts: string[], commands: string[]): Promise<Record<string, unknown>> {
    const peers = ctx.product.peers;
    ctx.piEnvU ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi-u`), ctx.pa);
    const rpc: any = new PiRpcClient({
        mockProviderURL: peers.sentinel.http1Url,
        env: ctx.piEnvU,
        modelContextLimit: 30_000,
        bedrock: { baseUrl: peers.live.h2Url, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: peers.sentinel.http1Url },
        eidnaraConfig: {
            host: { connection_file: ctx.host.connectionFile },
            memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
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
    return unreadPi(
        ctx,
        ["Name every scratch file of the zorv relay with the prefix h187unreadpi000_.", "The brindle console listens on port 7001 under the name h187unreadpi001."],
        ["/eidnara-status"],
    );
}
