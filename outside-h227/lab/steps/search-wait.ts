// search-wait: waits until the search projection is current, admitted and at the Kernel's tip, asked over a route of
// the victim of the state @1@, and returns the lifecycle's status.
import { searchLifecycleStatus, waitForSearchAdmitted, waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

export default async function (ctx: any) {
    const session = ctx.sessions["@1@"].victim as string;
    const started = Date.now();
    const mode = "@2@";
    if (mode === "status") return { status: await searchLifecycleStatus(ctx.host.connectionFile, ctx.pa, session) };
    await waitForSearchAdmitted(ctx.host, ctx.pa, session, 240_000);
    const admittedMs = Date.now() - started;
    const status = await waitForSearchCaughtUp(ctx.host, ctx.pa, session, 240_000);
    return { admittedMs, caughtUpMs: Date.now() - started, status };
}
