// Seat h378 (use, usability; O5.3), walk H: the person takes the turn back. A rule typed into the answer box, then
// OpenCode's undo of that turn (POST /session/<id>/revert to the turn's prompt) at once, or with H378_WAIT=1 once
// memory has read the answer; a new prompt; then the list and the next session's block. README: "Undo takes a message
// out of the conversation and not out of memory" and "A rule stays in memory where you undo the message in which you
// typed it".
import { blockOf, S } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const QUESTION = "What is left to do here?";
const g = await ground(process.env.H378_NAME ?? `walk-h${process.env.H378_WAIT === "1" ? "-wait" : ""}`);
let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open();
    const s = sitting;
    say("session", s.sessionId);
    await g.awake(s);
    await s.prompt(S.c0);
    await s.promptAsked("Go on with cell c12 and ask me what you need.", () => [[S.c12]]);
    if (process.env.H378_WAIT === "1") await g.read(s, 4, "before the undo");
    // biome-ignore lint/suspicious/noExplicitAny: OpenCode's JSON as it is
    const messages = (await s.messages()) as any[];
    const turn = messages.filter((message) => message.info?.role === "user").at(-1)?.info?.id;
    const reverted = await s.http("POST", `/session/${s.sessionId}/revert`, { messageID: turn });
    g.save("revert.txt", `revert to ${turn}: ${reverted.status}\n${reverted.text.slice(0, 600)}\n`);
    await s.prompt("Go on with the next step.");
    await g.read(s, 4, "behind the undo");
    await Bun.sleep(5_000);
    g.dump("s1");
    g.save("session-messages.json", await s.messages());
    g.save("jobs.json", g.jobs());
    const listed = await g.list(s, "s1");
    g.save("told.json", s.told);
    const same = g.lastConversation("Go on with the next step.")?.body;
    await s.close();
    sitting = undefined;
    sitting = await g.user.open(undefined, true);
    const second = sitting;
    await second.prompt(QUESTION);
    g.dump("s2");
    const block = blockOf(g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(QUESTION))?.body);
    g.save("s2-block.txt", block || "(no block)");
    const count = (hay: string, word: string) => hay.split(word).length - 1;
    const rows = [
        ["quokka-1001", "typed as a message, not taken back"],
        ["wallaby-1013", "typed into the answer box of a turn that the person then took back"],
    ].map(([word, who]) => ({ word, who, requestBehindTheUndo: count(JSON.stringify(same ?? ""), word as string), jobs: count(JSON.stringify(g.jobs()), word as string), list: count(listed, word as string), nextBlock: count(block, word as string) }));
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
