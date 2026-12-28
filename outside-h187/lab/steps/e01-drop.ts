// e01-drop: on an aged copy, an OpenCode server of the same data home and project: /eidnara-status, the ask of
// /eidnara-memory-mark drop-waiting, the line it names with --yes, and the status behind it.
import { join } from "node:path";
import { MODEL, mkOcEnv, startOpencode } from "@LAB@/lib.ts";

export default async function (ctx: any) {
    ctx.product.peers.live.captures = {
        filter(test: (capture: any) => boolean) {
            if (test({ quote: "h187waitpi" }) || test({ quote: "h187waitoc" })) throw new Error("h187: the scripted extractor gives no answer");
            return [];
        },
    } as any;
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc-1`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    const { createOpencodeClient } = await import("@REPO@/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    const client = createOpencodeClient({ baseUrl: ctx.opencode1.url }) as any;
    ctx.ocClient = client;
    const { data } = await client.session.create({ query: { directory: ctx.pa } });
    const ses = data.id as string;
    ctx.ocCommandSession = ses;
    const command = async (name: string, args: string) => {
        const { error, response } = await client.session.command({ path: { id: ses }, body: { command: name, arguments: args, model: `amazon-bedrock/${MODEL}` } });
        return `${response?.status} ${typeof error === "string" ? error : JSON.stringify(error)}`;
    };
    ctx.ocCommand = command;
    const out: Record<string, unknown> = { session: ses };
    out.statusBefore = await command("eidnara-status", "");
    out.dropAsk = await command("eidnara-memory-mark", "drop-waiting");
    const line = /\/eidnara-memory-mark (drop-waiting \S+ --yes)/.exec(String(out.dropAsk))?.[1];
    out.dropLine = line;
    if (line) out.drop = await command("eidnara-memory-mark", line);
    await Bun.sleep(1500);
    out.statusAfter = await command("eidnara-status", "");
    out.dropAgain = await command("eidnara-memory-mark", "drop-waiting");
    return out;
}
