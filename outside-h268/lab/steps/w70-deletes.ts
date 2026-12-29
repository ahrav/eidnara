// w70-deletes: days 6 and 7. Five memories erased by `eidnara-host workspace erase-record`, OpenCode's session O3
// deleted by OpenCode's own delete with the plugin on, project B's memory deleted by `eidnara-host workspace
// delete-memory`, and the Pi handbook file taken away from project A. Every command line and its output is kept.
import { spawnSync } from "node:child_process";
import { existsSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as plan from "/home/tsw/research/outside/h268/lab/src/plan.ts";
import { memories, ruleId } from "/home/tsw/research/outside/h268/lab/src/week.ts";

const HOST = "/data/tsw/checkout/target/release/eidnara-host";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const commands: string[] = [];
    out.commands = commands;
    const env = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: ctx.dataDir, HOME: join(ctx.S, `${ctx.root}-home`) };
    const host = (...args: string[]) => {
        const run = spawnSync(HOST, args, { encoding: "utf8", env, timeout: 120_000 });
        commands.push(`$ eidnara-host ${args.join(" ")}\nstdout: ${run.stdout.trim()}\nstderr: ${run.stderr.trim()}\nexit=${run.status}`);
        return run;
    };
    const searchCurrent = async () => {
        for (let attempt = 0; attempt < 60; attempt += 1) {
            const status = host("search", "status");
            if (/"state":"current"/.test(status.stdout) || /state.{0,6}current/.test(status.stdout)) return true;
            await Bun.sleep(2000);
        }
        return false;
    };
    const untilDone = async (args: string[]) => {
        for (let attempt = 0; attempt < 6; attempt += 1) {
            const run = host(...args);
            if (run.status === 0) return "done";
            if (run.stdout.includes("search_projection")) {
                host("search", "rebuild");
                await searchCurrent();
            } else await Bun.sleep(3000);
        }
        return "not done";
    };
    const all = await memories(ctx.host, ctx.pa);
    out.memoriesBefore = all.map((memory) => `${memory.id} ${memory.labeled ? "L" : "-"} ${memory.domain} ${memory.summary.slice(0, 100)}`);
    const erased: Record<string, string> = {};
    out.erased = erased;
    for (const rule of plan.ERASED) {
        const id = ruleId(all, plan.valueOf(rule));
        erased[`${rule} ${id}`] = id ? await untilDone(["workspace", "erase-record", "--workspace", "w1", "--directory", ctx.pa, "--key", id, "--operator", "h268-seat"]) : "no such memory";
    }
    const answer = await ctx.ocTalkA.client.session.delete({ path: { id: ctx.sessions.O3 } });
    out.sessionDeleted = `${ctx.sessions.O3}: ${JSON.stringify(answer.data ?? answer.error).slice(0, 200)}`;
    await Bun.sleep(8000);
    out.projectB = await untilDone(["workspace", "delete-memory", "--workspace", "w1", "--directory", ctx.pb, "--operator", "h268-seat"]);
    const handbook = join(ctx.pa, plan.filePath("P"));
    out.handbookStood = existsSync(handbook);
    rmSync(handbook, { force: true });
    out.handbookTakenAway = handbook;
    const after = await memories(ctx.host, ctx.pa);
    out.memoriesAfter = after.map((memory) => `${memory.id} ${memory.labeled ? "L" : "-"} ${memory.domain} ${memory.summary.slice(0, 100)}`);
    out.memoriesB = (await memories(ctx.host, ctx.pb)).length;
    out.sessions = ctx.sessions;
    writeFileSync(join(ctx.S, "week-sessions.json"), JSON.stringify(ctx.sessions, null, 1));
    out.hostLogTail = ctx.host.hostLog().slice(-1500);
    return out;
}
