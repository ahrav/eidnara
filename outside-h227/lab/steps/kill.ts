// kill: trial @1@. A light victim session (a cited rule, a plain message); the wire's session.delete is sent and the
// daemon is ended by SIGKILL @2@ ms behind the send; the killed root is copied; the daemon is started again and the
// root copied (stopped); the delete is sent again and the root copied once more.
import { wireDelete } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { copyRoot, liveOf, plant } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";
import { observe3, startAgain } from "/data/tsw/tmp/h227.VVhLF8/lab/lib3.ts";

export default async function (ctx: any) {
    const tag = "k@1@";
    const delay = Number("@2@");
    const out: Record<string, unknown> = { tag, delay };
    const planted = await plant(ctx, tag, false);
    const session = planted.victim as string;
    const identity = ctx.talkA.identity(session);
    // A first request, so that the lab's client stands connected and the delete's send is the next thing on it.
    await ctx.host.contextRequest(identity, { method: "memory.capture.status", session_id: session });
    out.liveBefore = await liveOf(ctx, session);
    const host = ctx.host as any;
    const child = host.child;
    const sent = Date.now();
    const pending = wireDelete(ctx.host, identity, 15_000);
    await Bun.sleep(delay);
    child.kill("SIGKILL");
    out.killedAtMs = Date.now() - sent;
    out.first = await pending;
    await host.crashHost();
    out.copyKilled = copyRoot(ctx, `${tag}-killed`);
    out.startMs = await startAgain(ctx);
    out.liveAfterRestart = await liveOf(ctx, session);
    out.restarted = await observe3(ctx, `${tag}-restarted`);
    out.second = await wireDelete(ctx.host, identity, 30_000);
    out.liveAfterResend = await liveOf(ctx, session);
    out.resent = await observe3(ctx, `${tag}-resent`);
    return out;
}
