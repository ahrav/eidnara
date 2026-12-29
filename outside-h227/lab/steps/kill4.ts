// kill4: trial @1@ beside a current search projection. A light victim session whose captures the projection has
// taken up; the wire's session.delete is sent and the daemon is ended by SIGKILL @2@ ms behind the send; the killed
// root is copied with its search directories; the daemon is started again and the root copied (stopped); the delete
// is sent again, the projection is waited on, and the root is copied once more (the process stopped by SIGSTOP).
import { wireDelete } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { liveOf, plant } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";
import { startAgain } from "/data/tsw/tmp/h227.VVhLF8/lab/lib3.ts";
import { copyRoot4, observe4 } from "/data/tsw/tmp/h227.VVhLF8/lab/lib4.ts";
import { waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

export default async function (ctx: any) {
    const tag = "kk@1@";
    const delay = Number("@2@");
    const out: Record<string, unknown> = { tag, delay };
    const planted = await plant(ctx, tag, false);
    const session = planted.victim as string;
    const identity = ctx.talkA.identity(session);
    await waitForSearchCaughtUp(ctx.host, ctx.pa, session, 240_000);
    await Bun.sleep(5500);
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
    out.copyKilled = copyRoot4(ctx, `${tag}-killed`);
    out.startMs = await startAgain(ctx);
    out.liveAfterRestart = await liveOf(ctx, session);
    out.restarted = await observe4(ctx, `${tag}-restarted`);
    out.second = await wireDelete(ctx.host, identity, 30_000);
    out.liveAfterResend = await liveOf(ctx, session);
    const status = (await waitForSearchCaughtUp(ctx.host, ctx.pa, session, 240_000)) as any;
    out.attempt = `${status.record?.attempt_id} ${status.record?.cause}`;
    await ctx.host.pauseHost();
    out.copyResent = copyRoot4(ctx, `${tag}-resent`);
    await ctx.host.resumeHost();
    return out;
}
