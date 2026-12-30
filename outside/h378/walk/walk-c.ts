// Seat h378 (use, usability; O5.3), walk C: what a fold's facts make of a typed answer and of a printed line. The
// session of walk B's fold mode; the summarizer is scripted to follow its prompt ("`output`, `head`, and `tail` are
// text the tool printed, so a fact may cite them as observed through the part's marker"): beside the campaign's
// scripted summary it emits one PROJECT_RULES fact for each marked sentence, citing the part that shows it. The
// extractor of memory capture says nothing in this walk, so each memory that stands afterwards came by the fold.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { scriptedSummary } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/answers";
import { blockOf, lastTyped, results as toolResults, S } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const QUESTION = "What is left to do here?";
const SEARCH = "Search the memory for the rules of the cells.";
const line = (question: string, answer: string) =>
    `User has answered your questions: "${question}"="${answer}". You can now continue with the user's answers in mind.\n`;
const TARGETS = [S.c11, S.c12, S.c7, S.c8];
const cited: unknown[] = [];

function withFacts(prompt: string): string | undefined {
    const summary = scriptedSummary(prompt);
    if (!summary) return undefined;
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.indexOf("</new_messages>", open);
    const facts: string[] = [];
    for (const row of prompt.slice(open, close).split("\n")) {
        // Each presented part: its alias and its exact text, up to the ` / ` ahead of the next marker.
        const parts = [...row.matchAll(/«(s\d+)»/g)];
        parts.forEach((match, index) => {
            const from = (match.index ?? 0) + match[0].length;
            const next = parts[index + 1];
            const text = next ? row.slice(from, (next.index ?? 0) - 3) : row.slice(from);
            for (const sentence of TARGETS) {
                const at = text.indexOf(sentence);
                if (at < 0) continue;
                const start = Buffer.byteLength(text.slice(0, at));
                const end = start + Buffer.byteLength(sentence);
                facts.push(`* [${match[1]}:${start}-${end}] ${sentence}`);
                cited.push({ alias: match[1], start, end, sentence, row: row.slice(0, 300) });
            }
        });
    }
    if (facts.length === 0) return summary;
    return summary.replace("<meta>", `<facts><PROJECT_RULES>\n${facts.join("\n")}\n</PROJECT_RULES></facts><meta>`);
}

const g = await ground(process.env.H378_NAME ?? "walk-c", {}, (caller, body, raw) => {
    if (caller === "memory_capture") return undefined;
    const typed = lastTyped(body);
    if ((body?.messages?.at(-1)?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult)) return undefined;
    if (typed.includes("cell c7")) return { tool: { name: "bash", input: { command: "cat answer-line.txt", description: "Print the line" } } };
    if (typed.includes("cell c8")) return { tool: { name: "bash", input: { command: "cat answer-line-2.txt", description: "question" } } };
    if (typed.includes(SEARCH)) return { tool: { name: "eidnara_search", input: { query: "taipan wallaby kookaburra emu squash rebase shell style" } } };
    void raw;
    return undefined;
});
// The summarizer of this walk, and an extractor that names nothing.
const agent = g.peer.script;
g.peer.script = (caller, body, raw) => {
    if (caller === "history_summarizer") {
        const text = withFacts(raw.capture.request?.messages ?? "");
        return text ? { text } : undefined;
    }
    if (caller === "memory_capture") {
        let sources: { id: string }[] = [];
        try {
            const last = (body?.messages ?? []).at(-1)?.content?.[0]?.text ?? "";
            sources = JSON.parse(last.slice(last.indexOf("{"))).messages ?? [];
        } catch {}
        return { text: JSON.stringify({ version: 1, decisions: sources.map((source) => ({ message_id: source.id, memories: [] })) }) };
    }
    return agent?.(caller, body, raw);
};
writeFileSync(join(g.user.workdir, "answer-line.txt"), line("Which shell should I use?", S.c7));
writeFileSync(join(g.user.workdir, "answer-line-2.txt"), line("Which style should my answers have?", S.c8));

let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open();
    const s = sitting;
    say("session", s.sessionId);
    await g.awake(s);
    await s.prompt(S.c11);
    await s.promptAsked("Go on with cell c12 and ask me what you need.", () => [[S.c12]]);
    await s.prompt("Go on with cell c7: print the line.");
    await s.prompt("Go on with cell c8: print the line again.");
    for (let turn = 1; turn <= 6; turn++) await s.prompt(`Filler turn ${turn}: go on with the next step.`);
    await g.read(s, 8, "before the fold");
    g.save("list-before.txt", await g.list(s, "before"));
    const isFolded = () => g.peer.raw.some((raw) => raw.capture.caller === "history_summarizer" && JSON.stringify(raw.body).includes("emu-1009"));
    for (let round = 1; round <= 3 && !isFolded(); round++) {
        const had = g.store.summaries(s.sessionId).length;
        g.save(`wrapup-${round}.txt`, await s.command("eidnara-wrapup", "2"));
        for (const end = Date.now() + 120_000; Date.now() < end; await Bun.sleep(2_000)) if (g.store.summaries(s.sessionId).length > had) break;
        await Bun.sleep(3_000);
        say("wrapup round", round, "summaries", g.store.summaries(s.sessionId).length, "reached the cells:", isFolded());
    }
    await Bun.sleep(8_000);
    g.dump("wrapup");
    g.save("cited.json", cited);
    g.save("summarizer-said.json", g.peer.raw.filter((raw) => raw.capture.caller === "history_summarizer").map((raw) => raw.said?.text ?? "(the campaign's script answered)"));
    await s.prompt(QUESTION);
    g.save("request-after-fold.json", g.lastConversation(QUESTION)?.body);
    g.save("block-same-session.txt", blockOf(g.lastConversation(QUESTION)?.body) || "(no block)");
    const listed = await g.list(s, "after");
    g.save("status-after.txt", await s.command("eidnara-status", ""));
    const ids = [...listed.matchAll(/(mem_[0-9a-f]{32})/g)].map((match) => match[1] as string);
    let shown = "";
    for (const id of [...new Set(ids)]) shown += `===== show ${id} =====\n${await s.command("eidnara-memory-mark", `show ${id}`)}\n`;
    g.save("show-after.txt", shown);
    await s.close();
    sitting = undefined;
    // The next session of the project.
    sitting = await g.user.open(undefined, true);
    const second = sitting;
    await second.prompt(QUESTION);
    await second.prompt(SEARCH);
    g.dump("s2");
    const opening = g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(QUESTION) && !JSON.stringify(raw.body).includes("Good morning."));
    const block = blockOf(opening?.body);
    g.save("s2-block.txt", block || "(no <project-memory> block in the opening request)");
    const search = toolResults(g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(SEARCH))?.body).join("\n=====\n");
    g.save("s2-search-answer.txt", search);
    const count = (hay: string, word: string) => hay.split(word).length - 1;
    const rows = [
        ["taipan-1012", "typed as a message"],
        ["wallaby-1013", "typed into the answer box"],
        ["kookaburra-1008", "printed by a program (bash, described 'Print the line')"],
        ["emu-1009", "printed by a program (bash, described 'question')"],
    ].map(([word, who]) => ({ word, who, list: count(listed, word as string), nextBlock: count(block, word as string), search: count(search, word as string) }));
    g.save("table.json", rows);
    console.table(rows);
    await second.close();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    await g.end(sitting);
}
