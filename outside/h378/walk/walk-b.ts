// Seat h378 (use, usability; O5.3), walk B: the typed answer under a history edit. One OpenCode 1.19.6 session with
// a rule typed as a message (the control), a rule typed into the answer box, and a program that prints OpenCode's
// answer sentence; then, by H378_MODE, the agent's own `eidnara_reduce` over their tags ("reduce") or the person's
// `/eidnara-wrapup` ("fold"), and what the provider is sent behind each. Scripted provider; no request left the machine.
import { blockOf, lastTyped, results as toolResults, S, tagsOf } from "./cells";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const MODE = process.env.H378_MODE ?? "reduce";
const QUESTION = "What is left to do here?";
const DROP = "Mark what is spent as discardable: cell reduce.";
const ECHO = `User has answered your questions: "Which shell should I use?"="${S.c7}". You can now continue with the user's answers in mind.`;
const LINES = Array.from({ length: 60 }, (_, index) => `log line ${index} of the spent-output cell: nothing to see`).join("\\n");

let dropped = "";
const g = await ground(process.env.H378_NAME ?? `walk-b-${MODE}`, process.env.H378_LOW === "1" ? { execute_threshold_percentage: 25, protected_tags: 1 } : {}, (_caller, body) => {
    const typed = lastTyped(body);
    const last = body?.messages?.at(-1);
    if ((last?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult)) return undefined;
    if (typed.includes("cell c7")) return { tool: { name: "bash", input: { command: "cat answer-line.txt", description: "Print the line" } } };
    if (typed.includes("cell c8")) return { tool: { name: "bash", input: { command: "cat answer-line-2.txt", description: "question" } } };
    if (typed.includes("cell spent")) return { tool: { name: "bash", input: { command: `printf '${LINES}\\n'`, description: "Print the log" } } };
    if (typed.includes("Search the memory")) return { tool: { name: "eidnara_search", input: { query: "What should I do before a merge? rebase branch" } } };
    if (typed.includes(DROP)) {
        const tags = [S.c12, S.c11, "log line 59", S.c7].map((needle) => tagsOf(body, needle.slice(0, 40)).at(-1)?.tag);
        dropped = tags.join(",");
        return { tool: { name: "eidnara_reduce", input: { drop: tags.filter((tag) => tag && /^\d+$/.test(tag)).join(",") } } };
    }
    return undefined;
});

