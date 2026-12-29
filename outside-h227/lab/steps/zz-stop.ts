// zz-stop: ends this lab: the daemon by SIGTERM (its data root stays), OpenCode, Pi where one is open, the scripted peers.
export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const attempt = async (name: string, act: () => Promise<unknown>) => {
        try {
            await act();
            out[name] = "ok";
        } catch (error) {
            out[name] = String(error).slice(0, 200);
        }
    };
    await attempt("pi", async () => ctx.piTalk?.close());
    await attempt("host", async () => (ctx.host as any)?.terminateHost());
    await attempt("opencode", async () => ctx.opencode?.kill?.());
    await attempt("product", async () => ctx.product.stop());
    ctx.stop = true;
    return out;
}
