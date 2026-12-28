import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { buildDirectHostFixture } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";

export default async function (ctx: any) {
    const fixture = await buildDirectHostFixture();
    ctx.fixture = fixture;
    const d1 = join(ctx.S, "r1", "d");
    mkdirSync(d1, { recursive: true });
    ctx.host1 = await ctx.product.startHost(d1, fixture);
    for (const name of ["pa", "pb"]) {
        const dir = join(ctx.S, name);
        mkdirSync(dir, { recursive: true });
        spawnSync("git", ["init", "-q", dir]);
    }
    return { fixture, dataRoot: d1, connectionFile: ctx.host1.connectionFile };
}
