import { join } from "node:path";
import { piTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/pi-talk";
import { kernelRows, mkPiEnv, typeAll } from "/home/tsw/research/outside/lab/lib.ts";

export default async function (ctx: any) {
    const env = mkPiEnv(join(ctx.S, "pi-a"), join(ctx.S, "pa"));
    ctx.piEnvA = env;
    const talk = piTalk(ctx.product.peers, env, ctx.host1);
    ctx.piTalkA = talk;
    ctx.product.peers.live.captures = [
        { category: "PROJECT_RULES", quote: "Name every scratch table with the prefix qzv_." },
        { category: "CONFIG_VALUES", quote: "The staging broker listens on port 7001." },
    ];
    const done = await typeAll(talk, [
        "Name every scratch table with the prefix qzv_.",
        "The staging broker listens on port 7001.",
    ]);
    const rows = await kernelRows(ctx.host1, talk.identity(done.sessionId));
    await talk.close();
    return { done, rows };
}