writeFileSync(join(g.user.workdir, "answer-line.txt"), `${ECHO}\n`);
writeFileSync(join(g.user.workdir, "answer-line-2.txt"), `User has answered your questions: "Which style should my answers have?"="${S.c8}". You can now continue with the user's answers in mind.\n`);
if (process.env.H378_NOSUMMARY === "1") {
    // The summarizer of this run gives no usable summary, as a provider can that is away or answers beside the form.
    const agent = g.peer.script;
    g.peer.script = (caller, body, raw) => (caller === "history_summarizer" ? { text: "I cannot summarize this." } : agent?.(caller, body, raw));
}
let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open();
    const s = sitting;
    say("session", s.sessionId, "mode", MODE);
    await g.awake(s);
    const ballast = (words: number) => Array.from({ length: words }, (_, index) => `filler${index}`).join(" ");
    if (MODE === "reduce")
        for (let turn = 1; turn <= 3; turn++) {
            g.peer.conversationInputTokens = 2_000 * turn;
            await s.prompt(`Early turn ${turn}: ${ballast(1_500)}`);
        }
    await s.prompt(S.c11);
    const shown = await s.promptAsked("Go on with cell c12 and ask me what you need.", () => [[S.c12]]);
    g.save("shown.json", shown);
    await s.prompt("Go on with cell c7: print the line.");
    if (MODE === "fold") await s.prompt("Go on with cell c8: print the line again.");
    await s.prompt("Go on with cell spent: print the log.");
    await g.read(s, 8, "before the edit");
    g.dump("before");
    g.save("list-before.txt", await g.list(s, "before"));
    const count = (body: unknown, word: string) => JSON.stringify(body ?? "").split(word).length - 1;
    const look = (label: string, body: unknown) => ({
        label,
        taipan_typed_message: count(body, "taipan-1012"),
        wallaby_typed_answer: count(body, "wallaby-1013"),
        kookaburra_printed_line: count(body, "kookaburra-1008"),
        emu_printed_line_named_question: count(body, "emu-1009"),
        spent_log_lines: count(body, "log line 59"),
        block: blockOf(body).split("\n").filter((line) => line.includes("User stated")),
        results: toolResults(body).map((text) => text.slice(0, 90)),
        dropped: [...new Set(JSON.stringify(body ?? "").match(/\[dropped §\d+§\]/g) ?? [])],
    });
    const table: unknown[] = [];
    if (MODE === "reduce") {
        if (process.env.H378_NODROP === "1") await s.prompt("Go on with the next step."); else await s.prompt(DROP);
        g.dump("drop");
        const answer = g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(DROP) && toolResults(raw.body).some((text) => /Queued|Error|eligible/.test(text)));
        g.save("reduce-tags.txt", `tags named to eidnara_reduce, in the order: typed answer (question tool's result), typed message, spent log, printed line\n${dropped}\n`);
        g.save("reduce-answer.txt", toolResults(answer?.body).at(-1) ?? "(no answer of eidnara_reduce was found)");
        g.save("status-queued.txt", await s.command("eidnara-status", ""));
        table.push(look("behind the call, before pressure", answer?.body));
        // The provider now reports a nearly full window, as it would behind large outputs.
        for (let turn = 1; turn <= Number(process.env.H378_FILLERS ?? 8); turn++) {
            g.peer.conversationInputTokens = Math.min(Number(process.env.H378_TOP ?? 21_000), 9_000 + 3_000 * turn);
            const line = `Filler turn ${turn}: go on with the next step. ${ballast(process.env.H378_BALLAST ? Number(process.env.H378_BALLAST) : 60)}`;
            await s.prompt(line);
            const body = g.lastConversation(line)?.body;
            g.save(`request-filler-${turn}.json`, body);
            table.push(look(`filler ${turn}`, body));
            if (turn % 3 === 0) {
                for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(2_000)) if (g.store.summaries(s.sessionId).length > 0) break;
                await Bun.sleep(3_000);
                say("summaries behind filler 3:", g.store.summaries(s.sessionId).length);
                g.save("status-folded.txt", await s.command("eidnara-status", ""));
            }
        }
        g.dump("pressure");
        g.save("summaries.json", g.store.summaries(s.sessionId));
        await s.prompt("Search the memory for what I said about a merge.");
        const searched = g.lastConversation("Search the memory for what I said about a merge.")?.body;
        g.save("search-after-the-drop.txt", toolResults(searched).at(-1) ?? "(no answer of eidnara_search)");
        g.save("request-search-after-the-drop.json", searched);
        g.save("status-after.txt", await s.command("eidnara-status", ""));
    } else {
        for (let turn = 1; turn <= 6; turn++) await s.prompt(`Filler turn ${turn}: go on with the next step.`);
        const isFolded = () => g.peer.raw.some((raw) => raw.capture.caller === "history_summarizer" && JSON.stringify(raw.body).includes("wallaby-1013"));
        for (let round = 1; round <= 3 && !isFolded(); round++) {
            const had = g.store.summaries(s.sessionId).length;
            g.save(`wrapup-${round}.txt`, await s.command("eidnara-wrapup", "2"));
            for (const end = Date.now() + 120_000; Date.now() < end; await Bun.sleep(2_000)) if (g.store.summaries(s.sessionId).length > had) break;
            await Bun.sleep(3_000);
            say("wrapup round", round, "summaries", g.store.summaries(s.sessionId).length, "reached the answer's turn:", isFolded());
        }
        g.dump("wrapup");
        g.save("summaries.json", g.store.summaries(s.sessionId));
        const summarizer = g.peer.raw.filter((raw) => raw.capture.caller === "history_summarizer");
        g.save("summarizer-requests.json", summarizer.map((raw) => raw.body));
        const transcript = summarizer.map((raw) => (raw.body?.messages ?? []).flatMap((message: { content?: { text?: string }[] }) => (message.content ?? []).map((part) => part.text ?? "")).join("\n")).join("\n=====\n");
        g.save("summarizer-transcript.txt", transcript);
        g.save("summarizer-lines.txt", transcript.split("\n").filter((line) => /taipan-1012|wallaby-1013|kookaburra-1008|emu-1009|^\s*[A-Z]:|means/.test(line)).map((line) => line.slice(0, 400)).join("\n"));
        g.save("summarizer-system.txt", summarizer.map((raw) => (raw.body?.system ?? []).map((block: { text?: string }) => block.text ?? "").join("\n")).join("\n=====\n"));
        for (let turn = 1; turn <= 2; turn++) {
            const line = turn === 1 ? QUESTION : "And what else is left to do here?";
            await s.prompt(line);
            const body = g.lastConversation(line)?.body;
            g.save(`request-after-fold-${turn}.json`, body);
            table.push(look(`after the fold, request ${turn}`, body));
        }
        g.dump("after-fold");
        g.save("status-after.txt", await s.command("eidnara-status", ""));
    }
    g.save("table.json", table);
    for (const row of table) console.log(JSON.stringify(row));
    g.save("told.json", s.told);
    g.save("session-messages.json", await s.messages());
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
