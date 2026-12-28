// d03-delete: the person deletes every session of yesterday: OpenCode's two (its own delete, plugin on), and Pi's
// session files by hand (Pi has no delete).
import { spawnSync } from "node:child_process";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const listed = await ctx.ocTalkA.client.session.list({ query: { directory: ctx.pa } });
    out.ocListed = (listed.data ?? []).map((s: any) => `${s.id} ${s.title}`).slice(0, 20);
    for (const session of listed.data ?? []) {
        const deleted = await ctx.ocTalkA.client.session.delete({ path: { id: session.id } });
        out[`ocDelete ${session.id}`] = JSON.stringify(deleted.data ?? deleted.error).slice(0, 200);
    }
    await ctx.piTalkC?.close();
    const files = spawnSync("bash", ["-c", `ls ${ctx.piEnvA.agentDir}/sessions/*/*.jsonl`], { encoding: "utf8" }).stdout.split("\n").filter(Boolean);
    out.piSessionFiles = files;
    for (const file of files) spawnSync("rm", ["-f", file]);
    await Bun.sleep(5000);
    out.at = new Date().toISOString();
    return out;
}
