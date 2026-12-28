// 01-start: the fixture daemon of this tree on the data root <S>/<root>/d, and two project directories.
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

export default async function (ctx: any) {
    const fixture = process.env.H184_FIXTURE as string;
    const root = process.env.H184_ROOT as string;
    ctx.fixture = fixture;
    ctx.dataDir = join(ctx.S, root, "d");
    mkdirSync(ctx.dataDir, { recursive: true, mode: 0o700 });
    const started = Date.now();
    ctx.host = await ctx.product.startHost(ctx.dataDir, fixture);
    for (const name of ["pa", "pb"]) {
        const dir = join(ctx.S, name);
        mkdirSync(dir, { recursive: true });
        spawnSync("git", ["init", "-q", dir]);
    }
    return { fixture, dataRoot: ctx.dataDir, connectionFile: ctx.host.connectionFile, startMs: Date.now() - started };
}
