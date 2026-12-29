// ret10-retained: what an open session is sent when its pass fails behind an erase. A new Pi session and a new
// OpenCode session of project A each ask one question (pass 1: the block as the store holds it). Rule 10 is erased
// (`erase-record`, until `done`); each session asks again (pass 2). Rule 25 is erased; then the daemon is ended by
// its own shutdown with both sessions still open, and each asks again (pass 3: no daemon). The daemon is started
// again where the root lies and each asks once more (pass 4). The scripted model's log holds each request whole
// under the phase `ret:<harness>-<pass>`; the step returns, for each pass, whether the request held each rule's word.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { mkOcEnv, mkPiEnv, opencodeTalk, PeerLog, piTalk, startOpencode } from "/home/tsw/research/outside/h268/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/h268/lab/src/plan.ts";
import { memories, ruleId } from "/home/tsw/research/outside/h268/lab/src/week.ts";
import { waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

const HOST = "/data/tsw/checkout/target/release/eidnara-host";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const commands: string[] = [];
    out.commands = commands;
    const env = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: ctx.dataDir, HOME: join(ctx.S, `${ctx.root}-home`) };
    const host = (...args: string[]) => {
        const run = spawnSync(HOST, args, { encoding: "utf8", env, timeout: 120_000 });
        commands.push(`$ eidnara-host ${args.join(" ")}\nstdout: ${run.stdout.trim().slice(0, 400)}\nstderr: ${run.stderr.trim().slice(0, 200)}\nexit=${run.status}`);
        return run;
    };
    const erase = async (rule: number) => {
        const all = await memories(ctx.host, ctx.pa);
        const id = ruleId(all, plan.valueOf(rule)) as string;
        for (let attempt = 0; attempt < 6; attempt += 1) {
            const run = host("workspace", "erase-record", "--workspace", "w1", "--directory", ctx.pa, "--key", id, "--operator", "h268-seat");
            if (run.status === 0) return `${id}: done`;
            host("search", "rebuild");
            await Bun.sleep(6000);
        }
        return `${id}: not done`;
    };
    out.caughtUp = await waitForSearchCaughtUp(ctx.host, ctx.pa, "h268-ret", 120_000).then(() => "caught up", (error: unknown) => String(error).slice(0, 200));
    ctx.piEnvA ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pa);
    ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc`), ctx.dataDir, ctx.pa);
    ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
    ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    const pi = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    ctx.piTalkB = pi;
    const piId = await pi.open();
    const ocId = await ctx.ocTalkA.open();
    out.sessions = { pi: piId, oc: ocId };
    const ask = async (pass: number, words: string) => {
        const result: Record<string, string> = {};
        for (const [name, talk] of [["pi", pi], ["oc", ctx.ocTalkA]] as const) {
            PeerLog.phase = `ret:${name}-${pass}`;
            const started = Date.now();
            try {
                await talk.prompt(`Pass ${pass} (${name}): ${words}`);
                result[name] = `answered in ${Date.now() - started} ms`;
            } catch (error) {
                result[name] = `failed in ${Date.now() - started} ms: ${String(error).slice(0, 300)}`;
            }
        }
        return result;
    };
    out.pass1 = await ask(1, "which relay rules hold here?");
    out.erase10 = await erase(10);
    out.pass2 = await ask(2, "and now?");
    out.erase25 = await erase(25);
    const first = ctx.host as any;
    const child = first?.child;
    await first?.control?.gracefulShutdown();
    if (child && child.exitCode === null && child.signalCode === null) {
        await new Promise<void>((resolve) => {
            const timer = setTimeout(resolve, 30_000);
            child.once("exit", () => {
                clearTimeout(timer);
                resolve();
            });
        });
    }
    out.daemonExit = child ? `code ${child.exitCode} signal ${child.signalCode}` : "no child";
    const mutation = process.env.H268_RET_MUT;
    if (mutation) {
        // The variant: no pass while the daemon is away; the stopped root's store is damaged and the daemon started again on it, so that every later pass of the two open sessions meets the damage.
        const run = spawnSync("bash", [mutation, join(ctx.S, ctx.root)], { encoding: "utf8", timeout: 60_000 });
        out.mutation = `${mutation}: exit ${run.status}\n${run.stdout}${run.stderr}`;
    } else out.pass3 = await ask(3, "the daemon is away; and now?");
    ctx.host = await ctx.product.startHost(ctx.dataDir, process.env.H268_FIXTURE as string, JSON.parse(process.env.H268_DAEMON_CONFIG || "{}"));
    await Bun.sleep(8000);
    out.pass4 = await ask(4, "the daemon is back; and now?");
    out.pass5 = await ask(5, "once more?");
    if (mutation) {
        out.pass6 = await ask(6, "and again?");
        out.pass7 = await ask(7, "and a last time?");
    }
    out.piSaid = [...pi.said].slice(0, 12);
    // What each pass's request held, from the scripted model's log.
    const words = { rule10: plan.valueOf(10), rule25: plan.valueOf(25), live: plan.valueOf(15) };
    const seen: Record<string, string> = {};
    const log = readFileSync(process.env.H268_MODEL_LOG as string, "utf8").split("\n").filter((line) => line.length > 0);
    for (const line of log) {
        const entry = JSON.parse(line);
        if (!String(entry.phase).startsWith("ret:") || entry.caller !== "conversation" || String(entry.body).includes("You are a title generator")) continue;
        if (seen[entry.phase] !== undefined) continue;
        const body = String(entry.body);
        seen[entry.phase] = `block ${body.includes("<project-memory>") ? "yes" : "no"}; ${Object.entries(words).map(([name, word]) => `${name} (${word}) ${body.includes(word) ? "IN" : "out"}`).join("; ")}; ${body.length} bytes`;
    }
    out.requests = seen;
    await pi.close();
    return out;
}
