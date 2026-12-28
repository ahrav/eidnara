// d02-open-after-erase: behind the erases, the person goes on in the sessions of yesterday: OpenCode's second
// session (which was given the rules) and its folded first session, and Pi's two sessions, reopened from their files.
import { spawnSync } from "node:child_process";
import { piTalk } from "/home/tsw/research/outside/lab/src/lib.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.ocTalkA.use(ctx.ocSecond);
    await ctx.ocTalkA.prompt("Day two, oc second session, behind the erase: which token does the translation step use, and which host builds releases?");
    ctx.ocTalkA.use(ctx.ocSessionA);
    await ctx.ocTalkA.prompt("Day two, oc first session, behind the erase: which token does the translation step use, and which host builds releases?");
    const files = spawnSync("bash", ["-c", `ls ${ctx.piEnvA.agentDir}/sessions/*/*.jsonl`], { encoding: "utf8" }).stdout.split("\n").filter(Boolean);
    out.piFiles = files;
    const first = files.find((file) => file.includes(ctx.piSessionA));
    const second = files.find((file) => !file.includes(ctx.piSessionA));
    ctx.piTalkC = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    if (second) {
        out.piSecondSession = await ctx.piTalkC.open(second);
        await ctx.piTalkC.prompt("Day two, pi second session, behind the erase: which token does the translation step use, and which host builds releases?");
    }
    if (first) {
        out.piFirstSession = await ctx.piTalkC.open(first);
        await ctx.piTalkC.prompt("Day two, pi first session, behind the erase: which token does the translation step use, and which host builds releases?");
    }
    out.piSaid = [...ctx.piTalkC.said];
    await ctx.piTalkC.close();
    return out;
}
