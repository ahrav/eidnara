import { spawn } from "node:child_process";
import { join } from "node:path";
import { childEnv, PI_CLI } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import { runScriptedPiToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-pi-tool-call";
import { kernelRows, typeAll } from "/home/tsw/research/outside/lab/lib.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const ids = ctx.ids;
    // a correction by the agent's tool, in Pi
    out.revise = await runScriptedPiToolCall(ctx.piToolA, "eidnara_memory", { action: "revise", objectId: ids.O3, content: "The agent noted that the ashby store refuses a row above 128 KiB.", category: "CONSTRAINTS" });
    // an archive by the agent's tool
    out.archive = await runScriptedPiToolCall(ctx.piToolA, "eidnara_memory", { action: "archive", objectId: ids.O5, reason: "the schema was renamed" });
    // a correction the user types, in OpenCode
    const typed = "Correction: the weekly tindal digest goes to the list ravel-digest, not ravel-notes.";
    ctx.product.peers.live.captures = [...ctx.product.peers.live.captures, { category: "CONFIG_VALUES", quote: typed, replacesContaining: "ravel-notes" }];
    out.typed = await typeAll(ctx.ocTalkA, [typed]);
    await Bun.sleep(3000);
    const pa = join(ctx.S, "pa");
    const rows = (await kernelRows(ctx.host1, { project_root: pa, harness: "pi", session: "h181-lookup-2" })) as any[];
    const idOf = (needle: string) => rows.find((row) => row.object?.domain_id === "memory" && String(row.decision?.payload?.summary).includes(needle))?.object?.object_id as string | undefined;
    ids.eraseAfterMove = idOf("sorrel worker on a Friday");
    ids.staleAfterMove = idOf("ibsen team owns the calder topic");
    ids.digestNow = idOf("ravel-digest");
    const env = { ...ctx.piEnvA, baseDir: join(ctx.S, "pit-a"), configDir: join(ctx.S, "pit-a", "config"), dataDir: join(ctx.S, "pit-a", "data"), cacheDir: join(ctx.S, "pit-a", "cache"), agentDir: join(ctx.S, "pit-a", ".pi", "agent"), pluginDir: join(ctx.S, "pit-a", ".pi", "agent", "extensions", "eidnara-pi") };
    const printed = (command: string) =>
        new Promise<string>((resolve) => {
            const child = spawn("node", [PI_CLI as string, "--no-extensions", "--extension", env.pluginDir, "--no-skills", "--no-prompt-templates", "--no-themes", "--model", "anthropic/claude-haiku-4-5", "--api-key", "test-key-not-real", "-p", command], { cwd: env.workdir, env: childEnv(env), stdio: ["ignore", "pipe", "pipe"] });
            let text = "";
            child.stdout.on("data", (chunk) => (text += String(chunk)));
            child.stderr.on("data", (chunk) => (text += String(chunk)));
            const timer = setTimeout(() => child.kill("SIGKILL"), 60_000);
            child.once("close", () => {
                clearTimeout(timer);
                resolve(text);
            });
        });
    out.stale = await printed(`/eidnara-memory-mark mark_stale ${ids.staleAfterMove} --yes`);
    out.ids = { eraseAfterMove: ids.eraseAfterMove, staleAfterMove: ids.staleAfterMove, digestNow: ids.digestNow };
    return out;
}
