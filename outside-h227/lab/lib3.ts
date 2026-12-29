// lib3.ts: a start of the daemon that waits for its Kernel, and the copies that use it.
import { copyRoot } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

/** Waits until the fixture's control lists the live descriptors, which it refuses while the Kernel opens. */
export async function ready(ctx: any, limitMs = 60_000): Promise<number> {
    const started = Date.now();
    for (;;) {
        try {
            await ctx.host.liveSourceDescriptors();
            return Date.now() - started;
        } catch (error) {
            if (Date.now() - started > limitMs) throw error;
            await Bun.sleep(20);
        }
    }
}

export async function startAgain(ctx: any): Promise<number> {
    const started = Date.now();
    await (ctx.host as any).startHost();
    await ready(ctx);
    return Date.now() - started;
}

/** Ends the daemon by SIGTERM, copies the stopped root as the documents say a backup is made, starts the daemon again. */
export async function observe3(ctx: any, tag: string, restart = true): Promise<any> {
    const out: Record<string, unknown> = {};
    const host = ctx.host as any;
    const started = Date.now();
    await host.terminateHost();
    out.stopMs = Date.now() - started;
    out.copy = copyRoot(ctx, tag);
    if (restart) out.startMs = await startAgain(ctx);
    return out;
}
