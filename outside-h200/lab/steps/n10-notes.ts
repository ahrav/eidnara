// n10-notes: roads F and G: in one session of each harness the person has the agent write itself a note with each
// value and put each value on its to-do list. Then a second session of each asks for both.
import { join } from "node:path";
import { mkOcEnv, mkPiEnv, opencodeTalk, piTalk, settled, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";
import { resetTodos } from "/home/tsw/research/outside/lab/src/peer.ts";

async function one(talk: any, harness: plan.Harness): Promise<Record<string, unknown>> {
    resetTodos();
    const sessionId = await talk.open();
    for (const kind of plan.VALUES) await talk.prompt(plan.noteLine(kind, harness));
    for (const kind of plan.VALUES) await talk.prompt(plan.todoLine(kind, harness));
    const capture = await settled(talk, sessionId, 120_000).catch((e: unknown) => String(e).slice(0, 200));
    return { sessionId, capture };
}

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    out.pi = await one(ctx.piTalkA, "P");
    ctx.piSessionA = (out.pi as any).sessionId;
    out.piSaid = [...ctx.piTalkA.said];
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc-1`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    out.oc = await one(ctx.ocTalkA, "O");
    ctx.ocSessionA = (out.oc as any).sessionId;
    return out;
}
