// s11-oc: the person's OpenCode session of project pa: every value by every road.
import { join } from "node:path";
import { fill } from "/home/tsw/research/outside/lab/src/fill.ts";
import { mkOcEnv, opencodeTalk, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";

export default async function (ctx: any) {
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc-1`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    const out = await fill(ctx.ocTalkA, "O");
    ctx.ocSessionA = out.sessionId;
    out.stderrTail = ctx.ocTalkA.stderr().slice(-1500);
    return out;
}
