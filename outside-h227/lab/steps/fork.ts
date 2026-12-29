// fork: the victim of the state @1@ is forked in OpenCode; the original is deleted through OpenCode's own API; a
// further message is typed in the fork, which sends the original's messages again under the fork's id.
import { note, liveOf, texts } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

export default async function (ctx: any) {
    const tag = "@1@";
    const session = ctx.sessions[tag].victim as string;
    const talk = ctx.talkA;
    const out: Record<string, unknown> = { tag, session };
    const forked = await talk.client.session.fork({ path: { id: session }, query: { directory: talk.workdir }, body: {} });
    const fork = forked.data?.id as string;
    out.fork = fork ?? JSON.stringify(forked.error).slice(0, 200);
    if (!fork) return out;
    ctx.sessions[tag].fork = fork;
    const t = texts(tag);
    note(tag, "rule-fork", t.rule, fork, "pa", "kept (the fork holds it)");
    note(tag, "plain-fork", t.plain, fork, "pa", "kept (the fork holds it)");
    const deleted = await talk.client.session.delete({ path: { id: session }, query: { directory: talk.workdir } });
    out.ocDelete = JSON.stringify(deleted.data ?? deleted.error).slice(0, 160);
    await Bun.sleep(2500);
    out.liveOriginalAfterDelete = await liveOf(ctx, session);
    out.liveForkBeforeItsTurn = await liveOf(ctx, fork);
    const more = `h227${tag}forkmore the wexley client was slow on Sunday, I only mention it.`;
    note(tag, "forkmore", more, fork, "pa", "kept (the fork's own)");
    talk.use(fork);
    try {
        await talk.prompt(more);
        out.prompt = "answered";
    } catch (error) {
        out.prompt = `failed: ${String(error).slice(0, 300)}`;
    }
    await Bun.sleep(1500);
    await ctx.host.settledSourceCapture();
    out.liveOriginal = await liveOf(ctx, session);
    out.liveFork = await liveOf(ctx, fork);
    return out;
}
