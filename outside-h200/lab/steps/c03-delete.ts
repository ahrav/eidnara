// c03-delete: the person deletes the sessions in which the values were pasted. OpenCode: its own delete (its API, as
// its terminal does), with the plugin on. Pi has no delete: the person closes Pi and removes the session's file.
import { spawnSync } from "node:child_process";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const listed = await ctx.ocTalkA.client.session.list({ query: { directory: ctx.pa } });
    out.ocListed = (listed.data ?? []).map((s: any) => `${s.id} ${s.title}`).slice(0, 20);
    const deleted = await ctx.ocTalkA.client.session.delete({ path: { id: ctx.ocSessionA } });
    out.ocDelete = `${ctx.ocSessionA}: ${JSON.stringify(deleted.data ?? deleted.error).slice(0, 200)}`;
    await ctx.piTalkA.close();
    const found = spawnSync("bash", ["-c", `ls ${ctx.piEnvA.agentDir}/sessions/*/*${ctx.piSessionA}*.jsonl`], { encoding: "utf8" });
    const files = found.stdout.split("\n").filter((line) => line.length > 0);
    out.piSessionFiles = files;
    for (const file of files) spawnSync("rm", ["-f", file]);
    await Bun.sleep(5000);
    out.at = new Date().toISOString();
    return out;
}
