// w01-unread-oc: OpenCode with no summarizer model named (a fresh install until `eidnara setup` is answered): one
// server with the plugin, a session of the project in which ctx.ocTexts (or two rules) are typed, then /eidnara-status.
import { join } from "node:path";
import { AWS_ENV, CREDENTIALS, MODEL, mkOcEnv, spawnOpencode } from "@LAB@/lib.ts";

export async function unreadOc(ctx: any, texts: string[]): Promise<Record<string, unknown>> {
    const { live, sentinel } = ctx.product.peers;
    if (!ctx.opencodeU) {
        ctx.ocEnvU = mkOcEnv(join(ctx.S, `${ctx.root}-oc-u`), ctx.dataDir, ctx.pa);
        ctx.opencodeU = await spawnOpencode({
            mockProviderURL: sentinel.http1Url,
            existingEnv: ctx.ocEnvU,
            userHostConnectionFile: ctx.host.connectionFile,
            modelContextLimit: 30_000,
            bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
            eidnaraConfig: { execute_threshold_percentage: 25, protected_tags: 1, memory: { auto_capture: true, auto_search: { enabled: false } } },
            extraEnv: AWS_ENV,
        } as any);
        const { createOpencodeClient } = await import("@REPO@/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
        ctx.ocClientU = createOpencodeClient({ baseUrl: ctx.opencodeU.url }) as any;
    }
    const client = ctx.ocClientU;
    const { data } = await client.session.create({ query: { directory: ctx.pa } });
    const ses = data.id as string;
    for (const text of texts) {
        const { error } = await client.session.prompt({ path: { id: ses }, body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] } });
        if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}`);
        await Bun.sleep(5000);
    }
    const { error, response } = await client.session.command({ path: { id: ses }, body: { command: "eidnara-status", arguments: "", model: `amazon-bedrock/${MODEL}` } });
    const status = `${response?.status} ${typeof error === "string" ? error : JSON.stringify(error)}`;
    return { session: ses, at: new Date().toISOString(), memory: status.split("\n").filter((line) => line.startsWith("**Memory")).join("\n"), statusHead: status.slice(0, 300) };
}

export default async function (ctx: any) {
    return unreadOc(ctx, ["Name every scratch file of the zorv relay with the prefix h187unreadoc000_.", "The brindle console listens on port 7001 under the name h187unreadoc001."]);
}
