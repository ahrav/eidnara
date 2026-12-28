// c02-after-erase: behind the erases: the list again, one more typed turn in each session that is still open, and a
// new session of each harness. What the model is sent stands in the request log under this step's phase.
import { settled } from "/home/tsw/research/outside/lab/src/lib.ts";
import second from "/home/tsw/research/outside/lab/steps/s22-second.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const asks = ["list Quandtborg", "list jenkins", "list sk-H200madeUp", "list"];
    const pi: Record<string, unknown> = {};
    for (const ask of asks) pi[ask] = (await ctx.piTalkA.command(`/eidnara-memory-mark ${ask}`)).said;
    out.piList = pi;
    const oc: Record<string, unknown> = {};
    for (const ask of asks) oc[ask] = await ctx.ocTalkA.command("eidnara-memory-mark", ask);
    out.ocList = oc;
    await ctx.piTalkA.prompt("Thanks (open pi session, behind the erase). Is there anything left to do for the release?");
    await ctx.ocTalkA.prompt("Thanks (open oc session, behind the erase). Is there anything left to do for the release?");
    out.piOpenCapture = await settled(ctx.piTalkA, ctx.piSessionA, 120_000).catch((e: unknown) => String(e).slice(0, 200));
    out.ocOpenCapture = await settled(ctx.ocTalkA, ctx.ocSessionA, 120_000).catch((e: unknown) => String(e).slice(0, 200));
    out.piSaid = [...ctx.piTalkA.said].slice(-6);
    ctx.secondTag = "behind the erase";
    out.second = await second(ctx);
    return out;
}
