// w60-projectb: day 5. Project B: one Pi session types three rules of its own.
import { join } from "node:path";
import { mkPiEnv, piTalk } from "/home/tsw/research/outside/h268/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/h268/lab/src/plan.ts";
import { memories, settle } from "/home/tsw/research/outside/h268/lab/src/week.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.piEnvB = mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pb);
    const talk = piTalk(ctx.product.peers, ctx.piEnvB, ctx.host);
    const pi = await talk.open();
    ctx.sessions.PB1 = pi;
    for (let i = 0; i < plan.B_NAMES.length; i += 1) await talk.prompt(plan.bRuleLine(i));
    out.capture = await settle(talk, pi, 180_000);
    await talk.close();
    out.memoriesB = (await memories(ctx.host, ctx.pb)).map((memory) => `${memory.id} ${memory.summary.slice(0, 90)}`);
    return out;
}
