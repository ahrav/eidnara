// s06-delete: a session the person deletes (kind 8). OpenCode: a session with a typed rule and a plain message, deleted
// through OpenCode's own API where the plugin is on; the tool session of s03 as well. Pi: a session with a typed rule and
// a plain message whose session file is then removed (Pi has no other delete).
import { spawnSync } from "node:child_process";
import { setCaptures, typeAll } from "@LAB@/lib.ts";
import * as plan from "@LAB@/plan.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const ocRule = plan.rules("h187delruleoc", 1);
    const piRule = plan.rules("h187delrulepi", 1);
    ctx.captures = [...ctx.captures, ...ocRule.map((l) => l.capture), ...piRule.map((l) => l.capture)];
    setCaptures(ctx, ctx.captures);
    out.ocTyped = await typeAll(ctx.ocTalkA, [...plan.texts(ocRule), "h187delplainoc000 the pellam queue was slow on Tuesday, I only mention it."]);
    await Bun.sleep(4000);
    const ocId = (out.ocTyped as any).sessionId as string;
    const deleted = await ctx.ocTalkA.client.session.delete({ path: { id: ocId } });
    out.ocDelete = JSON.stringify(deleted.data ?? deleted.error).slice(0, 200);
    const toolDeleted = await ctx.ocTool.client.session.delete({ path: { id: ctx.ocDelToolSession } });
    out.ocToolDelete = JSON.stringify(toolDeleted.data ?? toolDeleted.error).slice(0, 200);
    out.piTyped = await typeAll(ctx.piTalkA, [...plan.texts(piRule), "h187delplainpi000 the brindle export was slow on Tuesday, I only mention it."]);
    await Bun.sleep(4000);
    await ctx.piTalkA.close();
    const found = spawnSync("grep", ["-rl", "h187delplainpi000", ctx.piEnvA.agentDir], { encoding: "utf8" });
    const files = found.stdout.split("\n").filter((line) => line.length > 0);
    out.piSessionFiles = files;
    for (const file of files) spawnSync("rm", ["-f", file]);
    await Bun.sleep(4000);
    ctx.deleted = { ocId, ocTool: ctx.ocDelToolSession, pi: (out.piTyped as any).sessionId };
    return out;
}
