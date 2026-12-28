// s01-start: the fixture daemon of the tip on the data root <S>/<root>/d, and one project directory with the two
// files the agent reads and the two scripts whose output the agent's shell call prints.
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

export default async function (ctx: any) {
    const fixture = process.env.H200_FIXTURE as string;
    const root = process.env.H200_ROOT as string;
    ctx.root = root;
    ctx.dataDir = join(ctx.S, root, "d");
    mkdirSync(ctx.dataDir, { recursive: true, mode: 0o700 });
    const started = Date.now();
    const daemonConfig = JSON.parse(process.env.H200_DAEMON_CONFIG || "{}");
    ctx.host = await ctx.product.startHost(ctx.dataDir, fixture, daemonConfig);
    const pa = join(ctx.S, root === "r1" ? "pa" : `p-${root}`);
    process.env.H200_PA = pa;
    if (!existsSync(join(pa, ".git"))) {
        mkdirSync(join(pa, "notes"), { recursive: true });
        mkdirSync(join(pa, "scripts"), { recursive: true });
        spawnSync("git", ["init", "-q", pa]);
        for (const harness of ["P", "O"] as const) {
            writeFileSync(join(pa, plan.filePath(harness)), plan.fileBody(harness));
            writeFileSync(join(pa, plan.scriptPath(harness)), plan.scriptBody(harness));
            chmodSync(join(pa, plan.scriptPath(harness)), 0o755);
        }
    }
    ctx.pa = pa;
    return { fixture, dataRoot: ctx.dataDir, connectionFile: ctx.host.connectionFile, startMs: Date.now() - started, startedAt: new Date().toISOString() };
}
