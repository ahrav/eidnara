// Seat h378 (use, usability; O5.3), walk K: the person's own screen. OpenCode's terminal (`opencode attach` at a
// pseudo terminal of 150 columns) on a session of the README's install: what it draws when the agent asks through
// the `question` tool and the person types an answer with the keyboard, what it draws at a permission question and
// behind `Reject`, and what it shows of the answer once the agent's `eidnara_reduce` has taken it out of the request.
// The pseudo terminal is after seat h351's walk-oc7.ts.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { AWS_ENV } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { openCodeChildEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { lastTyped, results as toolResults, S, tagsOf } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const DROP = "Mark what is spent as discardable: cell reduce.";
const g = await ground(process.env.H378_NAME ?? "walk-k", {}, (_caller, body) => {
    const typed = lastTyped(body);
    if ((body?.messages?.at(-1)?.content ?? []).some((block: { toolResult?: unknown }) => block?.toolResult)) return undefined;
    if (typed.includes("cell d1")) return { tool: { name: "bash", input: { command: "rm -f package-lock.json", description: "Remove the lockfile" } } };
    if (typed.includes(DROP)) {
        const tag = tagsOf(body, S.c12.slice(0, 30)).at(-1)?.tag;
        return { tool: { name: "eidnara_reduce", input: { drop: String(tag) } } };
    }
    return undefined;
});

