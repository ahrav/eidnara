// pcopy: stops the daemon's process with SIGSTOP, copies the data root with its search directories to
// <S>/obs/<root>-@1@/d, and lets the process go on (SIGCONT). The daemon is not ended, so nothing is rebuilt.
import { copyRoot4 } from "/data/tsw/tmp/h227.VVhLF8/lab/lib4.ts";

export default async function (ctx: any) {
    const started = Date.now();
    await ctx.host.pauseHost();
    const copy = copyRoot4(ctx, "@1@");
    await ctx.host.resumeHost();
    return { copy, pausedMs: Date.now() - started };
}
