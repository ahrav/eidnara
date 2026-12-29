// f60-refold: the two folded sessions P1 and O1 are gone on with until Eidnara folds them again (or 150 s pass):
// one turn that the model reports as near its limit, one short one, then the wait for a published history segment,
// and one more turn whose request shows what the model is given then. The session's status before and after.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { mkOcEnv, mkPiEnv, opencodeTalk, PeerLog, piTalk, startOpencode, waitFor } from "/home/tsw/research/outside/h268/lab/src/lib.ts";

function sessionFile(agentDir: string, sessionId: string): string | undefined {
    const dir = join(agentDir, "sessions");
    if (!existsSync(dir)) return undefined;
    for (const project of readdirSync(dir)) for (const file of readdirSync(join(dir, project))) if (file.includes(sessionId)) return join(dir, project, file);
    return undefined;
}

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const sessions = ctx.sessions ?? JSON.parse(readFileSync(join(ctx.S, "week-sessions.json"), "utf8"));
    const live = ctx.product.peers.live;
    ctx.piEnvA ??= mkPiEnv(join(ctx.S, `${ctx.root}-pi`), ctx.pa);
    if (!ctx.ocTalkA) {
        ctx.ocEnvA = mkOcEnv(join(ctx.S, `${ctx.root}-oc`), ctx.dataDir, ctx.pa);
        ctx.opencode1 = await startOpencode(ctx, ctx.ocEnvA, ctx.host);
        ctx.ocTalkA = await opencodeTalk(ctx.product.peers, ctx.ocEnvA, ctx.host, ctx.opencode1);
    }
    const status = (talk: any, id: string) =>
        ctx.host.contextRequest(talk.identity(id), { method: "session.status", session_id: id }).then(
            (answer: any) => ({ history_segment_count: answer.history_segment_count, summarizer: answer.history_summarizer?.counters }),
            (error: unknown) => String(error).slice(0, 300),
        );
    const refold = async (name: string, talk: any, id: string) => {
        const result: Record<string, unknown> = { before: await status(talk, id) };
        PeerLog.phase = `rf:${name}-first`;
        live.conversationInputTokens = 500;
        await talk.prompt(`Back at the desk (${name}): where were we?`);
        result.afterFirst = await status(talk, id);
        PeerLog.phase = `rf:${name}-fill`;
        live.conversationInputTokens = 27_000;
        await talk.prompt(`Work log 12 of the ${name} evening: ${"ballast words ".repeat(400)}`);
        live.conversationInputTokens = 500;
        await talk.prompt(`A short question of the ${name} evening: where were we?`);
        const started = Date.now();
        try {
            result.folded = await waitFor("a published history segment", async () => {
                const now: any = await status(talk, id);
                return Number(now.history_segment_count ?? 0) > 0 ? now : undefined;
            }, 150_000, () => "");
        } catch (error) {
            result.folded = `no segment within 150 s: ${String(error).slice(0, 200)}`;
        }
        result.waitedMs = Date.now() - started;
        PeerLog.phase = `rf:${name}-after`;
        await talk.prompt(`After the second fold (${name}): what is left to do here?`);
        live.conversationInputTokens = 10;
        result.after = await status(talk, id);
        return result;
    };
    const file = sessionFile(ctx.piEnvA.agentDir, sessions.P1);
    const pi = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    ctx.piTalkC = pi;
    const piId = await pi.open(file);
    out.pi = await refold("pi", pi, piId).catch((error: unknown) => ({ error: String(error).slice(0, 600) }));
    out.piSaid = [...pi.said].slice(0, 12);
    await pi.close();
    ctx.ocTalkA.use(sessions.O1);
    out.oc = await refold("oc", ctx.ocTalkA, sessions.O1).catch((error: unknown) => ({ error: String(error).slice(0, 600) }));
    out.hostLog = String(ctx.host.hostLog()).split("\n").filter((line: string) => /history_summarizer/.test(line)).slice(-8).map((line: string) => line.slice(0, 300));
    return out;
}
