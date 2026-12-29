// pi-delete: the wire's session.delete for the Pi session of the state @1@, on a route bound as the Pi plugin binds
// (harness "pi"). Pi's plugin sends no such request; this is a host's own call.
import { wireDelete } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { liveOf } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

export default async function (ctx: any) {
    const session = ctx.sessions["@1@"].victim as string;
    const identity = { project_root: ctx.pa, harness: "pi", session };
    const before = await liveOf(ctx, session);
    const deleted = await wireDelete(ctx.host, identity);
    return { session, liveBefore: before, deleted, liveAfter: await liveOf(ctx, session) };
}
