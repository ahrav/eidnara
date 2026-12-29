// cleanup-check: the state @1@ on the third prototype's fixture. A light victim session whose captures the current
// projection holds; the wire's session.delete; copies of the running root 10 s, 30 s and 60 s behind it.
import { wireDelete } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { plant } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";
import { copyRoot4 } from "/data/tsw/tmp/h227.VVhLF8/lab/lib4.ts";
import { waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

export default async function (ctx: any) {
    const tag = "@1@";
    const out: Record<string, unknown> = { tag };
    const planted = await plant(ctx, tag, false);
    const session = planted.victim as string;
    const identity = ctx.talkA.identity(session);
    await waitForSearchCaughtUp(ctx.host, ctx.pa, session, 240_000);
    await Bun.sleep(12_000);
    const copy = async (name: string) => {
        await ctx.host.pauseHost();
        copyRoot4(ctx, `${tag}-${name}`);
        await ctx.host.resumeHost();
    };
    await copy("taken");
    out.deleted = await wireDelete(ctx.host, identity);
    await Bun.sleep(10_000);
    await copy("10s");
    await Bun.sleep(20_000);
    await copy("30s");
    await Bun.sleep(30_000);
    await copy("60s");
    return out;
}
