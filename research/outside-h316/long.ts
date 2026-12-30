/**
 * A long session that goes on across a return: one in Pi and one in OpenCode, each talked until Eidnara has summaries,
 * the store copied, the sessions talked on, and the copy put back under them.
 *   bun ~/research/outside/long.ts talk|more|resume NAME
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as L from "./lib.ts";

const phase = process.argv[2] ?? "";
const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const LITTLE = 3_000;
const FULL = 27_000;
const BALLAST = "ballast words ".repeat(400);
const idsFile = join(L.S, "snap", "long-ids.json");
const ids: Record<string, { id: string; file: string }> = existsSync(idsFile) ? JSON.parse(readFileSync(idsFile, "utf8")) : {};
const mark = (who: string, turn: number) => `qz${who}turn${String(turn).padStart(2, "0")}`;
const seen = (who: string, text: string): string => {
    const turns: number[] = [];
    for (let turn = 1; turn <= 20; turn += 1) if (text.includes(mark(who, turn))) turns.push(turn);
    return turns.join(",");
};
const w = await L.world();
L.scriptCaptures(w);
const turnsOf = async (terminal: L.Terminal, who: string, from: number, to: number, pause: number): Promise<void> => {
    for (let turn = from; turn <= to; turn += 1) {
        await terminal.prompt(`Step ${mark(who, turn)} of the work: ${BALLAST}`);
        if (pause) await Bun.sleep(pause);
    }
};
const settle = async (terminal: L.Terminal, least: number): Promise<number> => {
    try {
        await L.waitFor("summaries", () => (L.store.summaries(terminal.sessionId).length >= least && L.store.queue(terminal.sessionId).waiting === 0) || undefined, 90_000, terminal.log);
    } catch {
        // The count below says what stands.
    }
    return L.store.summaries(terminal.sessionId).length;
};
try {
    for (const [who, harness] of [["l", "pi"], ["m", "opencode"]] as const) {
        w.peer.conversationInputTokens = LITTLE;
        if (phase === "talk") {
            const terminal = harness === "pi" ? await L.openPi(w, "alpha") : await L.openOc(w, "alpha");
            ids[who] = { id: terminal.sessionId, file: terminal.session };
            await terminal.prompt(`Good morning, qzlong${who}.`);
            await Bun.sleep(3_000);
            await turnsOf(terminal, who, 1, 6, 0);
            w.peer.conversationInputTokens = FULL;
            await turnsOf(terminal, who, 7, 9, 8_000);
            say(`${harness} ${terminal.sessionId}: nine steps, summaries ${await settle(terminal, 1)}; told ${JSON.stringify(terminal.told)}`);
            await terminal.quit();
        } else if (phase === "more") {
            const terminal = harness === "pi" ? await L.openPi(w, "alpha", ids[who]?.file) : await L.openOc(w, "alpha", ids[who]?.id);
            const before = L.store.summaries(terminal.sessionId).length;
            w.peer.conversationInputTokens = FULL;
            await turnsOf(terminal, who, 10, 15, 8_000);
            say(`${harness} ${terminal.sessionId}: six more steps, summaries ${before} -> ${await settle(terminal, before + 1)}; told ${JSON.stringify(terminal.told)}`);
            await terminal.quit();
        } else {
            const terminal = harness === "pi" ? await L.openPi(w, "alpha", ids[who]?.file) : await L.openOc(w, "alpha", ids[who]?.id);
            const before = L.store.summaries(terminal.sessionId).length;
            w.peer.conversationInputTokens = FULL;
            await terminal.prompt(`And now ${mark(who, 16)}, what was the first step?`);
            const first = L.lastConversation(w);
            await Bun.sleep(8_000);
            await terminal.prompt(`And ${mark(who, 17)}, the last one?`);
            const second = L.lastConversation(w);
            const after = await settle(terminal, before + 1);
            say(`${process.argv[3]} ${harness}: summaries in the store before ${before}, behind two requests ${after}; first request ${first.length} chars, steps in it ${seen(who, first)}; second request ${second.length} chars, steps ${seen(who, second)}; told ${JSON.stringify(terminal.told)}`);
            await terminal.quit();
        }
        say(`stop: ${(await L.stopDaemon()).slice(0, 50)}`);
    }
    writeFileSync(idsFile, JSON.stringify(ids, null, 2));
} catch (error) {
    console.log(`NOT READ: ${error}`);
    console.log(`stop: ${await L.stopDaemon()}`);
} finally {
    await w.close();
}
process.exit(0);
