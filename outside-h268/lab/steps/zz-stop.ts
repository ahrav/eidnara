// zz-stop: waits for the search projection to stand at the Kernel's tip, writes every row that kernel.read serves to
// <S>/rows-<root>.json, ends OpenCode's server and the daemon of this lab by the fixture's own graceful shutdown,
// waits for its process to exit, copies the stopped data root to <S>/<root>-stopped, and only then lets the e2e
// package's teardown run (which removes the data root), and ends the lab. After seat h200's step of the same name.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { kernelRows } from "/home/tsw/research/outside/h268/lab/src/lib.ts";
import { waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const attempt = async (name: string, act: () => Promise<unknown>) => {
        try {
            const value = await act();
            out[name] = value === undefined ? "ok" : value;
        } catch (error) {
            out[name] = String(error).slice(0, 400);
        }
    };
    const session = ctx.lastPiSession ?? ctx.piSessionA ?? "h268-stop";
    await attempt("search", async () => waitForSearchCaughtUp(ctx.host, ctx.pa, session, Number(process.env.H268_STOP_WAIT_MS ?? 240_000)));
    await attempt("rows", async () => {
        const rows = await kernelRows(ctx.host, { project_root: ctx.pa, harness: "pi", session });
        writeFileSync(join(ctx.S, `rows-${ctx.root}.json`), JSON.stringify(rows, null, 1));
        return rows.length;
    });
    for (const name of ["piTalkA", "piTalkB", "piTalkC"]) await attempt(name, async () => ctx[name]?.close());
    for (const name of ["opencode1", "opencode2"]) await attempt(name, async () => ctx[name]?.kill?.());
    await Bun.sleep(1500);
    const host = ctx.host as any;
    const child = host?.child;
    const started = Date.now();
    await attempt("gracefulShutdown", async () => host?.control?.gracefulShutdown());
    if (child && child.exitCode === null && child.signalCode === null) {
        await new Promise<void>((resolve) => {
            const timer = setTimeout(resolve, 30_000);
            child.once("exit", () => {
                clearTimeout(timer);
                resolve();
            });
        });
    }
    out.exit = child ? `code ${child.exitCode} signal ${child.signalCode}` : "no child";
    out.stopMs = Date.now() - started;
    const target = join(ctx.S, `${ctx.root}-stopped`);
    if (existsSync(target)) out.copy = `${target} stands already`;
    else {
        mkdirSync(dirname(target), { recursive: true });
        const copied = spawnSync("rsync", ["-a", "--exclude=harness-closures", `${ctx.dataDir}/`, `${target}/`], { encoding: "utf8" });
        out.copy = `rsync -a ${ctx.dataDir} ${target}: exit ${copied.status} ${copied.stderr.slice(0, 200)}`;
    }
    await attempt("host", async () => host?.stop());
    await attempt("product", async () => ctx.product.stop());
    ctx.stop = true;
    return out;
}
