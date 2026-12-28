// zz-stop: ends the daemon of this lab by the fixture's own graceful shutdown, waits for its process to exit, copies
// the stopped data root to <S>/<H187_COPY_TO> where that is named, and only then lets the e2e package's teardown
// run (which removes the data root and each harness's directories), and ends the lab.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const attempt = async (name: string, act: () => Promise<unknown>) => {
        try {
            await act();
            out[name] = "ok";
        } catch (error) {
            out[name] = String(error).slice(0, 300);
        }
    };
    await attempt("piTalkA", async () => ctx.piTalkA?.close());
    await attempt("piTalkB", async () => ctx.piTalkB?.close());
    for (const talk of Object.values(ctx.blockTalks ?? {}) as any[]) await attempt("blockTalk", async () => talk.close?.());
    const host = ctx.host as any;
    const child = host?.child;
    const started = Date.now();
    await attempt("gracefulShutdown", async () => host?.control?.gracefulShutdown());
    if (child && child.exitCode === null && child.signalCode === null) {
        await new Promise<void>((resolve) => {
            const timer = setTimeout(resolve, 20_000);
            child.once("exit", () => {
                clearTimeout(timer);
                resolve();
            });
        });
    }
    out.exit = child ? `code ${child.exitCode} signal ${child.signalCode}` : "no child";
    out.stopMs = Date.now() - started;
    const to = process.env.H187_COPY_TO ?? `${ctx.root}-stopped`;
    if (to) {
        const target = join(ctx.S, to);
        if (existsSync(target)) out.copy = `${target} stands already`;
        else {
            mkdirSync(dirname(target), { recursive: true });
            const copied = spawnSync("cp", ["-a", ctx.dataDir, target], { encoding: "utf8" });
            out.copy = `cp -a ${ctx.dataDir} ${target}: exit ${copied.status} ${copied.stderr.slice(0, 200)}`;
        }
    }
    await attempt("host", async () => host?.stop());
    await attempt("ocTool", async () => ctx.ocTool?.dispose?.());
    for (const name of ["opencode1", "blockOpencode"]) await attempt(name, async () => ctx[name]?.kill?.());
    await attempt("product", async () => ctx.product.stop());
    ctx.stop = true;
    return out;
}
