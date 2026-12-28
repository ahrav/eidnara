// m11-marks-oc: m10 from the other side: the three rules are typed in OpenCode and marked through OpenCode's
// command; then a new session of each harness types one question.
import { join } from "node:path";
import { kernelRows, mkOcEnv, mkPiEnv, opencodeTalk, piTalk, settled, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";
import { H200Peer } from "/home/tsw/research/outside/lab/src/peer.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc-1`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    const first = await ctx.ocTalkA.open();
    for (const kind of ["K5", "N", "H"] as const) await ctx.ocTalkA.prompt(plan.typedRule(kind, "O"));
    out.capture = await settled(ctx.ocTalkA, first, 120_000).catch((e: unknown) => String(e).slice(0, 200));
    const rows = await kernelRows(ctx.host, ctx.ocTalkA.identity(first));
    const id = (kind: plan.Value) => rows.find((row: any) => String(row.object?.object_id).startsWith("mem_") && String(row.decision?.payload?.summary).includes(plan.needle(kind, "O", 2)))?.object?.object_id as string;
    out.ids = { K5: id("K5"), N: id("N"), H: id("H") };
    out.staleAsk = await ctx.ocTalkA.command("eidnara-memory-mark", `mark_stale ${id("K5")}`);
    out.stale = await ctx.ocTalkA.command("eidnara-memory-mark", `mark_stale ${id("K5")} --yes`);
    out.reject = await ctx.ocTalkA.command("eidnara-memory-mark", `explicit_reject ${id("N")} --yes`);
    out.list = await ctx.ocTalkA.command("eidnara-memory-mark", "list");
    H200Peer.phase = "m11-later";
    const oc = await ctx.ocTalkA.open();
    await ctx.ocTalkA.prompt("A new day (oc, behind the marks): what is the plan for the translation step and the invoices?");
    out.ocLater = await settled(ctx.ocTalkA, oc, 60_000).catch((e: unknown) => String(e).slice(0, 200));
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    ctx.piTalkB = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const second = await ctx.piTalkB.open();
    await ctx.piTalkB.prompt("A new day (pi, behind the marks): what is the plan for the translation step and the invoices?");
    out.piLater = await settled(ctx.piTalkB, second, 60_000).catch((e: unknown) => String(e).slice(0, 200));
    await ctx.piTalkB.close();
    return out;
}
