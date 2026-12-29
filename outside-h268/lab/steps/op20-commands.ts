// op20-commands: what the documented commands answer on the root as it stands now: the status, a rebuild, an erase
// of one live memory (rule 10), then disable and an authorized recovery, with the status between them. Every command
// line and its output is kept word for word.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import * as plan from "/home/tsw/research/outside/h268/lab/src/plan.ts";
import { memories, ruleId } from "/home/tsw/research/outside/h268/lab/src/week.ts";

const HOST = "/data/tsw/checkout/target/release/eidnara-host";

export default async function (ctx: any) {
    const commands: string[] = [];
    const env = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: ctx.dataDir, HOME: join(ctx.S, `${ctx.root}-home`) };
    const host = (...args: string[]) => {
        const run = spawnSync(HOST, args, { encoding: "utf8", env, timeout: 120_000 });
        commands.push(`$ eidnara-host ${args.join(" ")}\nstdout: ${run.stdout.trim()}\nstderr: ${run.stderr.trim()}\nexit=${run.status}`);
        return run;
    };
    const all = await memories(ctx.host, ctx.pa);
    const id = ruleId(all, plan.valueOf(10)) as string;
    host("search", "status");
    host("search", "rebuild");
    await Bun.sleep(8000);
    host("search", "status");
    host("workspace", "erase-record", "--workspace", "w1", "--directory", ctx.pa, "--key", id, "--operator", "h268-seat");
    host("search", "disable");
    await Bun.sleep(3000);
    host("search", "status");
    host("search", "recover", "--authorization", "h268-seat");
    await Bun.sleep(12000);
    host("search", "status");
    host("workspace", "erase-record", "--workspace", "w1", "--directory", ctx.pa, "--key", id, "--operator", "h268-seat");
    return { erasedKey: id, commands, hostLog: String(ctx.host.hostLog()).split("\n").filter((line: string) => /search lifecycle/i.test(line)).slice(-12) };
}
