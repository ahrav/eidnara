import type { IsolatedEnv, SpawnedOpencode } from "../opencode-runner/spawn";
import type { HermeticHostStack } from "../rust-runner/hermetic-host";
import type { Talk } from "../standing-rules";
import { MODEL, type Peers, peerDiagnostics } from "./scenario";

interface OpencodeClient {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
    };
}

/** OpenCode's own server with the plugin that its config names, spoken to as its terminal does. */
export async function opencodeTalk(
    peers: Peers,
    env: IsolatedEnv,
    host: HermeticHostStack,
    opencode: SpawnedOpencode,
): Promise<Talk> {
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
                query: { directory: env.workdir },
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
        identity: (session) => ({ project_root: env.workdir, harness: "opencode", session }),
    };
}
