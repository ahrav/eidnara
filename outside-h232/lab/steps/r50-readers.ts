// r50-readers: what each reader is given now. A new Pi session and a new OpenCode session of the project each type
// one question (the block stands in the scripted model's request log under this step's phase), have the agent
// search memory for the word and read its notes back, and ask for the list; then a Find and a Read through
// `eidnara-host gateway` under contract versions 1 and 2, and the search projection's own status.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { rowsOf, settle } from "/home/tsw/research/outside/lab/src/day.ts";
import { mkOcEnv, mkPiEnv, opencodeTalk, piTalk, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";
import { searchLifecycleStatus, waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const tag = ctx.tag ?? process.env.H232_TAG ?? "state0";
    out.tag = tag;
    ctx.piEnvA ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pa);
    if (!ctx.ocTalkA) {
        ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc`), ctx.dataDir, ctx.pa);
        ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
        ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    }
    // Pi
    const piTalkB = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    ctx.piTalkB = piTalkB;
    const pi = await piTalkB.open();
    try {
        out.search = await waitForSearchCaughtUp(ctx.host, ctx.pa, pi, Number(process.env.H232_SEARCH_WAIT_MS ?? 240_000));
    } catch (error) {
        out.search = `not caught up: ${String(error).slice(0, 700)}`;
    }
    await piTalkB.prompt(plan.question("P", tag));
    await piTalkB.prompt(plan.searchLine("P"));
    await piTalkB.prompt("Read your notes back to me.");
    const piOut: Record<string, unknown> = { sessionId: pi };
    for (const ask of [`list ${plan.WORD.P}`, `list ${plan.WORD.O}`, "list"]) piOut[ask] = (await piTalkB.command(`/eidnara-memory-mark ${ask}`)).said;
    piOut.status = (await piTalkB.command("/eidnara-status")).said;
    piOut.capture = await settle(piTalkB, pi, 120_000);
    piOut.rows = await rowsOf(piTalkB, pi);
    out.pi = piOut;
    ctx.lastPiSession = pi;
    await piTalkB.close();
    // OpenCode
    const oc = await ctx.ocTalkA.open();
    await ctx.ocTalkA.prompt(plan.question("O", tag));
    await ctx.ocTalkA.prompt(plan.searchLine("O"));
    await ctx.ocTalkA.prompt("Read your notes back to me.");
    const ocOut: Record<string, unknown> = { sessionId: oc };
    for (const ask of [`list ${plan.WORD.O}`, `list ${plan.WORD.P}`, "list"]) ocOut[ask] = await ctx.ocTalkA.command("eidnara-memory-mark", ask);
    ocOut.status = await ctx.ocTalkA.command("eidnara-status", "");
    ocOut.capture = await settle(ctx.ocTalkA, oc, 120_000);
    out.oc = ocOut;
    ctx.lastOcSession = oc;
    if (ctx.ocSessionA) ctx.ocTalkA.use(ctx.ocSessionA);
    // the gateway
    for (const version of ["1", "2"]) {
        const run = spawnSync("bun", ["/home/tsw/research/outside/tools/gateway.ts", ctx.dataDir, ctx.pa, version, plan.WORD.P, plan.WORD.O, plan.NEW1.P, plan.NEW2.P, "ledger export", "invoice archive"], { encoding: "utf8", timeout: 120_000 });
        out[`gateway-v${version}`] = run.stdout.split("\n").filter((line) => line.length > 0 && !line.startsWith('{"stderr"'));
        if (run.status !== 0) out[`gateway-v${version}-exit`] = `${run.status} ${run.stderr.slice(-400)}`;
    }
    out.searchStatus = await searchLifecycleStatus(ctx.host.connectionFile, ctx.pa, pi).catch((error: unknown) => String(error).slice(0, 300));
    out.at = new Date().toISOString();
    return out;
}
