// t10-killrun: the first start of the tip's eidnara-host on the release-1 root, cut short at H184_KILLS moments spread
// evenly over H184_KILL_SPAN_MS. Each round: the stopped copy is put back, the start is ended with SIGKILL
// (killstart.sh, which also asks `status`), the tip is started again, `status` is asked, a new Pi session in each
// project takes its <project-memory> block from the daemon that now runs, the stores' rows are counted from their
// files (read without a write), and the daemon is stopped.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { blockOf, mkPiEnv, piTalk } from "@LAB@/lib.ts";

const LAB = "/home/tsw/research/outside/lab";
const sh = (program: string, args: string[]) => spawnSync(program, args, { encoding: "utf8", timeout: 120_000 });
const verdict = (text: string) => /"ok":(true|false),"state":"([^"]*)","reason":"([^"]*)"/.exec(text)?.slice(1, 4).join(" ") ?? text.slice(0, 160);

export default async function (ctx: any) {
    const kills = Number(process.env.H184_KILLS ?? 20);
    const span = Number(process.env.H184_KILL_SPAN_MS ?? 1000);
    const target = process.env.H184_KILL_ROOT ?? "r1";
    const root = join(ctx.S, target, "d");
    const host = { connectionFile: join(root, "eidnara/run/connection.json"), hostLog: () => "" };
    const peers = ctx.product.peers;
    const talks = {
        A: piTalk(peers, mkPiEnv(join(ctx.S, "kill-pi-a"), join(ctx.S, "pa")), host),
        B: piTalk(peers, mkPiEnv(join(ctx.S, "kill-pi-b"), join(ctx.S, "pb")), host),
    };
    const out: unknown[] = [];
    for (let round = 1; round <= kills; round += 1) {
        const from = Number(process.env.H184_KILL_FROM_MS ?? 0);
        const ms = from + Math.round((round * span) / kills);
        const record: Record<string, unknown> = { round, ms };
        record.restore = spawnSync(join(LAB, "restore.sh"), [], { encoding: "utf8", env: { ...process.env, H184_TARGET: target } }).stdout.trim();
        record.kill = sh(join(LAB, "killstart.sh"), [root, String(ms)]).stdout.trim();
        const second = sh(join(LAB, "host.sh"), ["tip", root, "start+"]);
        record.secondStart = verdict(second.stdout) + (second.stderr ? ` | stderr: ${second.stderr.slice(0, 200)}` : "");
        record.status = verdict(sh(join(LAB, "host.sh"), ["tip", root, "status"]).stdout);
        for (const [name, talk] of Object.entries(talks) as Array<[string, any]>) {
            const text = `h184 kill probe round ${round} project ${name}: what is left to do here?`;
            try {
                await talk.open();
                await talk.prompt(text);
                const { found, block, rows } = blockOf(peers, text);
                await talk.close();
                record[`block${name}`] = { found, bytes: block.length, rows: rows.length, userStated: rows.filter((line) => line.includes("User stated:")).length };
            } catch (error) {
                record[`block${name}`] = { error: String(error).slice(0, 300) };
                await talk.close().catch(() => undefined);
            }
        }
        record.stop = verdict(sh(join(LAB, "host.sh"), ["tip", root, "stop"]).stdout);
        try {
            const store = new Database(join(root, "eidnara/context/store.db"), { readonly: true });
            const kernel = new Database(join(root, "eidnara/context/kernel/kernel.sqlite"), { readonly: true });
            record.rows = {
                storeCheck: (store.query("pragma quick_check").get() as any).quick_check,
                kernelCheck: (kernel.query("pragma quick_check").get() as any).quick_check,
                decisions: (kernel.query("select count(*) as n from decisions").get() as any).n,
                liveStatements: (kernel.query("select count(*) as n from decisions where object_id like 'stm_%' and invalidated_commit_seq is null").get() as any).n,
                commits: (kernel.query("select max(commit_seq) as n from commit_log").get() as any).n,
                jobs: (store.query("select count(*) as n from memory_capture_jobs").get() as any).n,
                generations: require("node:fs").readdirSync(join(root, "eidnara/lifecycle/generations")).length,
                jobsUnread: (store.query("select count(*) as n from memory_capture_jobs where commit_seq is null").get() as any).n,
                segments: (store.query("select count(*) as n from history_segments").get() as any).n,
            };
            store.close();
            kernel.close();
        } catch (error) {
            record.rows = { error: String(error).slice(0, 300) };
        }
        appendFileSync(join(ctx.L, "killrun.jsonl"), `${JSON.stringify(record)}\n`);
        out.push(record);
    }
    return out;
}
