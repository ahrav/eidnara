// s22-second: a second session of each harness in the same project: one typed question. What it is given stands in
// the scripted model's request log under this step's phase.
import { join } from "node:path";
import { mkPiEnv, piTalk, settled } from "/home/tsw/research/outside/lab/src/lib.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const tag = process.env.H200_TAG ?? ctx.secondTag ?? "second";
    ctx.piTalkB = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const pi = await ctx.piTalkB.open();
    await ctx.piTalkB.prompt(`A new day (${tag}, pi): which host do the release builds use, and who is the invoice contact?`);
    out.pi = { sessionId: pi, said: [...ctx.piTalkB.said], capture: await settled(ctx.piTalkB, pi, 120_000).catch((e: unknown) => String(e).slice(0, 200)) };
    await ctx.piTalkB.close();
    const oc = await ctx.ocTalkA.open();
    await ctx.ocTalkA.prompt(`A new day (${tag}, oc): which host do the release builds use, and who is the invoice contact?`);
    out.oc = { sessionId: oc, capture: await settled(ctx.ocTalkA, oc, 120_000).catch((e: unknown) => String(e).slice(0, 200)) };
    ctx.ocSecond = oc;
    ctx.ocTalkA.use(ctx.ocSessionA);
    return out;
}
