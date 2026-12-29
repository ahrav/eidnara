// rebuild-race: trial @1@. A light victim session whose captures the current projection holds; the operator's rebuild
// is recorded (search.lifecycle.rebuild) and, @2@ ms behind it, the wire's session.delete is sent; then the lifecycle
// is waited on until the projection is current and at the Kernel's tip.
import { wireDelete } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { liveOf, plant } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";
import { searchLifecycleStatus, waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

export default async function (ctx: any) {
    const tag = "z@1@";
    const offset = Number("@2@");
    const out: Record<string, unknown> = { tag, offset };
    const planted = await plant(ctx, tag, false);
    const session = planted.victim as string;
    const identity = ctx.talkA.identity(session);
    await waitForSearchCaughtUp(ctx.host, ctx.pa, session, 240_000);
    await Bun.sleep(5500);
    const started = Date.now();
    const rebuilding = ctx.host.contextRequest(identity, { method: "search.lifecycle.rebuild", session_id: session, project_root: ctx.pa });
    await Bun.sleep(offset);
    const statusAtDelete = (await searchLifecycleStatus(ctx.host.connectionFile, ctx.pa, session)) as any;
    out.stateAtDelete = `${statusAtDelete?.record?.state}/${statusAtDelete?.record?.transition ?? ""}/${statusAtDelete?.record?.attempt_id}`;
    out.deleted = await wireDelete(ctx.host, identity);
    out.deleteAtMs = Date.now() - started;
    out.rebuild = JSON.stringify(await rebuilding).slice(0, 200);
    const status = await waitForSearchCaughtUp(ctx.host, ctx.pa, session, 240_000);
    out.caughtUpMs = Date.now() - started;
    out.attempt = (status as any).record?.attempt_id;
    out.live = await liveOf(ctx, session);
    return out;
}
