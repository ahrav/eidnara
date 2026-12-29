// ip10-restart: the daemon of this lab is ended by its own graceful shutdown once its search projection stands at
// the Kernel's tip, the mutation that H268_INPLACE_MUT names (a script of muts/, or none) is applied to the stopped
// root where it lies, and the daemon is started again on the same root: no copy stands between the two starts.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

const HOST = "/data/tsw/checkout/target/release/eidnara-host";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const env = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: ctx.dataDir, HOME: join(ctx.S, `${ctx.root}-home`) };
    const status = () => {
        const run = spawnSync(HOST, ["search", "status"], { encoding: "utf8", env, timeout: 60_000 });
        return `stdout: ${run.stdout.trim()} stderr: ${run.stderr.trim()} exit=${run.status}`;
    };
    out.caughtUp = await waitForSearchCaughtUp(ctx.host, ctx.pa, "h268-ip", 120_000).then(
        () => "caught up",
        (error: unknown) => `not caught up: ${String(error).slice(0, 300)}`,
    );
    out.statusBeforeStop = status();
    const first = ctx.host as any;
    const child = first?.child;
    out.firstLog = String(first.hostLog()).split("\n").filter((line: string) => /search lifecycle|rebuild|quarantin/i.test(line));
    await first?.control?.gracefulShutdown();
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
    const mutation = process.env.H268_INPLACE_MUT;
    if (mutation) {
        const run = spawnSync("bash", [mutation, join(ctx.S, ctx.root)], { encoding: "utf8", timeout: 60_000 });
        out.mutation = `${mutation}: exit ${run.status}\n${run.stdout}${run.stderr}`;
    } else out.mutation = "none (the control of a restart in place)";
    const started = Date.now();
    ctx.host = await ctx.product.startHost(ctx.dataDir, process.env.H268_FIXTURE as string, JSON.parse(process.env.H268_DAEMON_CONFIG || "{}"));
    out.startMs = Date.now() - started;
    await Bun.sleep(Number(process.env.H268_INPLACE_SETTLE_MS ?? 10_000));
    out.statusAfterStart = status();
    out.secondLog = String(ctx.host.hostLog()).split("\n").filter((line: string) => /search lifecycle|rebuild|quarantin|blocked|corrupt|integrity|refus|unavailable/i.test(line)).slice(0, 40);
    return out;
}
