// 03-typed: typed rules through Pi and OpenCode sessions, two projects, with typed corrections.
import { join } from "node:path";
import { mkOcEnv, mkPiEnv, piTalk, setCaptures, startOpencode, typeAll } from "@LAB@/lib.ts";
import { opencodeTalk } from "@LAB@/oc.ts";
import * as plan from "@LAB@/plan.ts";

const SESSIONS = Number(process.env.H184_SESSIONS ?? 4);
const PER = Number(process.env.H184_PER ?? 25);
const SECOND = Number(process.env.H184_SECOND ?? 30);

export default async function (ctx: any) {
    const root = process.env.H184_ROOT as string;
    const out: Record<string, unknown> = {};
    const piA = plan.rules("pia", SESSIONS * PER);
    const piB = plan.rules("pib", SECOND);
    const ocA = plan.rules("oca", SESSIONS * PER);
    const ocB = plan.rules("ocb", SECOND);
    const fix = (tag: string) => [1, 6, 11, 16, 21, 26, 31, 36, 41, 46, 51, 56].map((n) => plan.correction(tag, n));
    const piFix = fix("pia");
    const ocFix = fix("oca");
    ctx.captures = [...(ctx.captures ?? []), ...[...piA, ...piB, ...ocA, ...ocB, ...piFix, ...ocFix].map((line) => line.capture)];
    setCaptures(ctx, ctx.captures);

    for (let at = 0; at < SESSIONS; at += 1)
        out[`piA${at}`] = await typeAll(ctx.piTalkA, plan.texts(piA.slice(at * PER, (at + 1) * PER)));
    out.piFix = await typeAll(ctx.piTalkA, plan.texts(piFix));
    await ctx.piTalkA.close();
    ctx.piEnvB = mkPiEnv(join(ctx.S, `${root}-pi-b`), join(ctx.S, "pb"));
    ctx.piTalkB = piTalk(ctx.product.peers, ctx.piEnvB, ctx.host);
    out.piB = await typeAll(ctx.piTalkB, plan.texts(piB));
    await ctx.piTalkB.close();

    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${root}-oc-1`), ctx.dataDir, join(ctx.S, "pa"));
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    for (let at = 0; at < SESSIONS; at += 1)
        out[`ocA${at}`] = await typeAll(ctx.ocTalkA, plan.texts(ocA.slice(at * PER, (at + 1) * PER)));
    out.ocFix = await typeAll(ctx.ocTalkA, plan.texts(ocFix));
    ctx.ocTalkB = await opencodeTalk(ctx.product.peers, { ...ctx.ocEnvA, workdir: join(ctx.S, "pb") }, ctx.host, ctx.opencode1);
    out.ocB = await typeAll(ctx.ocTalkB, plan.texts(ocB));
    return out;
}
