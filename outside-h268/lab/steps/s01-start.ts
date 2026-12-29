// s01-start: the fixture daemon of the tip (release build, production search route over the built payload's
// embedding lane) on the data root <S>/<root>/d, and the two project directories (A with its two handbook files, B).
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as plan from "/home/tsw/research/outside/h268/lab/src/plan.ts";

export default async function (ctx: any) {
    const fixture = process.env.H268_FIXTURE as string;
    const root = process.env.H268_ROOT as string;
    ctx.root = root;
    ctx.dataDir = join(ctx.S, root, "d");
    mkdirSync(ctx.dataDir, { recursive: true, mode: 0o700 });
    const pa = process.env.H268_PA as string;
    const pb = process.env.H268_PB as string;
    if (!existsSync(join(pa, ".git"))) {
        mkdirSync(join(pa, "notes"), { recursive: true });
        spawnSync("git", ["init", "-q", pa]);
        for (const harness of ["P", "O"] as const) writeFileSync(join(pa, plan.filePath(harness)), plan.fileBody(harness));
    }
    if (!existsSync(join(pb, ".git"))) {
        mkdirSync(pb, { recursive: true });
        spawnSync("git", ["init", "-q", pb]);
        writeFileSync(join(pb, "README.md"), "# project b\n");
    }
    ctx.pa = pa;
    ctx.pb = pb;
    const started = Date.now();
    const daemonConfig = JSON.parse(process.env.H268_DAEMON_CONFIG || "{}");
    ctx.host = await ctx.product.startHost(ctx.dataDir, fixture, daemonConfig);
    const startMs = Date.now() - started;
    return { fixture, dataRoot: ctx.dataDir, connectionFile: ctx.host.connectionFile, startMs, startedAt: new Date().toISOString(), daemonConfig, hostLogAtStart: ctx.host.hostLog().slice(-4000) };
}
