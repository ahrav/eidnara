// c04-new: behind the deletes, a new session of each harness in the same project.
import second from "/home/tsw/research/outside/lab/steps/s22-second.ts";

export default async function (ctx: any) {
    ctx.secondTag = "behind the deletes";
    const out: any = await second(ctx);
    out.ocList = await ctx.ocTalkA.client.session.list({ query: { directory: ctx.pa } }).then((r: any) => (r.data ?? []).map((s: any) => `${s.id} ${s.title}`));
    ctx.ocTalkA.use(ctx.ocSecond);
    out.ocListWords = await ctx.ocTalkA.command("eidnara-memory-mark", "list Quandtborg");
    out.ocStatus = await ctx.ocTalkA.command("eidnara-status", "");
    return out;
}
