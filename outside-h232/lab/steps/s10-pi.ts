// s10-pi: the person's long Pi session of the project: the sentence, the file read, the note, the memory, the correction.
import { join } from "node:path";
import { day } from "/home/tsw/research/outside/lab/src/day.ts";
import { mkPiEnv, piTalk } from "/home/tsw/research/outside/lab/src/lib.ts";

export default async function (ctx: any) {
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const out = await day(ctx.piTalkA, "P");
    ctx.piSessionA = out.sessionId;
    out.said = [...ctx.piTalkA.said];
    out.stderrTail = ctx.piTalkA.stderr().slice(-1500);
    return out;
}
