// s30-review: each long session types one more sentence that narrows its rule; then the sessions end and the
// session review reads them (the fixture's review-drain control: the passes a harness's end starts).
import { rowsOf, settle } from "/home/tsw/research/outside/lab/src/day.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    await ctx.piTalkA.prompt(plan.narrowing("P"));
    await ctx.ocTalkA.prompt(plan.narrowing("O"));
    out.piCapture = await settle(ctx.piTalkA, ctx.piSessionA, 120_000);
    out.ocCapture = await settle(ctx.ocTalkA, ctx.ocSessionA, 120_000);
    await ctx.piTalkA.close();
    const started = Date.now();
    try {
        out.reviewDrain = await ctx.host.reviewDrain(420_000);
    } catch (error) {
        out.reviewDrain = `failed: ${String(error).slice(0, 600)}`;
    }
    out.reviewMs = Date.now() - started;
    out.rows = await rowsOf(ctx.ocTalkA, ctx.ocSessionA);
    out.hostLogTail = ctx.host.hostLog().slice(-2500);
    return out;
}
