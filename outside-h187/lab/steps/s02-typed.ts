// s02-typed: typed rules through one Pi and one OpenCode session of project pa (kinds 1 and 7: rules, and rules to be marked stale).
import { join } from "node:path";
import { mkOcEnv, mkPiEnv, piTalk, setCaptures, startOpencode, typeAll } from "@LAB@/lib.ts";
import { opencodeTalk } from "@LAB@/oc.ts";
import * as plan from "@LAB@/plan.ts";

export default async function (ctx: any) {
    const root = ctx.root as string;
    const out: Record<string, unknown> = {};
    const lines = [
        ...plan.rules("h187rulepi", 4),
        ...plan.rules("h187stalepi", 2),
        ...plan.rules("h187ruleoc", 4),
        ...plan.rules("h187staleoc", 2),
    ];
    ctx.captures = [...(ctx.captures ?? []), ...lines.map((line) => line.capture)];
    setCaptures(ctx, ctx.captures);
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${root}-pi-a`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    out.pi = await typeAll(ctx.piTalkA, plan.texts([...plan.rules("h187rulepi", 4), ...plan.rules("h187stalepi", 2)]));
    await ctx.piTalkA.close();
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${root}-oc-1`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    out.oc = await typeAll(ctx.ocTalkA, plan.texts([...plan.rules("h187ruleoc", 4), ...plan.rules("h187staleoc", 2)]));
    return out;
}
