// race: trial @1@. A light victim session; a further message is typed and, @2@ ms behind its send, the session is
// deleted through OpenCode's own API while the turn is at work (the plugin then sends the wire's session.delete).
import { note, plant, liveOf } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

export default async function (ctx: any) {
    const tag = "x@1@";
    const offset = Number("@2@");
    const out: Record<string, unknown> = { tag, offset };
    const planted = await plant(ctx, tag, false);
    const session = planted.victim as string;
    const text = `h227${tag}race the quimby worker was slow on Sunday, I only mention it.`;
    note(tag, "race", text, session, "pa", "gone");
    const talk = ctx.talkA;
    talk.use(session);
    out.liveBefore = await liveOf(ctx, session);
    const started = Date.now();
    const prompting = talk.prompt(text).then(
        () => ({ prompt: "answered", ms: Date.now() - started }),
        (error: unknown) => ({ prompt: `failed: ${String(error).slice(0, 160)}`, ms: Date.now() - started }),
    );
    await Bun.sleep(offset);
    const deleted = await talk.client.session.delete({ path: { id: session }, query: { directory: talk.workdir } });
    out.deleteAtMs = Date.now() - started;
    out.ocDelete = JSON.stringify(deleted.data ?? deleted.error).slice(0, 160);
    out.prompt = await prompting;
    await Bun.sleep(2500);
    await ctx.host.settledSourceCapture().catch((error: unknown) => (out.settle = String(error)));
    out.liveAfter = await liveOf(ctx, session);
    return out;
}
