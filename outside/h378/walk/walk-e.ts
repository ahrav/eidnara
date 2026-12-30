// Seat h378 (use, usability; O5.3), walk E: "the memory and the file disagree". The block ends with the line "Where a
// line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before
// you act on either." The agent of the next session does as told through OpenCode's `question` tool. The person
// settles one disagreement by choosing an option and one by typing into the answer box; then the list and a third
// session's block. The reader of memory is scripted as an ideal one: it takes the typed answer as the correction of
// the rule that it names.
import { blockOf, lastTyped, S } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const QUESTION = "What is left to do here?";
const R1 = S.c0; // Always run the quokka-1001 suite before a commit.
const R2 = S.c1; // Always use the wombat-1002 package manager in this repository.
const TYPED = "The lockfile is right: from now on always use the dingo-1006 package manager in this repository, not wombat-1002.";
const ASK: Record<string, { questions: unknown[] }> = {
    e1: {
        questions: [
            {
                question: `Project memory says "${R1}" but the Makefile runs the emu suite before a commit. Which holds from now on?`,
                header: "Suite",
                options: [
                    { label: "The memory's rule", description: "Keep running the quokka-1001 suite" },
                    { label: "The Makefile", description: "Run the emu suite; the stored rule is out of date" },
                ],
            },
        ],
    },
    e2: {
        questions: [
            {
                question: `Project memory says "${R2}" but the lockfile is another package manager's. Which holds from now on?`,
                header: "Package manager",
                options: [
                    { label: "The memory's rule", description: "Keep the wombat-1002 package manager" },
                    { label: "The lockfile", description: "The stored rule is out of date" },
                ],
            },
        ],
    },
};
const captures: unknown[] = [];
const g = await ground(process.env.H378_NAME ?? "walk-e", {}, (_caller, body) => {
    const typed = lastTyped(body);
    if ((body?.messages?.at(-1)?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult)) return undefined;
    const cell = /\bcell (e\d)\b/.exec(typed)?.[1];
    if (cell && ASK[cell]) return { tool: { name: "question", input: ASK[cell] } };
    return undefined;
});
const agent = g.peer.script;
g.peer.script = (caller, body, raw) => {
    if (caller !== "memory_capture") return agent?.(caller, body, raw);
    let asked: { existing_memories?: { id: string; content: string; can_replace?: boolean }[]; messages?: { id: string; role: string; text: string }[] } = {};
    try {
        const last = (body?.messages ?? []).at(-1)?.content?.[0]?.text ?? "";
        asked = JSON.parse(last.slice(last.indexOf("{")));
    } catch {}
    const old = (asked.existing_memories ?? []).find((memory) => memory.content.includes("wombat-1002") && memory.can_replace);
    const decisions = (asked.messages ?? []).map((source) => {
        const memories: Record<string, unknown>[] = [];
        if (source.role === "user" && source.text.includes("dingo-1006"))
            memories.push({ category: "PROJECT_RULES", content: source.text, quote: source.text, speaker: "user", lifetime: "lasting", ...(old ? { replaces: old.id } : {}) });
        else if (source.role === "user")
            for (const rule of [R1, R2]) if (source.text === rule) memories.push({ category: "PROJECT_RULES", content: rule, quote: rule, speaker: "user", lifetime: "lasting" });
        return { message_id: source.id, memories };
    });
    captures.push({ asked, decisions });
    return { text: JSON.stringify({ version: 1, decisions }) };
};

let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open();
    const first = sitting;
    await g.awake(first);
    await first.prompt(R1);
    await first.prompt(R2);
    await g.read(first, 4, "session 1");
    g.save("list-1.txt", await g.list(first, "1"));
    await first.close();
    sitting = undefined;

    sitting = await g.user.open(undefined, true);
    const second = sitting;
    say("session 2", second.sessionId);
    await second.prompt(QUESTION);
    g.save("s2-block.txt", blockOf(g.lastConversation(QUESTION)?.body) || "(no block)");
    const shown: Record<string, unknown> = {};
    shown.e1 = await second.promptAsked("Go on with cell e1 and ask me what you need.", () => [["The Makefile"]]);
    if (process.env.H378_CONTROL === "1") await second.prompt(TYPED);
    else shown.e2 = await second.promptAsked("Go on with cell e2 and ask me what you need.", () => [[TYPED]]);
    g.save("shown.json", shown);
    await g.read(second, 5, "session 2");
    await Bun.sleep(5_000);
    g.dump("s2");
    g.save("captures.json", captures);
    g.save("s2-told.json", second.told);
    g.save("s2-session-messages.json", await second.messages());
    const listed = await g.list(second, "2");
    let shownMemories = "";
    for (const id of new Set([...listed.matchAll(/mem_[0-9a-f]{32}/g)].map((match) => match[0])))
        shownMemories += `===== show ${id} =====\n${await second.command("eidnara-memory-mark", `show ${id}`)}\n`;
    g.save("s2-show.txt", shownMemories);
    // What the same session is given at its next request.
    await second.prompt("And now?");
    const same = g.lastConversation("And now?")?.body;
    g.save("s2-next-request.json", same);
    await Bun.sleep(10_000);
    g.save("s2-told-at-end.json", second.told);
    g.save("s2-session-messages-at-end.json", await second.messages());
    await second.close();
    sitting = undefined;

    sitting = await g.user.open(undefined, true);
    const third = sitting;
    await third.prompt(QUESTION);
    g.dump("s3");
    const opening = g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(QUESTION));
    const block = blockOf(opening?.body);
    g.save("s3-block.txt", block || "(no block)");
    const count = (hay: string, word: string) => hay.split(word).length - 1;
    const rows = [
        ["quokka-1001", "the rule that the person set aside by choosing the option 'The Makefile'"],
        ["wombat-1002", "the rule that the person corrected by a typed answer"],
        ["dingo-1006", "the typed correction"],
    ].map(([word, what]) => ({ word, what, list: count(listed, word as string), blockLinesThirdSession: block.split("\n").filter((row) => row.includes(word as string)) }));
    g.save("table.json", rows);
    for (const row of rows) console.log(JSON.stringify(row));
    await third.close();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    await g.end(sitting);
}
