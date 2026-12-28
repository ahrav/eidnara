// oc.ts: OpenCode as a Talk, after the tip's bedrock-peer/opencode-talk.ts.
import { MODEL, peerDiagnostics } from "@REPO@/packages/e2e-tests/src/bedrock-peer/scenario";

/** OpenCode's own server with the plugin that its config names, spoken to as its terminal does. */
export async function opencodeTalk(peers: any, env: any, host: any, opencode: any): Promise<any> {
    const { createOpencodeClient } = await import("@REPO@/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
    let sessionId: string | undefined;
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\nopencode stderr:\n${opencode.stderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    return {
        host,
        peer: peers.live,
        diagnostics,
        client,
        async open() {
            const { data } = await client.session.create({ query: { directory: env.workdir } });
            if (!data) throw new Error(`OpenCode began no session\n${diagnostics()}`);
            sessionId = data.id;
            return data.id as string;
        },
        async prompt(text: string) {
            const { error } = await client.session.prompt({
                path: { id: sessionId },
                body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
            });
            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${diagnostics()}`);
        },
        identity: (session: string) => ({ project_root: env.workdir, harness: "opencode", session }),
    };
}

