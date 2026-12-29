// o10-open: a session of each harness that is open through an act. One typed turn ahead of the act (the block
// stands in the scripted model's request log), the act (H232_OPEN_ACT: erase-rule by `eidnara-host workspace
// erase-record`, or reject by `/eidnara-memory-mark explicit_reject` in a second session), then two typed turns
// behind it in the sessions that stayed open.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { kernelRows, mkOcEnv, mkPiEnv, opencodeTalk, piTalk, startOpencode } from "/home/tsw/research/outside/lab/src/lib.ts";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";
import { waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

const HOST = "/data/tsw/checkout/target/release/eidnara-host";

export default async function (ctx: any) {
    const act = process.env.H232_OPEN_ACT as string;
    const out: Record<string, unknown> = { act };
    const commands: string[] = [];
    out.commands = commands;
    ctx.piEnvA ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pa);
    if (!ctx.ocTalkA) {
        ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc`), ctx.dataDir, ctx.pa);
        ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
        ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    }
    if (process.env.H232_SEARCH_MANIFEST) out.searchBefore = await waitForSearchCaughtUp(ctx.host, ctx.pa, "h232-open", 240_000).then((status: any) => status.record?.state, (error: unknown) => String(error).slice(0, 200));
    const env = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: ctx.dataDir, HOME: join(ctx.S, `${ctx.root}-home`) };
    const host = (...args: string[]) => {
        const run = spawnSync(HOST, args, { encoding: "utf8", env, timeout: 120_000 });
        commands.push(`$ eidnara-host ${args.join(" ")}\nstdout: ${run.stdout.trim()}\nexit=${run.status}`);
        return run;
    };
    const rows = await kernelRows(ctx.host, { project_root: ctx.pa, harness: "pi", session: "h232-open" });
    const rule = (h: "P" | "O") =>
        rows.find((row: any) => row.object?.domain_id === "memory" && row.labeled === false && String(row.decision?.payload?.summary ?? "").startsWith("User stated: No, always") && String(row.decision?.payload?.summary).includes(plan.WORD[h]))?.object?.object_id as string;
    out.rules = { P: rule("P"), O: rule("O") };
    const open = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    ctx.piTalkC = open;
    const pi = await open.open();
    await open.prompt("An open session (pi), turn 1: how do we ship the monthly figures?");
    const oc = await ctx.ocTalkA.open();
    await ctx.ocTalkA.prompt("An open session (oc), turn 1: where do we keep the yearly figures?");
    out.sessions = { pi, oc };
    if (act === "erase-rule") {
        for (const h of ["P", "O"] as const) {
            for (let attempt = 0; attempt < 6; attempt += 1) {
                const run = host("workspace", "erase-record", "--workspace", "w1", "--directory", ctx.pa, "--key", rule(h), "--operator", "h232-seat");
                if (run.status === 0) break;
                if (run.stdout.includes("search_projection")) {
                    host("search", "rebuild");
                    for (let poll = 0; poll < 60; poll += 1) {
                        if (/"state":"current"/.test(host("search", "status").stdout)) break;
                        await Bun.sleep(2000);
                    }
                } else await Bun.sleep(3000);
            }
        }
    } else if (act === "reject") {
        const second = piTalk(ctx.product.peers, mkPiEnv(join(ctx.S, `${ctx.root}-pi2`), ctx.pa), ctx.host);
        await second.open();
        out.rejectP = (await second.command(`/eidnara-memory-mark explicit_reject ${rule("P")} --yes`)).said.join("\n").slice(0, 300);
        out.rejectO = (await second.command(`/eidnara-memory-mark explicit_reject ${rule("O")} --yes`)).said.join("\n").slice(0, 300);
        await second.close();
    }
    out.actAt = new Date().toISOString();
    for (const turn of [2, 3]) {
        await open.prompt(`An open session (pi), turn ${turn}: and what is next on the list?`);
        await ctx.ocTalkA.prompt(`An open session (oc), turn ${turn}: and what is next on the list?`);
    }
    out.piSaid = [...open.said].slice(-6);
    await open.close();
    out.at = new Date().toISOString();
    return out;
}
