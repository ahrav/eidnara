// Seat h378 (use, usability; O5.3), walk D: "No, and here is why": the person refuses a tool call at OpenCode's
// permission question and types what the agent should do in place of it (OpenCode 1.19.6: Reject, then a line of
// feedback; POST /permission/<id>/reply {"reply":"reject","message":"..."}). The README's line 14 reads "an answer
// that you type when the agent asks you something [...] count as your words too". What memory, the next session's
// block and a fold's transcript hold of the typed line. `permission: {"bash": "ask"}` is the person's own setting.
import { blockOf, lastTyped, results as toolResults, S } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const QUESTION = "What is left to do here?";
const FEEDBACK = S.c13;
const g = await ground(process.env.H378_NAME ?? "walk-d", {}, (_caller, body) => {
    const typed = lastTyped(body);
    if ((body?.messages?.at(-1)?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult)) return undefined;
    if (typed.includes("cell d1")) return { tool: { name: "bash", input: { command: "rm -f package-lock.json", description: "Remove the lockfile" } } };
    if (typed.includes("cell d2")) return { tool: { name: "bash", input: { command: "echo done", description: "Say done" } } };
    return undefined;
});

let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open(undefined, false, { permission: { bash: "ask" } });
    const s = sitting;
    say("session", s.sessionId);
    await g.awake(s);
    await s.prompt(S.c0);
    const shown1 = await s.promptAsked("Go on with cell d1: tidy the project.", () => null, () => ({ reply: "reject", message: FEEDBACK }));
    const shown2 = await s.promptAsked("Go on with cell d2: say done.", () => null, () => ({ reply: "once" }));
    g.save("shown.json", { d1: shown1, d2: shown2 });
    await g.read(s, 6, "session 1");
    g.dump("s1");
    g.save("session-messages.json", await s.messages());
    g.save("jobs.json", g.jobs());
    const listed = await g.list(s, "s1");
    const captures = g.peer.raw.filter((raw) => raw.capture.caller === "memory_capture").map((raw) => (raw.body?.messages ?? []).at(-1)?.content?.[0]?.text ?? "");
    g.save("capture-requests.txt", captures.join("\n=====\n"));
    // A fold over the turn, by the person's own command.
    for (let turn = 1; turn <= 6; turn++) await s.prompt(`Filler turn ${turn}: go on with the next step.`);
    const isFolded = () => g.peer.raw.some((raw) => raw.capture.caller === "history_summarizer" && JSON.stringify(raw.body).includes("platypus-1014"));
    for (let round = 1; round <= 3 && !isFolded(); round++) {
        const had = g.store.summaries(s.sessionId).length;
        g.save(`wrapup-${round}.txt`, await s.command("eidnara-wrapup", "2"));
        for (const end = Date.now() + 120_000; Date.now() < end; await Bun.sleep(2_000)) if (g.store.summaries(s.sessionId).length > had) break;
        await Bun.sleep(3_000);
        say("wrapup round", round, "summaries", g.store.summaries(s.sessionId).length, "reached the cell:", isFolded());
    }
    g.dump("wrapup");
    const transcript = g.peer.raw
        .filter((raw) => raw.capture.caller === "history_summarizer")
        .map((raw) => (raw.body?.messages ?? []).flatMap((message: { content?: { text?: string }[] }) => (message.content ?? []).map((part) => part.text ?? "")).join("\n"))
        .join("\n=====\n");
    g.save("summarizer-lines.txt", transcript.split("\n").filter((row) => /quokka-1001|platypus-1014/.test(row)).map((row) => row.slice(0, 600)).join("\n"));
    await s.prompt(QUESTION);
    const same = g.lastConversation(QUESTION)?.body;
    g.save("request-after-fold.json", same);
    await s.close();
    sitting = undefined;
    sitting = await g.user.open(undefined, true, { permission: { bash: "ask" } });
    const second = sitting;
    await second.prompt(QUESTION);
    g.dump("s2");
    const opening = g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(QUESTION) && !JSON.stringify(raw.body).includes("Good morning."));
    const block = blockOf(opening?.body);
    g.save("s2-block.txt", block || "(no <project-memory> block in the opening request)");
    const count = (hay: string, word: string) => hay.split(word).length - 1;
    const rows = [
        ["quokka-1001", "typed as a message"],
        ["platypus-1014", "typed as the feedback of a refused permission"],
    ].map(([word, who]) => ({
        word,
        who,
        offeredToCapture: count(captures.join("\n"), word as string),
        list: count(listed, word as string),
        nextBlock: count(block, word as string),
        sameSessionAfterFold: count(JSON.stringify(same ?? ""), word as string),
        sameSessionBlock: count(blockOf(same), word as string),
    }));
    g.save("table.json", rows);
    console.table(rows);
    g.save("tool-results-before-fold.txt", toolResults(g.conversations().find((raw) => JSON.stringify(raw.body).includes("cell d2"))?.body).join("\n=====\n"));
    await second.close();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    await g.end(sitting);
}
