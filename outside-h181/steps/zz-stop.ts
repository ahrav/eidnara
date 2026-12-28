/** Ends every session, server and daemon that the lab started. A daemon's stop removes its data root. */
export default async function (ctx: any) {
    const log: string[] = [];
    const attempt = async (name: string, act: () => Promise<unknown>) => {
        try {
            await act();
            log.push(`${name}: ended`);
        } catch (error) {
            log.push(`${name}: ${error instanceof Error ? error.message.slice(0, 160) : String(error)}`);
        }
    };
    for (const name of ["piTalkA", "piTalkB", "piTalkM2", "piTalkM2b"]) if (ctx[name]?.close) await attempt(name, () => ctx[name].close());
    for (const name of ["piToolA", "piToolB", "ocTool"]) if (ctx[name]?.dispose) await attempt(name, () => ctx[name].dispose());
    for (const name of ["opencode1", "opencodeM2", "opencode3"]) if (ctx[name]?.kill) await attempt(name, () => ctx[name].kill());
    for (const name of ["host2", "host3", "host1"]) if (ctx[name]?.stop) await attempt(name, () => ctx[name].stop());
    for (const [name, host] of Object.entries<any>(ctx.scale ?? {})) await attempt(name, () => host.stop());
    await attempt("product", () => ctx.product.stop());
    ctx.stop = true;
    return log;
}
