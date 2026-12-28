// 02-smoke: two typed rules through one Pi session, read back through kernel.read.
import { join } from "node:path";
import { kernelRows, mkPiEnv, piTalk, setCaptures, typeAll } from "@LAB@/lib.ts";
import * as plan from "@LAB@/plan.ts";

export default async function (ctx: any) {
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${process.env.H184_ROOT}-pi-a`), join(ctx.S, "pa"));
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const lines = plan.rules("smk", 2);
    ctx.captures = lines.map((line) => line.capture);
    setCaptures(ctx, ctx.captures);
    const done = await typeAll(ctx.piTalkA, plan.texts(lines));
    const rows = await kernelRows(ctx.host, ctx.piTalkA.identity(done.sessionId));
    await ctx.piTalkA.close();
    return { done, rows: rows.length, first: JSON.stringify(rows[0]).slice(0, 1500) };
}
