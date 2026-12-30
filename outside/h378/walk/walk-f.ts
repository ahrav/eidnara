// Seat h378 (use, usability; O5.3), walk F: the question that a subagent asks. The agent hands a task to OpenCode's
// `general` subagent; the subagent asks through the `question` tool, where OpenCode 1.19.6 names that tool to it; the
// person types a rule into the answer box. Then the list and the next session's block.
import { blockOf, lastTyped, S } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const QUESTION = "What is left to do here?";
const ANSWER = S.c13; // Always keep the platypus-1014 lockfile.
const seenTools: Record<string, string[]> = {};
const g = await ground(process.env.H378_NAME ?? "walk-f", {}, (_caller, body) => {
    const typed = lastTyped(body);
    const names = (body?.toolConfig?.tools ?? []).map((tool: { toolSpec?: { name?: string } }) => tool?.toolSpec?.name ?? "");
    if ((body?.messages?.at(-1)?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult)) return undefined;
    if (typed.includes("Subtask cell s1")) {
        seenTools.subagent = names;
        if (!names.includes("question")) return { text: "I have no tool to ask with." };
        return { tool: { name: "question", input: { questions: [{ question: "Which lockfile should stay?", header: "Lockfile", options: [{ label: "None", description: "Delete all" }, { label: "All", description: "Keep all" }] }] } } };
    }
    if (typed.includes("cell f1")) {
        seenTools.parent = names;
        return { tool: { name: "task", input: { description: "Ask about the lockfile", prompt: "Subtask cell s1: ask the user what you need.", subagent_type: "general" } } };
    }
    return undefined;
});

let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open();
    const first = sitting;
    say("session", first.sessionId);
    await g.awake(first);
    await first.prompt(S.c0);
    const shown = await first.promptAsked("Go on with cell f1: hand the question to a subagent.", () => [[ANSWER]]);
    g.save("shown.json", shown);
    g.save("tools.json", seenTools);
    await g.read(first, 4, "session 1");
    await Bun.sleep(8_000);
    g.dump("s1");
    const sessions = await first.http("GET", "/session");
    g.save("sessions.json", sessions.text);
    g.save("jobs.json", g.jobs());
    g.save("session-messages.json", await first.messages());
    const listed = await g.list(first, "s1");
    g.save("told.json", first.told);
    await first.close();
    sitting = undefined;
    sitting = await g.user.open(undefined, true);
    const second = sitting;
    await second.prompt(QUESTION);
    g.dump("s2");
    const block = blockOf(g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(QUESTION))?.body);
    g.save("s2-block.txt", block || "(no block)");
    const count = (hay: string, word: string) => hay.split(word).length - 1;
    const captures = g.peer.raw.filter((raw) => raw.capture.caller === "memory_capture").map((raw) => (raw.body?.messages ?? []).at(-1)?.content?.[0]?.text ?? "").join("\n");
    const rows = [
        ["quokka-1001", "typed as a message in the session"],
        ["platypus-1014", "typed into the answer box of a subagent's question"],
    ].map(([word, who]) => ({ word, who, askedOfThePerson: count(JSON.stringify(shown), "Which lockfile"), inCaptureRequests: count(captures, word as string), inJobs: count(JSON.stringify(g.jobs()), word as string), list: count(listed, word as string), nextBlock: count(block, word as string) }));
    g.save("table.json", rows);
    for (const row of rows) console.log(JSON.stringify(row));
    await second.close();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    await g.end(sitting);
}
