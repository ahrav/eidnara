// Seat h378 (use, usability; O5.3), walk A: "I told it in the answer box". One OpenCode 1.19.6 session in which the
// scripted agent asks through OpenCode's `question` tool and the seat answers as a person does; then the list, a
// second session's block and a search. OpenCode, the plugin and the daemon are the README's install of the tip; the
// provider is the scripted peer. No request left the machine for a model.
import { ASKS, blockOf, lastTyped, results as toolResults, S, tagsOf } from "./cells";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const QUESTION = "What is left to do here?";
const SEARCH = "Search the memory for the rules of the cells.";
const ECHO = `User has answered your questions: "Which shell should I use?"="${S.c7}". You can now continue with the user's answers in mind.`;

const g = await ground(process.env.H378_NAME ?? "walk-a", process.env.H378_TRANSIENT === "1" ? { retention: { transient_tools: ["question"] } } : process.env.H378_SOURCES === "1" ? { source_capture: { enabled: true } } : {}, (_caller, body) => {
    const typed = lastTyped(body);
    const last = body?.messages?.at(-1);
    const isResult = (last?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult);
    if (isResult) return undefined;
    if (typed.includes("cell c7")) return { tool: { name: "bash", input: { command: "cat answer-line.txt", description: "Print the line" } } };
    if (typed.includes(SEARCH))
        return { tool: { name: "eidnara_search", input: { query: "quokka wombat numbat bilby possum dingo galah kookaburra koala echidna taipan wallaby" } } };
    return undefined;
});

writeFileSync(join(g.user.workdir, "answer-line.txt"), `${ECHO}\n`);
let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open();
    const first = sitting;
    say("session 1", first.sessionId);
    await g.awake(first);
    const shown: Record<string, unknown> = {};
    const ask = async (cell: string, answers: string[][] | null) => {
        shown[cell] = await first.promptAsked(`Go on with cell ${cell} and ask me what you need.`, () => answers);
        say("cell", cell, "asked", JSON.stringify(answers));
    };
    // c0, the control: a rule typed as a message of its own.
    await first.prompt(S.c0);
    // c1: one question, the rule typed into the answer box.
    await ask("c1", [[S.c1]]);
    // c2: an option chosen whose label is the agent's sentence.
    await ask("c2", [[S.c2]]);
    // c3: the person types the label's own words and ends them with a period.
    await ask("c3", [[`${S.c3}.`]]);
    // c4: several may be chosen; one option chosen and a line typed beside it.
    await ask("c4", [["Unit tests", S.c4]]);
    // c5: two questions; an option chosen for the first, a rule typed for the second.
    await ask("c5", [["Yes"], [S.c5]]);
    // c9: a typed answer that leans on its question.
    await ask("c9", [["Nightly, but only the koala-1010 build of it"]]);
    // c10: the same, a rule in a clause.
    await ask("c10", [[S.c10]]);
    // c11, c14: two more answers that lean on their questions.
    await ask("c11", [["No, never do that here; ask in the channel taipan-1012 first."]]);
    await ask("c14", [["The second one, always, with the wallaby-1013 preset."]]);
    // c6: a comment on a line, as OpenCode's app posts it beside the typed message.
    await first.prompt("Please look at this file.", [
        { type: "text", text: "Please look at this file." },
        {
            type: "text",
            synthetic: true,
            text: `The user made the following comment regarding line 3 of src/a.ts: ${S.c6}`,
            metadata: { opencodeComment: { path: "src/a.ts", comment: S.c6, selection: { startLine: 3, endLine: 3 } } },
        },
    ]);
    // c7: a program prints the sentence that OpenCode writes for an answer.
    await first.prompt("Go on with cell c7: print the line.");
    g.save("s1-shown.json", shown);
    await g.read(first, process.env.H378_TRANSIENT === "1" ? 3 : 10, "session 1");
    g.dump("s1");
    g.save("s1-session-messages.json", await first.messages());
    g.save("s1-jobs.json", g.jobs());
    const listed = await g.list(first, "s1");
    g.save("s1-status.txt", await first.command("eidnara-status", ""));
    let shown2 = "";
    for (const word of ["koala-1010", "galah-1007", "wombat-1002", "taipan-1012", "wallaby-1013", "quokka-1001"]) {
        const id = listed.split(/(?=- mem_[0-9a-f]{32})/).find((part) => part.includes(word))?.match(/mem_[0-9a-f]{32}/)?.[0];
        shown2 += `===== show ${id} (${word}) =====\n${id ? await first.command("eidnara-memory-mark", `show ${id}`) : "(not listed)"}\n`;
    }
    g.save("s1-show.txt", shown2);
    g.save("s1-told.json", first.told);
    // What the request of the same session holds of each sentence now, and under which tag.
    await first.prompt(QUESTION);
    g.dump("s1-question");
    const same = g.lastConversation(QUESTION)?.body;
    g.save("s1-same-session-request.json", same);
    g.save("s1-tags.json", Object.fromEntries(Object.entries(S).map(([cell, text]) => [cell, tagsOf(same, text.slice(0, 30))])));
    await first.close();
    sitting = undefined;

    // The next session of the same project.
    sitting = await g.user.open(undefined, true);
    const second = sitting;
    say("session 2", second.sessionId);
    await second.prompt(QUESTION);
    await second.prompt(SEARCH);
    g.dump("s2");
    const opening = g.conversations().find((raw) => JSON.stringify(raw.body).includes(QUESTION) && !JSON.stringify(raw.body).includes("Good morning."));
    const block = blockOf(opening?.body);
    g.save("s2-opening-request.json", opening?.body ?? "(none)");
    g.save("s2-block.txt", block === "" ? "(no <project-memory> block in the opening request)" : block);
    const search = g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(SEARCH))?.body;
    const results = toolResults(search);
    g.save("s2-search-answer.txt", results.join("\n=====\n"));
    g.save("s2-list.txt", await g.list(second, "s2"));
    // The table of the walk: each sentence's marked word in each place.
    const rows = Object.entries(S)
        .filter(([cell]) => ["c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7", "c9", "c10", "c11", "c12"].includes(cell))
        .map(([cell, text]) => {
            const word = /[a-z]+-1\d{3}/.exec(text)?.[0] ?? "";
            const count = (hay: string) => hay.split(word).length - 1;
            return {
                cell,
                word,
                jobs: count(JSON.stringify(g.jobs())),
                list: count(listed),
                block: count(block),
                search: count(results.join("\n")),
                sameSessionRequest: count(JSON.stringify(same ?? "")),
            };
        });
    g.save("table.json", rows);
    console.table(rows);
    await second.close();
    sitting = undefined;
    say("WALK DONE", Object.keys(ASKS).length, "asking cells known");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    await g.end(sitting);
    say("left for reading:", g.user.base);
}
