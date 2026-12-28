import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

export default async function (ctx: any) {
    const d2 = join(ctx.S, "r2", "d");
    mkdirSync(d2, { recursive: true });
    ctx.host2 = await ctx.product.startHost(d2, ctx.fixture);
    for (const name of ["pa", "pb"]) {
        const dir = join(ctx.S, "m2", name);
        mkdirSync(dir, { recursive: true });
        spawnSync("git", ["init", "-q", dir]);
    }
    return { dataRoot: d2, connectionFile: ctx.host2.connectionFile };
}
