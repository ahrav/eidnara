import { PiRpcClient } from "../pi-runner/rpc-client";
import type { PiIsolatedEnv } from "../pi-runner/spawn";
import type { HermeticHostStack } from "../rust-runner/hermetic-host";
import type { Talk } from "../standing-rules";
import { AWS_ENV, MODEL, MODEL_REF, type Peers, peerDiagnostics } from "./scenario";

/**
 * Pi over its RPC mode with the plugin that `env` links and the prompt templates of its project, one process for each
 * session. `notices` holds what Pi told its user, in every session.
 */
export function piTalk(
    peers: Peers,
    env: PiIsolatedEnv,
    host: HermeticHostStack,
): Talk & { close(): Promise<void>; readonly notices: readonly string[] } {
    let rpc: PiRpcClient | undefined;
    const notices: string[] = [];
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\npi stderr:\n${rpc?.getStderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    const close = async (): Promise<void> => {
        await rpc?.shutdown();
        rpc = undefined;
    };
    return {
        host,
        peer: peers.live,
        diagnostics,
        close,
        notices,
        async open() {
            await close();
            rpc = new PiRpcClient({
                mockProviderURL: peers.sentinel.http1Url,
                env,
                // As a shell has it, which keeps the name of a directory that was entered through a link.
                extraEnv: { PWD: env.workdir },
                promptTemplates: true,
                modelContextLimit: 30_000,
                bedrock: {
                    baseUrl: peers.live.h2Url,
                    model: MODEL,
                    env: AWS_ENV,
                    anthropicSentinelUrl: peers.sentinel.http1Url,
                },
                eidnaraConfig: {
                    host: { connection_file: host.connectionFile },
                    execute_threshold_percentage: 25,
                    history_summarizer: { model: MODEL_REF },
                    memory: {
                        enabled: true,
                        auto_capture: true,
                        auto_search: { enabled: false },
                        git_commit_indexing: { enabled: false },
                    },
                },
            });
            rpc.onEvent((event) => {
                if (event.type === "extension_ui_request" && event.method === "notify")
                    notices.push(String(event.message));
            });
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string }>("get_state");
            if (typeof data?.sessionId !== "string")
                throw new Error(`Pi began no session\n${diagnostics()}`);
            return data.sessionId;
        },
        async prompt(text) {
            if (!rpc) throw new Error("no session is open");
            const timeoutMs = 180_000;
            const end = rpc.waitForEvent((event) => event.type === "agent_end", {
                timeoutMs,
                label: "agent_end",
            });
            // A prompt that fails is what is thrown below, and nobody waits for its end then.
            end.catch(() => undefined);
            const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs });
            if (response.success === false)
                throw new Error(`prompt failed: ${JSON.stringify(response)}\n${diagnostics()}`);
            await end;
        },
        identity: (session) => ({ project_root: env.workdir, harness: "pi", session }),
    };
}
