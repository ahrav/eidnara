// t01-later: on an aged copy of the data root, a later Pi session of the same project: what Pi is told at its open,
// one typed message (H187_LATER names its marker number), and /eidnara-status. The scripted extractor still gives no
// answer for the messages that wait (h187waitpi, h187waitoc) and answers every other request with no memory.
import { join } from "node:path";
import { AWS_ENV, MODEL, MODEL_REF, mkPiEnv } from "@LAB@/lib.ts";
import { PiRpcClient } from "@REPO@/packages/e2e-tests/src/pi-runner/rpc-client";

export async function laterPi(ctx: any, texts: string[], commands: string[]): Promise<Record<string, unknown>> {
    const peers = ctx.product.peers;
    peers.live.captures = {
        filter(test: (capture: any) => boolean) {
            if (test({ quote: "h187waitpi" }) || test({ quote: "h187waitoc" })) throw new Error("h187: the scripted extractor gives no answer");
            return [];
        },
    } as any;
    ctx.piEnvA ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    const rpc: any = new PiRpcClient({
        mockProviderURL: peers.sentinel.http1Url,
        env: ctx.piEnvA,
        modelContextLimit: 30_000,
        bedrock: { baseUrl: peers.live.h2Url, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: peers.sentinel.http1Url },
        eidnaraConfig: {
            host: { connection_file: ctx.host.connectionFile },
            execute_threshold_percentage: 25,
            history_summarizer: { model: MODEL_REF },
            memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
        },
    } as any);
    const said: string[] = [];
    rpc.onEvent((event: any) => {
        if (event.type === "extension_ui_request" && event.method === "notify") said.push(`[notify ${event.notifyType}] ${event.message}`);
        else if (event.type === "entry_appended" && event.entry?.customType?.startsWith("eidnara")) said.push(`[entry ${event.entry.data?.title}] ${event.entry.data?.text}`);
    });
    await rpc.start();
    const { data } = await rpc.sendCommand("get_state");
    await Bun.sleep(3000);
    for (const text of texts) {
        const end = rpc.waitForEvent((event: any) => event.type === "agent_end", { timeoutMs: 180_000, label: "agent_end" });
        await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 180_000 });
        await end;
        await Bun.sleep(6000);
    }
    for (const command of commands) {
        said.push(`> ${command}`);
        await rpc.sendCommand("prompt", { message: command }, { timeoutMs: 60_000 });
        await Bun.sleep(2500);
    }
    await rpc.shutdown();
    return { sessionId: data?.sessionId, at: new Date().toISOString(), said };
}

export default async function (ctx: any) {
    return laterPi(ctx, ["h187laterpi000 a note for today: the wexley client was slow again this morning."], ["/eidnara-status"]);
}
