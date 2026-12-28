// m10-marks: the two cures a person finds inside the harness, against what later sessions are sent. One Pi session
// types the three rules of road B that the redaction leaves whole (K5, N, H); K5's rule is marked stale (the act
// the list names), N's is rejected (the README's explicit_reject), H's is left. Then a new session of each harness
// types one question. The request log under this step's phase shows what each was sent.
import { join } from "node:path";
import { kernelRows, mkOcEnv, mkPiEnv, opencodeTalk, piTalk, settled, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";
import { H200Peer } from "/home/tsw/research/outside/lab/src/peer.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const first = await ctx.piTalkA.open();
    for (const kind of ["K5", "N", "H"] as const) await ctx.piTalkA.prompt(plan.typedRule(kind, "P"));
    out.capture = await settled(ctx.piTalkA, first, 120_000).catch((e: unknown) => String(e).slice(0, 200));
    const rows = await kernelRows(ctx.host, ctx.piTalkA.identity(first));
    const id = (kind: plan.Value) => rows.map((row: any) => row).find((row: any) => String(row.object?.object_id).startsWith("mem_") && String(row.decision?.payload?.summary).includes(plan.needle(kind, "P", 2)))?.object?.object_id as string;
    out.ids = { K5: id("K5"), N: id("N"), H: id("H") };
    out.stale = (await ctx.piTalkA.command(`/eidnara-memory-mark mark_stale ${id("K5")} --yes`)).said;
    out.reject = (await ctx.piTalkA.command(`/eidnara-memory-mark explicit_reject ${id("N")} --yes`)).said;
    out.list = (await ctx.piTalkA.command("/eidnara-memory-mark list")).said.join("\n").slice(0, 900);
    await ctx.piTalkA.close();
    H200Peer.phase = "m10-later";
    ctx.piTalkB = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const second = await ctx.piTalkB.open();
    await ctx.piTalkB.prompt("A new day (pi, behind the marks): what is the plan for the translation step and the invoices?");
    out.piLater = await settled(ctx.piTalkB, second, 60_000).catch((e: unknown) => String(e).slice(0, 200));
    await ctx.piTalkB.close();
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc-1`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    const oc = await ctx.ocTalkA.open();
    await ctx.ocTalkA.prompt("A new day (oc, behind the marks): what is the plan for the translation step and the invoices?");
    out.ocLater = await settled(ctx.ocTalkA, oc, 60_000).catch((e: unknown) => String(e).slice(0, 200));
    return out;
}
