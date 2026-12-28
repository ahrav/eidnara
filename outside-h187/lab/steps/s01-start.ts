// s01-start: the fixture daemon of the tip on the data root <S>/<root>/d, and one project directory with two files.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export default async function (ctx: any) {
    const fixture = process.env.H187_FIXTURE as string;
    const root = process.env.H187_ROOT as string;
    ctx.root = root;
    ctx.dataDir = join(ctx.S, root, "d");
    mkdirSync(ctx.dataDir, { recursive: true, mode: 0o700 });
    const started = Date.now();
    const daemonConfig = JSON.parse(process.env.H187_DAEMON_CONFIG ?? "{}");
    ctx.host = await ctx.product.startHost(ctx.dataDir, fixture, daemonConfig);
    const pa = join(ctx.S, "pa");
    if (!existsSync(join(pa, ".git"))) {
        mkdirSync(join(pa, "docs"), { recursive: true });
        spawnSync("git", ["init", "-q", pa]);
        writeFileSync(join(pa, "docs/k4-notes-pi.txt"), "h187filebodypi001 the corvane ledger keeps nine shelves of the ostrin mirror.\n");
        writeFileSync(join(pa, "docs/k4-notes-oc.txt"), "h187filebodyoc001 the dunmore scheduler keeps four lanes of the tamsin archive.\n");
    }
    ctx.pa = pa;
    return { fixture, dataRoot: ctx.dataDir, connectionFile: ctx.host.connectionFile, startMs: Date.now() - started };
}
