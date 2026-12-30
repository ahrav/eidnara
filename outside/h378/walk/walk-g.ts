// Seat h378 (use, usability; O5.3), walk G: three roads of a person's words under the agent's `eidnara_reduce` and
// a fold: a comment on a line (part of the person's message), a typed answer (the `question` tool's result), and the
// line typed at a refused permission (a failed tool call's text). The agent names all three tags; turns under
// pressure follow. `permission: {"bash": "ask"}` is the person's own setting. Scripted provider.
import { blockOf, lastTyped, results as toolResults, S, tagsOf } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const DROP = "Mark what is spent as discardable: cell reduce.";
let dropped = "";
const g = await ground(process.env.H378_NAME ?? "walk-g", {}, (_caller, body) => {
    const typed = lastTyped(body);
    if ((body?.messages?.at(-1)?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult)) return undefined;
    if (typed.includes("cell d1")) return { tool: { name: "bash", input: { command: "rm -f package-lock.json", description: "Remove the lockfile" } } };
    if (typed.includes(DROP)) {
        const tags = [S.c6, S.c12, S.c13].map((needle) => tagsOf(body, needle.slice(0, 30)).at(-1)?.tag);
        dropped = tags.join(",");
        return { tool: { name: "eidnara_reduce", input: { drop: tags.filter((tag) => tag && /^\d+$/.test(tag)).join(",") } } };
    }
    return undefined;
});

let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open(undefined, false, { permission: { bash: "ask" } });
    const s = sitting;
    say("session", s.sessionId);
    await g.awake(s);
    const ballast = (words: number) => Array.from({ length: words }, (_, index) => `filler${index}`).join(" ");
    for (let turn = 1; turn <= 3; turn++) {
        g.peer.conversationInputTokens = 2_000 * turn;
        await s.prompt(`Early turn ${turn}: ${ballast(1_500)}`);
    }
    await s.prompt("Please look at this file.", [
        { type: "text", text: "Please look at this file." },
        {
            type: "text",
            synthetic: true,
            text: `The user made the following comment regarding line 3 of src/a.ts: ${S.c6}`,
            metadata: { opencodeComment: { path: "src/a.ts", comment: S.c6, selection: { startLine: 3, endLine: 3 } } },
        },
    ]);
    await s.promptAsked("Go on with cell c12 and ask me what you need.", () => [[S.c12]]);
    await s.promptAsked("Go on with cell d1: tidy the project.", () => null, () => ({ reply: "reject", message: S.c13 }));
    await g.read(s, 8, "before the edit");
    await s.prompt(DROP);
    const answer = g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(DROP) && toolResults(raw.body).some((text) => /Queued|Error|eligible/.test(text)));
    g.save("reduce-tags.txt", `tags named to eidnara_reduce, in the order: comment on a line, typed answer, line of the refused permission\n${dropped}\n`);
    g.save("reduce-answer.txt", toolResults(answer?.body).at(-1) ?? "(no answer of eidnara_reduce was found)");
    g.save("status-queued.txt", await s.command("eidnara-status", ""));
    const count = (body: unknown, word: string) => JSON.stringify(body ?? "").split(word).length - 1;
    const look = (label: string, body: unknown) => ({
        label,
        galah_comment_on_a_line: count(body, "galah-1007"),
        wallaby_typed_answer: count(body, "wallaby-1013"),
        platypus_refusal_line: count(body, "platypus-1014"),
        dropped: [...new Set(JSON.stringify(body ?? "").match(/\[dropped §\d+§\]/g) ?? [])],
        block: blockOf(body).split("\n").filter((row) => row.includes("User stated")),
    });
    const table: unknown[] = [look("behind the call", answer?.body)];
    for (let turn = 1; turn <= Number(process.env.H378_FILLERS ?? 8); turn++) {
        g.peer.conversationInputTokens = Math.min(21_000, 9_000 + 3_000 * turn);
        const line = `Filler turn ${turn}: go on with the next step. ${ballast(60)}`;
        await s.prompt(line);
        const body = g.lastConversation(line)?.body;
        g.save(`request-filler-${turn}.json`, body);
        table.push(look(`filler ${turn}`, body));
        if (turn === 3 || turn === 6 || turn === 9 || turn === 12) {
            for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(2_000)) if (g.store.summaries(s.sessionId).length > 0) break;
            await Bun.sleep(3_000);
        }
    }
    g.dump("pressure");
    g.save("table.json", table);
    for (const row of table) console.log(JSON.stringify(row));
    const transcript = g.peer.raw
        .filter((raw) => raw.capture.caller === "history_summarizer")
        .map((raw) => (raw.body?.messages ?? []).flatMap((message: { content?: { text?: string }[] }) => (message.content ?? []).map((part) => part.text ?? "")).join("\n"))
        .join("\n=====\n");
    g.save("summarizer-lines.txt", transcript.split("\n").filter((row) => /galah-1007|wallaby-1013|platypus-1014/.test(row)).map((row) => row.slice(0, 600)).join("\n"));
    g.save("status-after.txt", await s.command("eidnara-status", ""));
    g.save("list-after.txt", await g.list(s, "after"));
    await s.close();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    await g.end(sitting);
}
