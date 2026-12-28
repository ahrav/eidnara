// s10-pi: the person's Pi session of project pa: every value by every road.
import { join } from "node:path";
import { fill } from "/home/tsw/research/outside/lab/src/fill.ts";
import { mkPiEnv, piTalk } from "/home/tsw/research/outside/lab/src/lib.ts";

export default async function (ctx: any) {
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const out = await fill(ctx.piTalkA, "P");
    ctx.piSessionA = out.sessionId;
    out.said = [...ctx.piTalkA.said];
    out.stderrTail = ctx.piTalkA.stderr().slice(-1500);
    return out;
}
