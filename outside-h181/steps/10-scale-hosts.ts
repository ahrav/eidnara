import { mkdirSync } from "node:fs";
import { join } from "node:path";

export default async function (ctx: any) {
    const release = join(ctx.S, "bin", "direct_host_fixture-release");
    ctx.scale = {};
    const out: Record<string, string> = {};
    for (const name of ["s60a", "s60b", "s600a", "s600b", "s6ka", "s6kb"]) {
        const dir = join(ctx.S, name, "d");
        mkdirSync(dir, { recursive: true });
        ctx.scale[name] = await ctx.product.startHost(dir, release);
        out[name] = dir;
    }
    return out;
}
