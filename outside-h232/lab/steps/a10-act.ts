// a10-act: one act on an equal copy of the day's state. H232_ACT names it:
//   correct       a typed correction that takes the word out, in a new session of each harness
//   supersede     the README's road for a newer rule: mark the old rule stale, state the new one
//   expire        nothing typed: the copy's stamps were set back before the start; the daemon's own passes run
//   erase-rule    `eidnara-host workspace erase-record` of the rule of each harness
//   erase-all     the same for every memory whose text holds the word
//   delete-memory `eidnara-host workspace delete-memory` of the project
//   reject        `/eidnara-memory-mark explicit_reject` of the rule of each harness
//   session-delete OpenCode's own delete of each of its sessions; Pi's session files removed by hand
//   everything    erase-all, delete-memory, session-delete and a dismissal of each note
//   rebuild       `eidnara-host search rebuild`
// Every command line and its output is kept word for word in `commands`.
import { spawnSync } from "node:child_process";
import { readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { settle } from "/home/tsw/research/outside/lab/src/day.ts";
import { kernelRows, mkOcEnv, mkPiEnv, opencodeTalk, piTalk, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

const HOST = "/data/tsw/checkout/target/release/eidnara-host";

export default async function (ctx: any) {
    const act = (ctx.act ?? process.env.H232_ACT) as string;
    const out: Record<string, unknown> = { act };
    const commands: string[] = [];
    out.commands = commands;
    ctx.piEnvA ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pa);
    if (!ctx.ocTalkA) {
        ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc`), ctx.dataDir, ctx.pa);
        ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
        ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    }
    const env = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: ctx.dataDir, HOME: join(ctx.S, `${ctx.root}-home`) };
    const host = (...args: string[]) => {
        const run = spawnSync(HOST, args, { encoding: "utf8", env, timeout: 120_000 });
        commands.push(`$ eidnara-host ${args.join(" ")}\nstdout: ${run.stdout.trim()}\nstderr: ${run.stderr.trim()}\nexit=${run.status}`);
        return run;
    };
    // Every memory of the project whose text holds a word, by harness.
    const memories = async () => {
        const rows = await kernelRows(ctx.host, { project_root: ctx.pa, harness: "pi", session: "h232-act" });
        const found: Record<string, Array<{ id: string; summary: string; labeled: boolean; rule: boolean }>> = { P: [], O: [] };
        for (const row of rows) {
            const summary = String(row.decision?.payload?.summary ?? "");
            if (row.object?.domain_id !== "memory" || row.decision == null) continue;
            for (const h of ["P", "O"] as const) {
                if (!summary.includes(plan.WORD[h])) continue;
                (found[h] as any[]).push({ id: row.object.object_id, summary: summary.slice(0, 120), labeled: row.labeled === true, rule: summary.startsWith("User stated: No, always") && row.labeled === false });
            }
        }
        return found;
    };
    if (process.env.H232_ACT_AFTER_CURRENT) {
        // The act waits until the copy's own rebuild is over, so that the seed and the family are of before the act.
        const { waitForSearchCaughtUp } = await import("/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host");
        out.searchBeforeAct = await waitForSearchCaughtUp(ctx.host, ctx.pa, "h232-act", 240_000).then((status: any) => status.record, (error: unknown) => String(error).slice(0, 300));
    }
    const before = await memories();
    out.memoriesBefore = before;
    const rule = (h: "P" | "O") => (before[h] as any[]).find((memory) => memory.rule)?.id as string | undefined;
    const searchCurrent = async () => {
        for (let attempt = 0; attempt < Number(process.env.H232_SEARCH_POLLS ?? 60); attempt += 1) {
            const status = host("search", "status");
            if (/"state":"current"/.test(status.stdout) || /state.{0,6}current/.test(status.stdout)) return true;
            await Bun.sleep(2000);
        }
        return false;
    };
    const erase = async (key: string) => {
        for (let attempt = 0; attempt < 6; attempt += 1) {
            const run = host("workspace", "erase-record", "--workspace", "w1", "--directory", ctx.pa, "--key", key, "--operator", "h232-seat");
            if (run.status === 0) return "done";
            if (run.stdout.includes("search_projection")) {
                host("search", "rebuild");
                await searchCurrent();
            } else await Bun.sleep(3000);
        }
        return "not done";
    };
    const deleteSessions = async () => {
        const listed = await ctx.ocTalkA.client.session.list({ query: { directory: ctx.pa } });
        const sessions = (listed.data ?? []) as any[];
        const deleted: string[] = [];
        for (const session of sessions) {
            const answer = await ctx.ocTalkA.client.session.delete({ path: { id: session.id } });
            deleted.push(`${session.id} ${String(session.title).slice(0, 60)}: ${JSON.stringify(answer.data ?? answer.error).slice(0, 120)}`);
        }
        out.ocDeleted = deleted;
        const dir = join(ctx.piEnvA.agentDir, "sessions");
        const removed: string[] = [];
        for (const project of readdirSync(dir)) {
            for (const file of readdirSync(join(dir, project))) {
                rmSync(join(dir, project, file));
                removed.push(file);
            }
        }
        out.piSessionFilesRemoved = removed;
        await Bun.sleep(8000);
    };
    if (act === "correct" || act === "supersede") {
        const piTalkC = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
        ctx.piTalkC = piTalkC;
        const pi = await piTalkC.open();
        const oc = await ctx.ocTalkA.open();
        if (act === "supersede") {
            out.piStale = (await piTalkC.command(`/eidnara-memory-mark mark_stale ${rule("P")} --yes`)).said;
            out.ocStale = await ctx.ocTalkA.command("eidnara-memory-mark", `mark_stale ${rule("O")} --yes`);
        }
        await piTalkC.prompt(act === "correct" ? plan.actCorrection("P") : plan.actNewer("P"));
        await ctx.ocTalkA.prompt(act === "correct" ? plan.actCorrection("O") : plan.actNewer("O"));
        out.piCapture = await settle(piTalkC, pi, 180_000);
        out.ocCapture = await settle(ctx.ocTalkA, oc, 180_000);
        out.piSaid = [...piTalkC.said].slice(-6);
        await piTalkC.close();
        try {
            out.reviewDrain = await ctx.host.reviewDrain(300_000);
        } catch (error) {
            out.reviewDrain = `failed: ${String(error).slice(0, 300)}`;
        }
    } else if (act === "expire") {
        const waitMs = Number(process.env.H232_EXPIRE_WAIT_MS ?? 150_000);
        await Bun.sleep(waitMs);
        out.waitedMs = waitMs;
    } else if (act === "erase-rule") {
        out.erased = { P: await erase(rule("P") as string), O: await erase(rule("O") as string) };
    } else if (act === "erase-all" || act === "everything") {
        const erased: Record<string, string> = {};
        for (const h of ["P", "O"] as const) for (const memory of before[h] as any[]) erased[memory.id] = await erase(memory.id);
        out.erased = erased;
        if (act === "everything") {
            host("workspace", "delete-memory", "--workspace", "w1", "--directory", ctx.pa, "--operator", "h232-seat");
            await deleteSessions();
            host("workspace", "delete-memory", "--workspace", "w1", "--directory", ctx.pa, "--operator", "h232-seat");
        }
    } else if (act === "delete-memory") {
        for (let attempt = 0; attempt < 6; attempt += 1) {
            const run = host("workspace", "delete-memory", "--workspace", "w1", "--directory", ctx.pa, "--operator", "h232-seat");
            if (run.status === 0) break;
            if (run.stdout.includes("search_projection")) {
                host("search", "rebuild");
                await searchCurrent();
            } else await Bun.sleep(3000);
        }
    } else if (act === "reject") {
        const piTalkC = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
        ctx.piTalkC = piTalkC;
        await piTalkC.open();
        await ctx.ocTalkA.open();
        out.piReject = (await piTalkC.command(`/eidnara-memory-mark explicit_reject ${rule("P")} --yes`)).said;
        out.ocReject = await ctx.ocTalkA.command("eidnara-memory-mark", `explicit_reject ${rule("O")} --yes`);
        await piTalkC.close();
    } else if (act === "session-delete") {
        await deleteSessions();
    } else if (act === "rebuild") {
        host("search", "status");
        host("search", "rebuild");
        out.current = await searchCurrent();
    }
    out.memoriesAfter = await memories();
    out.hostLogTail = ctx.host.hostLog().slice(-3000);
    out.at = new Date().toISOString();
    return out;
}
