// oc-delete: the victim of the state @1@ is deleted through OpenCode's own API (the plugin sends the wire's delete).
import { liveOf } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

export default async function (ctx: any) {
    const session = ctx.sessions["@1@"].victim as string;
    const talk = ctx.talkA;
    const before = await liveOf(ctx, session);
    const deleted = await talk.client.session.delete({ path: { id: session }, query: { directory: talk.workdir } });
    await Bun.sleep(2500);
    return { session, liveBefore: before, ocDelete: JSON.stringify(deleted.data ?? deleted.error).slice(0, 160), liveAfter: await liveOf(ctx, session) };
}