let sitting: OcSitting | undefined;
let child: ReturnType<typeof Bun.spawn> | undefined;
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
    const env = openCodeChildEnv(g.user.env, { fixtureKey: false, extraEnv: { ...AWS_ENV, ...g.front.env } });
    // With H378_TUI=1 the terminal has Eidnara's own terminal plugin, by the entry that `eidnara setup --harness opencode` writes into tui.jsonc.
    if (process.env.H378_TUI === "1")
        writeFileSync(join(g.user.env.configDir, "tui.jsonc"), JSON.stringify({ plugin: [pathToFileURL(g.install.package("opencode")).href] }, null, 2));
    let output = "";
    const decoder = new TextDecoder();
    child = Bun.spawn(["opencode", "attach", s.url, "--dir", g.user.workdir, "-s", s.sessionId], {
        cwd: g.user.workdir,
        env: { ...env, TERM: "xterm-256color" },
        terminal: {
            cols: 150,
            rows: 50,
            data: (_terminal, bytes) => {
                output += decoder.decode(bytes, { stream: true });
            },
        },
    });
    const text = () => Bun.stripANSI(output);
    const keys = async (what: string, waitMs = 1_200) => {
        child?.terminal?.write(what);
        await Bun.sleep(waitMs);
    };
    const until = async (needle: string, from: number, ms = 40_000) => {
        for (const end = Date.now() + ms; Date.now() < end; await Bun.sleep(200)) if (text().slice(from).includes(needle)) return true;
        return false;
    };
    /** The last screenful as words: the text drawn since `from`, with runs of blanks made one. */
    const words = (from: number) => text().slice(from).replace(/[ \t]{2,}/g, "  ").replace(/\n{2,}/g, "\n").slice(-6_000);
    await Bun.sleep(8_000);
    g.save("screen-0-attached.txt", words(0));

    // 1. The agent asks; the person answers with the keyboard.
    let from = text().length;
    const asked = s.prompt("Go on with cell c12 and ask me what you need.");
    const drawn = await until("What should I do before a merge?", from);
    await Bun.sleep(1_500);
    g.save("screen-1-question.txt", words(from));
    say("the question is drawn:", drawn, "| 'Type your own answer' on the screen:", text().slice(from).includes("Type your own answer"));
    from = text().length;
    await keys("\x1b[B");
    await keys("\x1b[B");
    await keys("\r");
    g.save("screen-2-own-answer-chosen.txt", words(from));
    from = text().length;
    await keys(S.c12, 1_500);
    g.save("screen-3-typed.txt", words(from));
    from = text().length;
    await keys("\r", 2_500);
    g.save("screen-4-entered.txt", words(from));
    // Where the dialog asks for a confirmation of the answers, a second Enter gives it.
    const pending = async () => JSON.parse((await s.http("GET", "/question")).text) as unknown[];
    if ((await pending()).length > 0) {
        from = text().length;
        await keys("\r", 2_500);
        g.save("screen-5-confirmed.txt", words(from));
    }
    const stillOpen = (await pending()).length;
    say("questions still open behind the keys:", stillOpen);
    if (stillOpen > 0) {
        // The keys of this walk did not answer; the person's answer is given as the clients give it, and the walk says so.
        const [{ id }] = (await pending()) as { id: string }[];
        await s.http("POST", `/question/${id}/reply`, { answers: [[S.c12]] });
        g.save("keys-did-not-answer.txt", "the keys of this walk left the question open; the answer was posted to /question/<id>/reply\n");
    }
    await asked;
    // biome-ignore lint/suspicious/noExplicitAny: OpenCode's JSON as it is
    const part = ((await s.messages()) as any[]).flatMap((message) => message.parts).findLast((each) => each.type === "tool" && each.tool === "question");
    g.save("question-part.json", part ?? "(none)");
    await Bun.sleep(2_000);

    // 2. A permission question, refused with a typed line.
    from = text().length;
    const refused = s.prompt("Go on with cell d1: tidy the project.");
    const permission = await until("Permission required", from);
    await Bun.sleep(1_500);
    g.save("screen-6-permission.txt", words(from));
    from = text().length;
    await keys("\x1b[C");
    await keys("\x1b[C");
    await keys("\r", 2_000);
    g.save("screen-7-reject-chosen.txt", words(from));
    const asksWhy = text().slice(from).includes("Tell OpenCode what to do differently");
    say("permission drawn:", permission, "| behind Reject 'Tell OpenCode what to do differently':", asksWhy);
    from = text().length;
    await keys(S.c13, 1_500);
    await keys("\r", 2_500);
    g.save("screen-8-feedback-entered.txt", words(from));
    const open = JSON.parse((await s.http("GET", "/permission")).text) as { id: string }[];
    if (open.length > 0) {
        await s.http("POST", `/permission/${open[0]?.id}/reply`, { reply: "reject", message: S.c13 });
        g.save("keys-did-not-refuse.txt", "the keys of this walk left the permission question open; the refusal was posted to /permission/<id>/reply\n");
    }
    await refused;
    // biome-ignore lint/suspicious/noExplicitAny: OpenCode's JSON as it is
    const bash = ((await s.messages()) as any[]).flatMap((message) => message.parts).findLast((each) => each.type === "tool" && each.tool === "bash");
    g.save("refused-part.json", bash ?? "(none)");

    // 3. The agent drops the answer; turns under pressure; the screen meanwhile and at the end.
    await g.read(s, 6, "before the drop");
    from = text().length;
    await s.prompt(DROP);
    g.save("reduce-answer.txt", toolResults(g.lastConversation(DROP)?.body).at(-1) ?? "(none)");
    const count = (body: unknown, word: string) => JSON.stringify(body ?? "").split(word).length - 1;
    const table: unknown[] = [];
    for (let turn = 1; turn <= 8; turn++) {
        g.peer.conversationInputTokens = Math.min(21_000, 9_000 + 3_000 * turn);
        const line = `Filler turn ${turn}: go on with the next step. ${ballast(60)}`;
        await s.prompt(line);
        const body = g.lastConversation(line)?.body;
        table.push({ turn, answerInTheRequest: count(body, "wallaby-1013"), dropped: [...new Set(JSON.stringify(body ?? "").match(/\[dropped §\d+§\]/g) ?? [])] });
        if (turn % 3 === 0) {
            for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(2_000)) if (g.store.summaries(s.sessionId).length > 0) break;
            await Bun.sleep(3_000);
        }
    }
    await Bun.sleep(3_000);
    const during = text().slice(from);
    g.save("screen-9-during-the-drop.txt", words(from));
    g.save("screen-9-whole.txt", during.replace(/[ \t]{2,}/g, "  ").replace(/\n{2,}/g, "\n"));
    g.save("screen-9-lines-of-the-drop.txt", [...during.matchAll(/.{0,200}(?:eidnara_reduce|Queued|dropp).{0,200}/gi)].map((match) => match[0].replace(/[ \t]{2,}/g, "  ")).slice(0, 12).join("\n----\n"));
    g.save("list-after.txt", await g.list(s, "after"));
    g.save("told.json", s.told);
    const row = {
        answerLeftTheRequestAtTurn: (table as { turn: number; answerInTheRequest: number }[]).find((each) => each.answerInTheRequest === 0)?.turn ?? null,
        screenWordsDropped: (during.match(/dropp/gi) ?? []).length,
        screenWordsEidnara: (during.match(/Eidnara/g) ?? []).length,
        screenWordsReduce: (during.match(/eidnara_reduce/g) ?? []).length,
        toastsOfTheSession: s.told.length,
    };
    g.save("table.json", { turns: table, screen: row });
    console.log(JSON.stringify(row));
    for (const each of table) console.log(JSON.stringify(each));
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-4000));
} finally {
    child?.kill("SIGKILL");
    child?.terminal?.close();
    await g.end(sitting);
}
