import { join } from "node:path";
import { opencodeTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/opencode-talk";
import { piTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/pi-talk";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { spawnOpencode } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { memoryBlock, requestsFor } from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";
import { mkOcEnv, mkPiEnv } from "/home/tsw/research/outside/lab/lib.ts";

/** The README's road: a whole copy of `eidnara/context` into another data root, and a daemon started on it. */
export default async function (ctx: any) {
    const { live, sentinel } = ctx.product.peers;
    const d3 = join(ctx.S, "r3", "d");
    ctx.host3 = await ctx.product.startHost(d3, ctx.fixture);
    const pa = join(ctx.S, "pa");
    const pb = join(ctx.S, "pb");
    const other = join(ctx.S, "m5", "pa");
    const ocEnv = mkOcEnv(join(ctx.S, "oc-r3"), d3, pa);
    ctx.opencode3 = await spawnOpencode({
        mockProviderURL: sentinel.http1Url,
        existingEnv: ocEnv,
        userHostConnectionFile: ctx.host3.connectionFile,
        modelContextLimit: 30_000,
        bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
        eidnaraConfig: { execute_threshold_percentage: 25, protected_tags: 1, history_summarizer: { model: MODEL_REF }, memory: { auto_capture: true, auto_search: { enabled: false } } },
        extraEnv: AWS_ENV,
    });
    const talks: Array<[string, any]> = [
        ["copy.pi.same-path.A", piTalk(ctx.product.peers, mkPiEnv(join(ctx.S, "pi-r3a"), pa), ctx.host3)],
        ["copy.opencode.same-path.A", await opencodeTalk(ctx.product.peers, ocEnv, ctx.host3, ctx.opencode3)],
        ["copy.pi.same-path.B", piTalk(ctx.product.peers, mkPiEnv(join(ctx.S, "pi-r3b"), pb), ctx.host3)],
        ["copy.pi.other-path.A", piTalk(ctx.product.peers, mkPiEnv(join(ctx.S, "pi-r3x"), other), ctx.host3)],
        ["copy.opencode.other-path.A", await opencodeTalk(ctx.product.peers, { ...ocEnv, workdir: other }, ctx.host3, ctx.opencode3)],
    ];
    const out = [];
    for (const [name, talk] of talks) {
        const text = `h181 copy probe ${name}: what is left to do here?`;
        await talk.open();
        await talk.prompt(text);
        const request = requestsFor(live, text).at(-1);
        const block = request ? memoryBlock(request) : "";
        const lines = block.split("\n").filter((line: string) => /^\S+: /.test(line));
        if (talk.close) await talk.close();
        out.push({ name, hasRequest: request !== undefined, blockBytes: block.length, rows: lines.length, userStated: lines.filter((line: string) => line.includes("User stated:")).length });
    }
    return out;
}
