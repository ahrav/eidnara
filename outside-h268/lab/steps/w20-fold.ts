// w20-fold: the person works on in the two long sessions until Eidnara folds each.
import { foldOne } from "/home/tsw/research/outside/h268/lab/src/week.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    out.pi = await foldOne(ctx, ctx.piTalkA, ctx.sessions.P1, "pi");
    out.oc = await foldOne(ctx, ctx.ocTalkA, ctx.sessions.O1, "oc");
    return out;
}
