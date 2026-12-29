// w40-review: each long session types one more sentence that narrows one of its rules; then the Pi session ends and
// the session review reads the sessions (the fixture's review-drain control: the passes a harness's end starts).
import * as plan from "/home/tsw/research/outside/h268/lab/src/plan.ts";
import { settle } from "/home/tsw/research/outside/h268/lab/src/week.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    await ctx.piTalkA.prompt(plan.narrowingLine("P"));
    await ctx.ocTalkA.prompt(plan.narrowingLine("O"));
    out.piCapture = await settle(ctx.piTalkA, ctx.sessions.P1, 120_000);
    out.ocCapture = await settle(ctx.ocTalkA, ctx.sessions.O1, 120_000);
    await ctx.piTalkA.close();
    const started = Date.now();
    try {
        out.reviewDrain = await ctx.host.reviewDrain(420_000);
    } catch (error) {
        out.reviewDrain = `failed: ${String(error).slice(0, 600)}`;
    }
    out.reviewMs = Date.now() - started;
    out.hostLogTail = ctx.host.hostLog().slice(-1500);
    return out;
}
