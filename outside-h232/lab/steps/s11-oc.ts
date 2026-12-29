// s11-oc: the person's long OpenCode session of the project: the sentence, the file read, the note, the memory, the correction.
import { join } from "node:path";
import { day } from "/home/tsw/research/outside/lab/src/day.ts";
import { mkOcEnv, opencodeTalk, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";

export default async function (ctx: any) {
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    const out = await day(ctx.ocTalkA, "O");
    ctx.ocSessionA = out.sessionId;
    out.stderrTail = ctx.ocTalkA.stderr().slice(-1500);
    return out;
}
