// wire-delete: the wire's session.delete for the victim of the state @1@, with the plugin's body; the answer and its time.
import { wireDelete } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { liveOf } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

export default async function (ctx: any) {
    const session = ctx.sessions["@1@"].victim;
    const before = await liveOf(ctx, session);
    const deleted = await wireDelete(ctx.host, ctx.talkA.identity(session));
    return { session, liveDescriptorsBefore: before, deleted, liveDescriptorsAfter: await liveOf(ctx, session) };
}
