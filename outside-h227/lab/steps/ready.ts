// ready: waits for the daemon's Kernel (after a step that failed behind a start).
import { ready } from "/data/tsw/tmp/h227.VVhLF8/lab/lib3.ts";

export default async function (ctx: any) {
    return { readyMs: await ready(ctx), child: (ctx.host as any).child?.pid };
}
