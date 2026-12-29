// s01-start: the fixture daemon of the tip (release build, production search route over the built payload's
// embedding lane) on the data root <S>/<root>/d, and one project directory with the two handbook files.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

export default async function (ctx: any) {
    const fixture = process.env.H232_FIXTURE as string;
    const root = process.env.H232_ROOT as string;
    ctx.root = root;
    ctx.dataDir = join(ctx.S, root, "d");
    mkdirSync(ctx.dataDir, { recursive: true, mode: 0o700 });
    const started = Date.now();
    const daemonConfig = JSON.parse(process.env.H232_DAEMON_CONFIG || "{}");
    ctx.host = await ctx.product.startHost(ctx.dataDir, fixture, daemonConfig);
    const pa = process.env.H232_PA as string;
    if (!existsSync(join(pa, ".git"))) {
        mkdirSync(join(pa, "notes"), { recursive: true });
        spawnSync("git", ["init", "-q", pa]);
        for (const harness of ["P", "O"] as const) writeFileSync(join(pa, plan.filePath(harness)), plan.fileBody(harness));
    }
    ctx.pa = pa;
    return { fixture, dataRoot: ctx.dataDir, connectionFile: ctx.host.connectionFile, startMs: Date.now() - started, startedAt: new Date().toISOString(), daemonConfig };
}
