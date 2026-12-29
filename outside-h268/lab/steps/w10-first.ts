// w10-first: day 1. The long Pi session P1 and the long OpenCode session O1 of project A: five rules each, the
// handbook file read, a note, a memory of the agent's tool, two corrections each.
import { join } from "node:path";
import { mkOcEnv, mkPiEnv, opencodeTalk, piTalk, startOpencode } from "/home/tsw/research/outside/h268/lab/src/lib.ts";
import { rowsOf, session } from "/home/tsw/research/outside/h268/lab/src/week.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.sessions = {};
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const p1: any = await session(ctx.piTalkA, "P1", "P");
    ctx.sessions.P1 = p1.sessionId;
    out.P1 = p1;
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    const o1: any = await session(ctx.ocTalkA, "O1", "O");
    ctx.sessions.O1 = o1.sessionId;
    out.O1 = o1;
    out.rows = (await rowsOf(ctx.ocTalkA, o1.sessionId)).length;
    out.piSaid = [...ctx.piTalkA.said].slice(-6);
    return out;
}
