import {
    type IsolatedEnv,
    type SpawnedOpencode,
    type SpawnOptions,
    spawnOpencode,
} from "../opencode-runner/spawn";
import type { HermeticHostStack } from "../rust-runner/hermetic-host";
import type { Talk } from "../standing-rules";
import {
    AWS_ENV,
    CREDENTIALS,
    chosen,
    MODEL,
    MODEL_REF,
    type Peers,
    peerDiagnostics,
    type SessionSettings,
} from "./scenario";

interface OpencodeClient {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        command(args: unknown): Promise<{ error?: unknown }>;
    };
}

interface OpencodeTalk extends Talk {
    /** What a command of Eidnara's answers in the session: no terminal shows it, so its request fails with the text. */
    command(command: string, args: string): Promise<string>;
}

/** OpenCode's own server with the plugin that its config names, spoken to as its terminal does. */
export async function opencodeTalk(
    peers: Peers,
    env: IsolatedEnv,
    host: HermeticHostStack,
    opencode: SpawnedOpencode,
    directory = env.workdir,
): Promise<OpencodeTalk> {
    const { createOpencodeClient } = await import("@opencode-ai/sdk");
    /** As long as Pi's turn has. */
    const deadline = () => AbortSignal.timeout(180_000);
    const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as OpencodeClient;
    let sessionId: string | undefined;
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\nopencode stderr:\n${opencode.stderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    return {
        host,
        peer: peers.live,
        diagnostics,
        async open() {
            const { data } = await client.session.create({
                query: { directory },
                signal: deadline(),
            });
            if (!data) throw new Error(`OpenCode began no session\n${diagnostics()}`);
            sessionId = data.id;
            return data.id;
        },
        async reopen(id) {
            sessionId = id;
        },
        async prompt(text) {
            const { error } = await client.session.prompt({
                path: { id: sessionId },
                signal: deadline(),
                body: {
                    model: { providerID: "amazon-bedrock", modelID: MODEL },
                    parts: [{ type: "text", text }],
                },
            });
            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${diagnostics()}`);
        },
        async command(command, args) {
            const body = { command, arguments: args, model: `amazon-bedrock/${MODEL}` };
            return String((await client.session.command({ path: { id: sessionId }, body })).error);
        },
        identity: (session) => ({ project_root: directory, harness: "opencode", session }),
    };
}

/**
 * Starts OpenCode in the window and with the thresholds at which the turns of `foldSession` fold a session, as `piTalk`
 * starts Pi.
 */
export function spawnFoldingOpencode(
    peers: Peers,
    env: IsolatedEnv,
    host: HermeticHostStack,
    {
        settings,
        extraEnv,
        openCodeConfigExtra,
    }: { settings?: SessionSettings } & Pick<SpawnOptions, "extraEnv" | "openCodeConfigExtra"> = {},
): Promise<SpawnedOpencode> {
    const { live, sentinel } = peers;
    return spawnOpencode({
        mockProviderURL: sentinel.http1Url,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: 30_000,
        bedrock: {
            baseURL: live.http1Url,
            region: CREDENTIALS.region,
            model: MODEL,
            anthropicSentinelURL: sentinel.http1Url,
        },
        eidnaraConfig: {
            execute_threshold_percentage: 25,
            protected_tags: 1,
            history_summarizer: { model: MODEL_REF },
            memory: { auto_capture: true, auto_search: { enabled: false } },
            ...chosen(settings),
        },
        extraEnv: { ...AWS_ENV, ...extraEnv },
        openCodeConfigExtra,
    });
}
