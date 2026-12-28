// s21-restart: the daemon is restarted (the e2e stack's own restart of the fixture host) with the sessions closed.
export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    await ctx.piTalkA.close();
    const started = Date.now();
    await ctx.host.restartHost();
    out.restartMs = Date.now() - started;
    out.at = new Date().toISOString();
    return out;
}
