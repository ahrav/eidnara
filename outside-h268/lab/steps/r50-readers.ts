// r50-readers: what every surface gives now (after seat h232's step of the same name). A new Pi session and a new
// OpenCode session of project A each type one question (the block stands in the scripted model's request log under
// this step's phase), have the agent search memory nine times and read its notes back, and ask for the list's pages;
// the two folded sessions P1 and O1 are opened again and asked one question and one search (the fold's summaries as
// the model is given them); a new Pi session of project B asks and searches; then a Find and a Read of each result
// through `eidnara-host gateway` under contract versions 1 and 2, and the search projection's own status.
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { mkOcEnv, mkPiEnv, opencodeTalk, PeerLog, piTalk, startOpencode } from "/home/tsw/research/outside/h268/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/h268/lab/src/plan.ts";
import { settle } from "/home/tsw/research/outside/h268/lab/src/week.ts";
import { searchLifecycleStatus, waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

const HOST = "/data/tsw/checkout/target/release/eidnara-host";

function sessionFile(agentDir: string, sessionId: string): string | undefined {
    const dir = join(agentDir, "sessions");
    if (!existsSync(dir)) return undefined;
    for (const project of readdirSync(dir)) for (const file of readdirSync(join(dir, project))) if (file.includes(sessionId)) return join(dir, project, file);
    return undefined;
}

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const tag = "rd";
    const sessions = ctx.sessions ?? JSON.parse(readFileSync(join(ctx.S, "week-sessions.json"), "utf8"));
    out.sessions = sessions;
    const attempt = async (name: string, act: () => Promise<unknown>) => {
        const started = Date.now();
        try {
            out[name] = await act();
        } catch (error) {
            out[name] = { error: String(error).slice(0, 1200) };
        }
        out[`${name}Ms`] = Date.now() - started;
    };
    const env = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: ctx.dataDir, HOME: join(ctx.S, `${ctx.root}-home`) };
    const hostStatus = () => {
        const run = spawnSync(HOST, ["search", "status"], { encoding: "utf8", env, timeout: 60_000 });
        return `stdout: ${run.stdout.trim()} stderr: ${run.stderr.trim()} exit=${run.status}`;
    };
    out.searchStatusAtStart = hostStatus();
    ctx.piEnvA ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pa);
    if (!ctx.ocTalkA) {
        ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc`), ctx.dataDir, ctx.pa);
        ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
        ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    }
    // Pi, a new session of project A
    await attempt("pi", async () => {
        PeerLog.phase = "rd:pi-new";
        const talk = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
        ctx.piTalkB = talk;
        const pi = await talk.open();
        const result: Record<string, unknown> = { sessionId: pi };
        try {
            result.search = await waitForSearchCaughtUp(ctx.host, ctx.pa, pi, Number(process.env.H268_SEARCH_WAIT_MS ?? 240_000));
        } catch (error) {
            result.search = `not caught up: ${String(error).slice(0, 700)}`;
        }
        result.searchStatusBeforeRead = hostStatus();
        await talk.prompt(plan.question("P", tag));
        for (const query of plan.searchQueries("P")) await talk.prompt(plan.searchLine(query));
        await talk.prompt("Read your notes back to me.");
        const lists: Record<string, unknown> = {};
        for (const ask of ["list", "list 2", "list 3", "list 4", "list 5", "list 6", "list 7", "list 8", `list ${plan.valueOf(1)}`, `list ${plan.CORRECTED[1]}`, `list ${plan.valueOf(4)}`, `list ${plan.valueOf(3)}`])
            lists[ask] = (await talk.command(`/eidnara-memory-mark ${ask}`)).said;
        result.lists = lists;
        result.status = (await talk.command("/eidnara-status")).said;
        result.capture = await settle(talk, pi, 20_000);
        result.said = [...talk.said].filter((line: string) => line.startsWith("[notify")).slice(0, 20);
        ctx.lastPiSession = pi;
        await talk.close();
        return result;
    });
    // Pi, the folded session P1 opened again by its file
    await attempt("piFolded", async () => {
        PeerLog.phase = "rd:pi-folded";
        const file = sessionFile(ctx.piEnvA.agentDir, sessions.P1);
        if (!file) return { error: `no session file of ${sessions.P1}` };
        const talk = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
        ctx.piTalkC = talk;
        const pi = await talk.open(file);
        await talk.prompt(plan.foldedQuestion("P", tag));
        await talk.prompt(plan.searchLine("work log afternoon"));
        const status = await ctx.host.contextRequest(talk.identity(pi), { method: "session.status", session_id: pi }).catch((error: unknown) => String(error).slice(0, 300));
        const result = { file, sessionId: pi, same: pi === sessions.P1, status, said: [...talk.said].slice(0, 20) };
        await talk.close();
        return result;
    });
    // OpenCode, a new session of project A
    await attempt("oc", async () => {
        PeerLog.phase = "rd:oc-new";
        const oc = await ctx.ocTalkA.open();
        const result: Record<string, unknown> = { sessionId: oc };
        await ctx.ocTalkA.prompt(plan.question("O", tag));
        for (const query of plan.searchQueries("O")) await ctx.ocTalkA.prompt(plan.searchLine(query));
        await ctx.ocTalkA.prompt("Read your notes back to me.");
        const lists: Record<string, unknown> = {};
        for (const ask of ["list", "list 2", "list 3", "list 4", "list 5", "list 6", "list 7", "list 8", `list ${plan.valueOf(16)}`, `list ${plan.CORRECTED[16]}`, `list ${plan.valueOf(19)}`, `list ${plan.valueOf(18)}`])
            lists[ask] = await ctx.ocTalkA.command("eidnara-memory-mark", ask);
        result.lists = lists;
        result.status = await ctx.ocTalkA.command("eidnara-status", "");
        result.capture = await settle(ctx.ocTalkA, oc, 20_000);
        ctx.lastOcSession = oc;
        return result;
    });
    // OpenCode, the folded session O1 gone on with
    await attempt("ocFolded", async () => {
        PeerLog.phase = "rd:oc-folded";
        ctx.ocTalkA.use(sessions.O1);
        await ctx.ocTalkA.prompt(plan.foldedQuestion("O", tag));
        await ctx.ocTalkA.prompt(plan.searchLine("work log afternoon"));
        const status = await ctx.host.contextRequest(ctx.ocTalkA.identity(sessions.O1), { method: "session.status", session_id: sessions.O1 }).catch((error: unknown) => String(error).slice(0, 300));
        return { sessionId: sessions.O1, status };
    });
    // Pi, a new session of project B (whose memory was deleted)
    await attempt("piB", async () => {
        PeerLog.phase = "rd:pi-b";
        ctx.piEnvB ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pb);
        const talk = piTalk(ctx.product.peers, ctx.piEnvB, ctx.host);
        const pi = await talk.open();
        await talk.prompt(plan.question("P", `${tag}-b`));
        await talk.prompt(plan.searchLine(`${plan.B_VALUES[0]} relay`));
        const list = (await talk.command("/eidnara-memory-mark list")).said;
        await talk.close();
        return { sessionId: pi, list };
    });
    PeerLog.phase = "rd:gateway";
    for (const version of ["1", "2"]) {
        const run = spawnSync("bun", ["/home/tsw/research/outside/h268/tools/gateway.ts", ctx.dataDir, ctx.pa, version, ...plan.gatewayQueries()], { encoding: "utf8", timeout: 180_000 });
        out[`gateway-v${version}`] = run.stdout.split("\n").filter((line) => line.length > 0 && !line.startsWith('{"stderr"'));
        if (run.status !== 0) out[`gateway-v${version}-exit`] = `${run.status} ${run.stderr.slice(-400)}`;
    }
    const runB = spawnSync("bun", ["/home/tsw/research/outside/h268/tools/gateway.ts", ctx.dataDir, ctx.pb, "2", plan.B_VALUES[0] as string, "report through relay"], { encoding: "utf8", timeout: 120_000 });
    out["gateway-b"] = runB.stdout.split("\n").filter((line) => line.length > 0 && !line.startsWith('{"stderr"'));
    out.searchStatus = await searchLifecycleStatus(ctx.host.connectionFile, ctx.pa, ctx.lastPiSession ?? "h268-rd").catch((error: unknown) => String(error).slice(0, 300));
    out.searchStatusAtEnd = hostStatus();
    out.hostLogTail = ctx.host.hostLog().slice(-6000);
    out.at = new Date().toISOString();
    return out;
}
