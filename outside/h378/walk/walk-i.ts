// Seat h378 (use, usability; O5.3), walk I: history advances while the answer box is open. A session under
// pressure; the agent asks through the `question` tool, and the person leaves the box open until a fold of the older
// turns has been published, then types the rule. What the request behind the answer holds (the question, the answer,
// the new summary), what the passes say, and whether memory reads the answer. With H378_WRAPUP=1 the person also
// runs `/eidnara-wrapup 2` from a second client while the box is open.
import { blockOf, lastTyped, results as toolResults, S } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const QUESTION = "What is left to do here?";
const g = await ground(process.env.H378_NAME ?? `walk-i${process.env.H378_WRAPUP === "1" ? "-wrapup" : ""}`, {}, (_caller, body) => {
    void lastTyped(body);
    return undefined;
});
let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open();
    const s = sitting;
    say("session", s.sessionId);
    await g.awake(s);
    const ballast = (words: number) => Array.from({ length: words }, (_, index) => `filler${index}`).join(" ");
    for (let turn = 1; turn <= 4; turn++) {
        g.peer.conversationInputTokens = 2_500 * turn;
        await s.prompt(`Early turn ${turn}: ${ballast(1_500)}`);
    }
    await s.prompt(S.c11);
    const before = g.store.summaries(s.sessionId).length;
    g.peer.conversationInputTokens = 17_000;
    const waited: Record<string, unknown> = { summariesBefore: before };
    const started = Date.now();
    const shown = await s.promptAsked(`Go on with cell c12 and ask me what you need. ${ballast(60)}`, async () => {
        // The box stays open until a fold has been published, 120 s at most.
        if (process.env.H378_WRAPUP === "1") waited.wrapup = await Promise.race([s.command("eidnara-wrapup", "2"), Bun.sleep(20_000).then(() => "(the command had not answered within 20 s)")]);
        for (const end = Date.now() + 120_000; Date.now() < end; await Bun.sleep(1_000)) if (g.store.summaries(s.sessionId).length > before) break;
        waited.summariesAtTheAnswer = g.store.summaries(s.sessionId).length;
        waited.boxOpenForMs = Date.now() - started;
        await Bun.sleep(2_000);
        return [[S.c12]];
    });
    g.save("shown.json", shown);
    g.save("waited.json", waited);
    say("the box was open for", waited.boxOpenForMs, "ms; summaries", before, "->", waited.summariesAtTheAnswer);
    const behind = g.conversations().findLast((raw) => toolResults(raw.body).some((text) => text.includes("wallaby-1013")));
    g.save("request-behind-the-answer.json", behind?.body ?? "(no request held the answer)");
    await g.read(s, 8, "behind the answer");
    await s.prompt(QUESTION);
    const next = g.lastConversation(QUESTION)?.body;
    g.save("request-next-turn.json", next);
    g.dump("s1");
    const count = (body: unknown, word: string) => JSON.stringify(body ?? "").split(word).length - 1;
    const shape = (body: unknown) =>
        // biome-ignore lint/suspicious/noExplicitAny: a request as it came
        ((body as any)?.messages ?? []).map((message: any) =>
            `${message.role}: ${(message.content ?? [])
                // biome-ignore lint/suspicious/noExplicitAny: a request as it came
                .map((part: any) => (part.text ? `text ${JSON.stringify(part.text.slice(0, 70))}` : part.toolUse ? `toolUse ${part.toolUse.name}` : part.toolResult ? `toolResult ${JSON.stringify(JSON.stringify(part.toolResult.content).slice(0, 90))}` : "other"))
                .join(" | ")}`,
        );
    const rows = [
        { request: "behind the answer", sessionHistory: count(behind?.body, "<session-history>\\n##") + count(behind?.body, "have no summary here"), question: count(behind?.body, "What should I do before a merge?"), answer: count(behind?.body, "wallaby-1013"), typedRule: count(behind?.body, "taipan-1012"), block: blockOf(behind?.body).split("\n").filter((row) => row.includes("User stated")) },
        { request: "the next turn", sessionHistory: count(next, "<session-history>\\n##") + count(next, "have no summary here"), question: count(next, "What should I do before a merge?"), answer: count(next, "wallaby-1013"), typedRule: count(next, "taipan-1012"), block: blockOf(next).split("\n").filter((row) => row.includes("User stated")) },
    ];
    g.save("table.json", rows);
    g.save("shape-behind-the-answer.txt", shape(behind?.body).join("\n"));
    g.save("shape-next-turn.txt", shape(next).join("\n"));
    for (const row of rows) console.log(JSON.stringify(row));
    g.save("list.txt", await g.list(s, "after"));
    g.save("status.txt", await s.command("eidnara-status", ""));
    g.save("told.json", s.told);
    g.save("passes.txt", s.log().split("\n").filter((row) => row.includes("fact pass") || row.includes("rust pass: decision")).map((row) => row.slice(0, 420)).join("\n"));
    await s.close();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    await g.end(sitting);
}
