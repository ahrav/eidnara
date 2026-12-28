// t03-open: a Pi session of the project is opened and nothing is typed for 12 s: everything the extension asks the
// interface to show (every extension_ui_request, every appended entry), to see what Pi says unasked of what waits.
import { AWS_ENV, MODEL, MODEL_REF } from "@LAB@/lib.ts";
import { PiRpcClient } from "@REPO@/packages/e2e-tests/src/pi-runner/rpc-client";

export default async function (ctx: any) {
    const peers = ctx.product.peers;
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
    const seen: string[] = [];
    rpc.onEvent((event: any) => {
        if (event.type === "extension_ui_request" || event.type === "entry_appended") seen.push(JSON.stringify(event).slice(0, 700));
    });
    await rpc.start();
    await rpc.sendCommand("get_state");
    await Bun.sleep(12_000);
    await rpc.shutdown();
    return { at: new Date().toISOString(), seen, stderr: String(rpc.getStderr()).slice(-600) };
}
