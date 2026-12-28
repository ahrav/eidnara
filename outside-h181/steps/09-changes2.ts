import { spawn } from "node:child_process";
import { join } from "node:path";
import { childEnv, PI_CLI } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import { kernelRows, mkPiEnv } from "/home/tsw/research/outside/lab/lib.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const ids = ctx.ids;
    const pa = join(ctx.S, "pa");
    const identity = { project_root: pa, harness: "opencode", session: "h181-lookup-3" };
    out.status = await ctx.host1.contextRequest(identity, { method: "memory.capture.status", session_id: "h181-lookup-3" });
    const rows = (await kernelRows(ctx.host1, { project_root: pa, harness: "pi", session: "h181-lookup-2" })) as any[];
    const idOf = (needle: string) => rows.find((row) => row.object?.domain_id === "memory" && String(row.decision?.payload?.summary).includes(needle))?.object?.object_id as string | undefined;
    ids.eraseAfterMove = idOf("sorrel worker on a Friday");
    ids.staleAfterMove = idOf("ibsen team owns the calder topic");
    ids.digestNow = idOf("ravel-digest");
    ids.ashbyNow = idOf("128 KiB");
    const env = mkPiEnv(join(ctx.S, "pit-a"), pa);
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
    out.ids = { eraseAfterMove: ids.eraseAfterMove, staleAfterMove: ids.staleAfterMove, digestNow: ids.digestNow, ashbyNow: ids.ashbyNow };
    return out;
}
