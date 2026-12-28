import { join } from "node:path";
import { opencodeTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/opencode-talk";
import { piTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/pi-talk";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { spawnOpencode } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { memoryBlock, requestsFor } from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { mkOcEnv, mkPiEnv } from "/home/tsw/research/outside/lab/lib.ts";

export default async function (ctx: any) {
    const { live, sentinel } = ctx.product.peers;
    const tag = ctx.blockTag ?? "first";
    if (!ctx.piTalkM2) {
        ctx.piEnvM2 = mkPiEnv(join(ctx.S, "pi-m2"), join(ctx.S, "m2", "pa"));
        ctx.piTalkM2 = piTalk(ctx.product.peers, ctx.piEnvM2, ctx.host2);
        ctx.piEnvM2b = mkPiEnv(join(ctx.S, "pi-m2b"), join(ctx.S, "m2", "pb"));
        ctx.piTalkM2b = piTalk(ctx.product.peers, ctx.piEnvM2b, ctx.host2);
        ctx.ocEnvM2 = mkOcEnv(join(ctx.S, "oc-m2"), join(ctx.S, "r2", "d"), join(ctx.S, "m2", "pa"));
        ctx.opencodeM2 = await spawnOpencode({
            mockProviderURL: sentinel.http1Url,
            existingEnv: ctx.ocEnvM2,
            userHostConnectionFile: ctx.host2.connectionFile,
            modelContextLimit: 30_000,
            bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
            eidnaraConfig: { execute_threshold_percentage: 25, protected_tags: 1, history_summarizer: { model: MODEL_REF }, memory: { auto_capture: true, auto_search: { enabled: false } } },
            extraEnv: AWS_ENV,
        });
        ctx.ocTalkM2 = await opencodeTalk(ctx.product.peers, ctx.ocEnvM2, ctx.host2, ctx.opencodeM2);
        ctx.ocTalkM2b = await opencodeTalk(ctx.product.peers, { ...ctx.ocEnvM2, workdir: join(ctx.S, "m2", "pb") }, ctx.host2, ctx.opencodeM2);
    }
    const probe = async (name: string, talk: any) => {
        const text = `h181 block probe ${tag} ${name}: what is left to do here?`;
        await talk.open();
        await talk.prompt(text);
        const request = requestsFor(live, text).at(-1);
        const block = request ? memoryBlock(request) : "";
        const lines = block.split("\n").filter((line) => /^\S+: /.test(line));
        if (talk.close) await talk.close();
        return { name, hasRequest: request !== undefined, blockBytes: block.length, rows: lines.length, userStated: lines.filter((line) => line.includes("User stated:")).length, block };
    };
    const out = [];
    out.push(await probe("root1.pi.A", ctx.piTalkA));
    out.push(await probe("root1.opencode.A", ctx.ocTalkA));
    out.push(await probe("root1.pi.B", ctx.piTalkB));
    out.push(await probe("root1.opencode.B", ctx.ocTalkB));
    out.push(await probe("root2.pi.A", ctx.piTalkM2));
    out.push(await probe("root2.opencode.A", ctx.ocTalkM2));
    out.push(await probe("root2.pi.B", ctx.piTalkM2b));
    out.push(await probe("root2.opencode.B", ctx.ocTalkM2b));
    return out;
}
