// l10-log: road L: in a new session of each harness the person pastes a log of about 20 KiB in one typed message.
import { join } from "node:path";
import { mkOcEnv, mkPiEnv, opencodeTalk, piTalk, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    await ctx.piTalkB?.close();
    ctx.piEnvA ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    ctx.piTalkL = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const pi = await ctx.piTalkL.open();
    await ctx.piTalkL.prompt(plan.pastedLog("P"));
    await ctx.piTalkL.prompt("Thanks, that is all for the log (pi).");
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc-1`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    const oc = await ctx.ocTalkA.open();
    await ctx.ocTalkA.prompt(plan.pastedLog("O"));
    await ctx.ocTalkA.prompt("Thanks, that is all for the log (oc).");
    await Bun.sleep(8000);
    const status = (talk: any, id: string) => ctx.host.contextRequest(talk.identity(id), { method: "memory.capture.status", session_id: id });
    out.pi = { sessionId: pi, capture: await status(ctx.piTalkL, pi), said: [...ctx.piTalkL.said] };
    out.oc = { sessionId: oc, capture: await status(ctx.ocTalkA, oc) };
    ctx.piSessionA = pi;
    ctx.ocSessionA = oc;
    return out;
}
