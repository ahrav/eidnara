// s01-start-search-proto: s01-start-search with the fixture of the prototype commit 9a27d8cc1 (its own target directory); as s01-start, on the data root <S>/r2/d, with the fixture's production search route over the
// built payload's embedding lane (--query-route production --local-embeddings-manifest), so that the search
// lifecycle's owner runs: the claim consumer is registered and a search projection is built and selected.
import { join } from "node:path";
import { DAEMON_CONFIG, mkOcEnv, mkRepo, opencodeTalk, S, startOpencode } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";

export default async function (ctx: any) {
    const root = process.env.H227_ROOT ?? "r2";
    ctx.root = root;
    ctx.dataDir = join(S, root, "d");
    const started = Date.now();
    ctx.host = await ctx.product.startHost(ctx.dataDir, DAEMON_CONFIG, "/data/tsw/tmp/h227.VVhLF8/proto-target/release/examples/direct_host_fixture", {
        productionSearchManifest: "/data/tsw/checkout/packages/host-linux-x64-gnu/payload-manifest.json",
    });
    const hostMs = Date.now() - started;
    ctx.pa = mkRepo(join(S, root, "pa"));
    ctx.pb = mkRepo(join(S, root, "pb"));
    ctx.ocEnv = mkOcEnv(join(S, `${root}-oc`), join(S, `${root}-oc`, "data"), ctx.pa);
    ctx.opencode = await startOpencode(ctx, ctx.ocEnv, ctx.host);
    ctx.talkA = await opencodeTalk(ctx.product.peers, ctx.pa, ctx.host, ctx.opencode);
    ctx.talkB = await opencodeTalk(ctx.product.peers, ctx.pb, ctx.host, ctx.opencode);
    ctx.captures = [];
    ctx.sessions = {};
    return { dataRoot: ctx.dataDir, connectionFile: ctx.host.connectionFile, hostMs, opencode: ctx.opencode.url, ms: Date.now() - started, log: ctx.host.logFile().slice(0, 1500) };
}
