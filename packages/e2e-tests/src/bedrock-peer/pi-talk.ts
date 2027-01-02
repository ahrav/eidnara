import { PiRpcClient } from "../pi-runner/rpc-client";
import type { PiIsolatedEnv, PiRunnerOptions } from "../pi-runner/spawn";
import type { HermeticHostStack } from "../rust-runner/hermetic-host";
import type { Talk } from "../standing-rules";
import {
    AWS_ENV,
    chosen,
    MODEL,
    MODEL_REF,
    type Peers,
    peerDiagnostics,
    type SessionSettings,
} from "./scenario";

/**
 * Pi over its RPC mode with the plugin that `env` links and the prompt templates of its project, one process for each
 * session. `notices` holds what Pi told its user, in every session.
 */
export function piTalk(
    peers: Peers,
    env: PiIsolatedEnv,
    host: HermeticHostStack,
    /** `command` is a Pi that loads the extensions of `env` by itself. */
    {
        command,
        principal,
        extraArgs,
        extraEnv,
        settings,
        piSettingsExtra,
    }: { command?: string; principal?: string; settings?: SessionSettings } & Pick<
        PiRunnerOptions,
        "extraArgs" | "extraEnv" | "piSettingsExtra"
    > = {},
): Talk & { client(): PiRpcClient; close(): Promise<void>; readonly notices: readonly string[] } {
    let rpc: PiRpcClient | undefined;
    const notices: string[] = [];
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\npi stderr:\n${rpc?.getStderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    const close = async (): Promise<void> => {
        await rpc?.shutdown();
        rpc = undefined;
    };
    /** The file of each session that was begun, by its id. */
    const files = new Map<string, string>();
    const start = async (sessionFile?: string): Promise<string> => {
        await close();
        rpc = new PiRpcClient({
            ...(command === undefined ? {} : { command }),
            extraArgs,
            piSettingsExtra,
            mockProviderURL: peers.sentinel.http1Url,
            env,
            sessionFile,
            // As a shell has it, which keeps the name of a directory that was entered through a link.
            extraEnv: { PWD: env.workdir, ...extraEnv },
            promptTemplates: true,
            modelContextLimit: 30_000,
            bedrock: {
                baseUrl: peers.live.h2Url,
                model: MODEL,
                env: AWS_ENV,
                anthropicSentinelUrl: peers.sentinel.http1Url,
            },
            eidnaraConfig: {
                ...(principal === undefined ? {} : { principal }),
                host: { connection_file: host.connectionFile },
                execute_threshold_percentage: 25,
                history_summarizer: { model: MODEL_REF },
                memory: {
                    enabled: true,
                    auto_capture: true,
                    auto_search: { enabled: false },
                    git_commit_indexing: { enabled: false },
                },
                ...chosen(settings),
            },
        });
        rpc.onEvent((event) => {
            if (event.type === "extension_ui_request" && event.method === "notify")
                notices.push(String(event.message));
        });
        await rpc.start();
        const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>(
            "get_state",
        );
        if (typeof data?.sessionId !== "string")
            throw new Error(`Pi began no session\n${diagnostics()}`);
        if (typeof data.sessionFile === "string") files.set(data.sessionId, data.sessionFile);
        return data.sessionId;
    };
    const client = (): PiRpcClient => {
        if (!rpc) throw new Error("no session is open");
        return rpc;
    };
    return {
        client,
        host,
        peer: peers.live,
        diagnostics,
        close,
        notices,
        open: () => start(),
        async reopen(id) {
            const file = files.get(id);
            if (!file || (await start(file)) !== id)
                throw new Error(`Pi did not go on with session ${id}\n${diagnostics()}`);
        },
        async prompt(text) {
            const timeoutMs = 180_000;
            const end = client().waitForEvent((event) => event.type === "agent_end", {
                timeoutMs,
                label: "agent_end",
            });
            // A prompt that fails is what is thrown below, and nobody waits for its end then.
            end.catch(() => undefined);
            const response = await client().sendCommand("prompt", { message: text }, { timeoutMs });
            if (response.success === false)
                throw new Error(`prompt failed: ${JSON.stringify(response)}\n${diagnostics()}`);
            await end;
        },
        identity: (session) => ({
            project_root: env.workdir,
            harness: "pi",
            session,
            ...(principal === undefined ? {} : { principal }),
        }),
    };
}
