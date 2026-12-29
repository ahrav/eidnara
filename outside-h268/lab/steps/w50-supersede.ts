// w50-supersede: day 4. Five supersessions by the README's road: in a new session of each harness the old rule is
// marked stale by its object id and a newer rule of the same subject is stated.
import { piTalk } from "/home/tsw/research/outside/h268/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/h268/lab/src/plan.ts";
import { memories, ruleId, settle } from "/home/tsw/research/outside/h268/lab/src/week.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const all = await memories(ctx.host, ctx.pa);
    out.memoriesBefore = all.length;
    const marks: Record<string, unknown> = {};
    out.marks = marks;
    const talk = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const pi = await talk.open();
    ctx.sessions.P4 = pi;
    for (const rule of [3, 8, 13]) {
        const id = ruleId(all, plan.valueOf(rule));
        marks[rule] = { id, said: (await talk.command(`/eidnara-memory-mark mark_stale ${id} --yes`)).said };
        await talk.prompt(plan.newerLine(rule));
    }
    out.piCapture = await settle(talk, pi, 180_000);
    await talk.close();
    const oc = await ctx.ocTalkA.open();
    ctx.sessions.O4 = oc;
    for (const rule of [18, 23]) {
        const id = ruleId(all, plan.valueOf(rule));
        marks[rule] = { id, said: await ctx.ocTalkA.command("eidnara-memory-mark", `mark_stale ${id} --yes`) };
        await ctx.ocTalkA.prompt(plan.newerLine(rule));
    }
    out.ocCapture = await settle(ctx.ocTalkA, oc, 180_000);
    ctx.ocTalkA.use(ctx.sessions.O1);
    out.memoriesAfter = (await memories(ctx.host, ctx.pa)).length;
    return out;
}
