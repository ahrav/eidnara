// finish: for the victim of the state @1@, whose daemon was started again behind a kill: the stopped root is copied,
// the delete is sent again, and the root is copied once more.
import { wireDelete } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { liveOf } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";
import { observe3 } from "/data/tsw/tmp/h227.VVhLF8/lab/lib3.ts";

export default async function (ctx: any) {
    const tag = "@1@";
    const session = ctx.sessions[tag].victim as string;
    const out: Record<string, unknown> = { tag, session };
    out.liveAfterRestart = await liveOf(ctx, session);
    out.restarted = await observe3(ctx, `${tag}-restarted`);
    out.second = await wireDelete(ctx.host, ctx.talkA.identity(session), 30_000);
    out.liveAfterResend = await liveOf(ctx, session);
    out.resent = await observe3(ctx, `${tag}-resent`);
    return out;
}
