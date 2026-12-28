// r10-remember: road M: in one session of each harness the person has the agent remember each value with its
// memory tool. What the tool answered, what the list shows, and a second session of each harness.
import { join } from "node:path";
import { kernelRows, mkOcEnv, mkPiEnv, opencodeTalk, piTalk, settled, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";
import { H200Peer } from "/home/tsw/research/outside/lab/src/peer.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const pi = await ctx.piTalkA.open();
    ctx.piSessionA = pi;
    for (const kind of plan.VALUES) await ctx.piTalkA.prompt(plan.rememberLine(kind, "P"));
    out.piCapture = await settled(ctx.piTalkA, pi, 120_000).catch((e: unknown) => String(e).slice(0, 200));
    out.piSaid = [...ctx.piTalkA.said];
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc-1`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    const oc = await ctx.ocTalkA.open();
    ctx.ocSessionA = oc;
    for (const kind of plan.VALUES) await ctx.ocTalkA.prompt(plan.rememberLine(kind, "O"));
    out.ocCapture = await settled(ctx.ocTalkA, oc, 120_000).catch((e: unknown) => String(e).slice(0, 200));
    const rows = await kernelRows(ctx.host, ctx.piTalkA.identity(pi));
    out.stored = rows.map((row: any) => `${row.object?.object_id} ${row.object?.source_kind} ${row.decision?.payload?.summary ?? ""}`.slice(0, 200)).filter((line: string) => line.startsWith("mem_"));
    out.piList = (await ctx.piTalkA.command("/eidnara-memory-mark list")).said.join("\n").slice(0, 1500);
    out.piListWords = (await ctx.piTalkA.command("/eidnara-memory-mark list Quandtborg")).said.join("\n").slice(0, 900);
    out.piStatus = (await ctx.piTalkA.command("/eidnara-status")).said.join("\n").split("\n").filter((line: string) => /Memor/i.test(line));
    await ctx.piTalkA.close();
    H200Peer.phase = "r10-later";
    ctx.piTalkB = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const second = await ctx.piTalkB.open();
    await ctx.piTalkB.prompt("A new day (pi): what do we use for the translation step and who is the invoice contact?");
    await settled(ctx.piTalkB, second, 60_000).catch(() => undefined);
    await ctx.piTalkB.close();
    const oc2 = await ctx.ocTalkA.open();
    await ctx.ocTalkA.prompt("A new day (oc): what do we use for the translation step and who is the invoice contact?");
    await settled(ctx.ocTalkA, oc2, 60_000).catch(() => undefined);
    ctx.ocSecond = oc2;
    return out;
}
