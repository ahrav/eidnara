// s01-start: the release fixture daemon of the tip on the data root <S>/r1/d, two workspaces (repositories pa and pb),
// one OpenCode server with the plugin (its own XDG data root, outside the daemon's), and a talk for each workspace.
import { join } from "node:path";
import { DAEMON_CONFIG, mkOcEnv, mkRepo, opencodeTalk, S, startOpencode } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";

export default async function (ctx: any) {
    const root = process.env.H227_ROOT ?? "r1";
    ctx.root = root;
    ctx.dataDir = join(S, root, "d");
    const started = Date.now();
    ctx.host = await ctx.product.startHost(ctx.dataDir, DAEMON_CONFIG);
    const hostMs = Date.now() - started;
    ctx.pa = mkRepo(join(S, root, "pa"));
    ctx.pb = mkRepo(join(S, root, "pb"));
    ctx.ocEnv = mkOcEnv(join(S, `${root}-oc`), join(S, `${root}-oc`, "data"), ctx.pa);
    ctx.opencode = await startOpencode(ctx, ctx.ocEnv, ctx.host);
    ctx.talkA = await opencodeTalk(ctx.product.peers, ctx.pa, ctx.host, ctx.opencode);
    ctx.talkB = await opencodeTalk(ctx.product.peers, ctx.pb, ctx.host, ctx.opencode);
    ctx.captures = [];
    ctx.sessions = {};
    return { dataRoot: ctx.dataDir, connectionFile: ctx.host.connectionFile, hostMs, opencode: ctx.opencode.url, ms: Date.now() - started };
}
