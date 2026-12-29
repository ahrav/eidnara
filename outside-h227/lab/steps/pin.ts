// pin: the state @1@. A light victim session whose captures the current projection holds (its family keeps a source
// hold on them); the wire's session.delete; a copy; the operator's rebuild, which lets go of the hold; a copy right
// behind `current`; 45 s more (a maintenance pass of the daemon lies in them); a third copy.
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
    await Bun.sleep(6000);
    const copy = async (name: string) => {
        await ctx.host.pauseHost();
        copyRoot4(ctx, `${tag}-${name}`);
        await ctx.host.resumeHost();
    };
    out.deleted = await wireDelete(ctx.host, identity);
    await copy("deleted");
    await Bun.sleep(40_000);
    await copy("deleted-40s");
    out.rebuild = JSON.stringify(await ctx.host.contextRequest(identity, { method: "search.lifecycle.rebuild", session_id: session, project_root: ctx.pa })).slice(0, 160);
    const status = (await waitForSearchCaughtUp(ctx.host, ctx.pa, session, 240_000)) as any;
    out.attempt = `${status.record?.attempt_id} ${status.record?.cause}`;
    await copy("rebuilt");
    await Bun.sleep(45_000);
    await copy("rebuilt-45s");
    return out;
}
