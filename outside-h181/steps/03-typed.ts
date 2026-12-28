import { join } from "node:path";
import { opencodeTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/opencode-talk";
import { piTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/pi-talk";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { spawnOpencode } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { mkOcEnv, mkPiEnv, typeAll } from "/home/tsw/research/outside/lab/lib.ts";
import * as plan from "/home/tsw/research/outside/lab/plan.ts";

export default async function (ctx: any) {
    const { live, sentinel } = ctx.product.peers;
    live.captures = [
        { category: "PROJECT_RULES", quote: "Name every scratch table with the prefix qzv_." },
        { category: "CONFIG_VALUES", quote: "The staging broker listens on port 7001." },
        ...plan.ALL.map((line) => line.capture),
    ];
    const out: Record<string, unknown> = {};
    const texts = (lines: plan.Line[]) => lines.map((line) => line.typed);

    out.piA1 = await typeAll(ctx.piTalkA, texts(plan.PI_A));
    out.piA2 = await typeAll(ctx.piTalkA, texts(plan.PI_A_CORRECTIONS));
    await ctx.piTalkA.close();

    ctx.piEnvB = mkPiEnv(join(ctx.S, "pi-b"), join(ctx.S, "pb"));
    ctx.piTalkB = piTalk(ctx.product.peers, ctx.piEnvB, ctx.host1);
    out.piB = await typeAll(ctx.piTalkB, texts(plan.PI_B));
    await ctx.piTalkB.close();

    ctx.ocEnvA = mkOcEnv(join(ctx.S, "oc-1"), join(ctx.S, "r1", "d"), join(ctx.S, "pa"));
    ctx.opencode1 = await spawnOpencode({
        mockProviderURL: sentinel.http1Url,
        existingEnv: ctx.ocEnvA,
        userHostConnectionFile: ctx.host1.connectionFile,
        modelContextLimit: 30_000,
        bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
        eidnaraConfig: {
            execute_threshold_percentage: 25,
            protected_tags: 1,
            history_summarizer: { model: MODEL_REF },
            memory: { auto_capture: true, auto_search: { enabled: false } },
        },
        extraEnv: AWS_ENV,
    });
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host1, ctx.opencode1);
    out.ocA1 = await typeAll(ctx.ocTalkA, texts(plan.OC_A));
    out.ocA2 = await typeAll(ctx.ocTalkA, texts(plan.OC_A_CORRECTIONS));
    ctx.ocTalkB = await opencodeTalk(ctx.product.peers, { ...ctx.ocEnvA, workdir: join(ctx.S, "pb") }, ctx.host1, ctx.opencode1);
    out.ocB = await typeAll(ctx.ocTalkB, texts(plan.OC_B));
    return out;
}
