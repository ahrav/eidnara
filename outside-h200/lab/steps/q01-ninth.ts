// q01-ninth: the rule that the store refuses, typed once in a new Pi session, then plain turns until the queue gives
// it up or sixteen turns have passed: the capture status behind each turn, what Pi says unasked, and the status.
import { join } from "node:path";
import { mkPiEnv, piTalk } from "/home/tsw/research/outside/lab/src/lib.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const sessionId = await ctx.piTalkA.open();
    const status = () => ctx.host.contextRequest(ctx.piTalkA.identity(sessionId), { method: "memory.capture.status", session_id: sessionId });
    await ctx.piTalkA.prompt('Always set api_key = "${DEPLOY_API_KEY}" in settings.toml so the value comes from the environment.');
    await Bun.sleep(3000);
    const turns: string[] = [`0 ${JSON.stringify(await status())}`];
    for (let turn = 1; turn <= 16; turn += 1) {
        await ctx.piTalkA.prompt(`Thanks, go on (${turn}).`);
        await Bun.sleep(3000);
        const now = await status();
        turns.push(`${turn} ${JSON.stringify(now)}`);
        if (Number(now.pending) === 0) break;
    }
    out.turns = turns;
    out.said = [...ctx.piTalkA.said];
    out.status = (await ctx.piTalkA.command("/eidnara-status")).said.join("\n").split("\n").filter((line: string) => /Memor|wait|read for|given up/i.test(line));
    out.list = (await ctx.piTalkA.command("/eidnara-memory-mark list DEPLOY_API_KEY")).said.join("\n").slice(0, 400);
    return out;
}
