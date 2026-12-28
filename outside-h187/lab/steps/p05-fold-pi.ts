// p05-fold-pi: a fold of a long Pi session (kind 5 on Pi), then the person removes Pi's session file. What Pi's own
// session file held of the fold, and what the store keeps behind the removal.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { mkPiEnv, piTalk, waitFor } from "@LAB@/lib.ts";

export default async function (ctx: any) {
    const live = ctx.product.peers.live;
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    const talk = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const sessionId = await talk.open();
    const identity = talk.identity(sessionId);
    await talk.prompt("h187foldfirstpi000 the first task of this session is to tidy the fenwick console.");
    live.conversationInputTokens = 3_000;
    for (let turn = 1; turn <= 10; turn += 1) await talk.prompt(`history turn ${turn} of h187foldpi${String(turn).padStart(3, "0")}: ${"ballast words ".repeat(400)}`);
    live.conversationInputTokens = 27_000;
    await talk.prompt(`history trigger of h187foldtrigpi: ${"ballast words ".repeat(400)}`);
    live.conversationInputTokens = 500;
    await talk.prompt("history follow-up of h187foldafterpi");
    let status: any;
    try {
        status = await waitFor(
            "a published history segment",
            async () => {
                const status = await talk.host.contextRequest(identity, { method: "session.status", session_id: sessionId });
                return Number(status.history_segment_count ?? 0) > 0 ? status : undefined;
            },
            150_000,
            () => "",
        );
    } catch (error) {
        await talk.close();
        return { sessionId, error: String(error).slice(0, 300) };
    }
    await talk.prompt("after the fold of h187foldlastpi: what is left to do here?");
    await talk.close();
    const found = spawnSync("grep", ["-rlc", "h187foldfirstpi000", ctx.piEnvA.agentDir], { encoding: "utf8" });
    const files = found.stdout.split("\n").filter((line) => line.length > 0);
    const inFile: Record<string, string> = {};
    for (const file of files) {
        const count = spawnSync("grep", ["-o", "-c", "h187foldpi0", file], { encoding: "utf8" }).stdout.trim();
        const summary = spawnSync("grep", ["-c", "history_segment\\|messages 1 to", file], { encoding: "utf8" }).stdout.trim();
        inFile[file] = `lines with h187foldpi0: ${count}; lines that look like a fold: ${summary}`;
        spawnSync("rm", ["-f", file]);
    }
    await Bun.sleep(3000);
    return { sessionId, segments: status.history_segment_count, piSessionFilesRemoved: inFile };
}
