// s20-fold: the person works on in the two long sessions until Eidnara folds each.
import { foldOne } from "/home/tsw/research/outside/lab/src/day.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    out.pi = await foldOne(ctx, ctx.piTalkA, ctx.piSessionA, "pi");
    out.piSaid = [...ctx.piTalkA.said].slice(-8);
    out.oc = await foldOne(ctx, ctx.ocTalkA, ctx.ocSessionA, "oc");
    return out;
}
