// Seat h378 (use, usability; O5.3), walk J: the person answers and then stops the agent. The agent asks through
// the `question` tool; the person types a rule into the answer box; while the model's answer to it is still on its
// way the person presses stop (POST /session/<id>/abort, as Escape does). Then a new prompt, the list and the next
// session's block. The control is a rule typed as a message whose turn is stopped in the same way (H378_CONTROL=1).
import { blockOf, S } from "./cells";
import { ground, say } from "./harness";
import type { OcSitting } from "./lib";

const QUESTION = "What is left to do here?";
const CONTROL = process.env.H378_CONTROL === "1";
const g = await ground(process.env.H378_NAME ?? `walk-j${CONTROL ? "-control" : ""}`);
let held: (() => void) | undefined;
let holding = false;
let armed = false;
g.peer.holds = (captured) => {
    if (captured.caller !== "conversation" || captured.system.includes("You are a title generator")) return undefined;
    // The request behind the answer (or, for the control, the request of the typed rule's own turn) is kept back.
    if (holding || !armed) return undefined;
    holding = true;
    return new Promise<void>((resolve) => {
        held = resolve;
        setTimeout(resolve, 60_000);
    });
};

let sitting: OcSitting | undefined;
try {
    sitting = await g.user.open();
    const s = sitting;
    say("session", s.sessionId);
    await g.awake(s);
    await s.prompt(S.c0);
    const stop = async () => {
        for (const end = Date.now() + 60_000; !holding && Date.now() < end; await Bun.sleep(200));
        await Bun.sleep(1_000);
        const aborted = await s.http("POST", `/session/${s.sessionId}/abort`);
        say("stop pressed while the model's answer was on its way:", aborted.status, aborted.text.slice(0, 80));
        g.save("abort.txt", `POST /session/<id>/abort: ${aborted.status} ${aborted.text.slice(0, 200)}\n`);
        await Bun.sleep(1_000);
        held?.();
    };
    const stopping = stop();
    if (CONTROL) armed = true;
    if (CONTROL) await s.prompt(S.c11).catch((error) => say("the stopped turn:", String(error).slice(0, 200)));
    else
        await s
            .promptAsked("Go on with cell c12 and ask me what you need.", () => {
                armed = true;
                return [[S.c12]];
            })
            .catch((error) => say("the stopped turn:", String(error).slice(0, 200)));
    await stopping;
    g.save("session-messages-behind-the-stop.json", await s.messages());
    await s.prompt("Go on with the next step.");
    await g.read(s, 3, "behind the stop");
    await Bun.sleep(8_000);
    g.dump("s1");
    g.save("jobs.json", g.jobs());
    const listed = await g.list(s, "s1");
    g.save("told.json", s.told);
    g.save("status.txt", await s.command("eidnara-status", ""));
    const same = g.lastConversation("Go on with the next step.")?.body;
    g.save("request-behind-the-stop.json", same);
    await s.close();
    sitting = undefined;
    sitting = await g.user.open(undefined, true);
    const second = sitting;
    await second.prompt(QUESTION);
    g.dump("s2");
    const block = blockOf(g.conversations().findLast((raw) => JSON.stringify(raw.body).includes(QUESTION))?.body);
    g.save("s2-block.txt", block || "(no block)");
    const count = (hay: string, word: string) => hay.split(word).length - 1;
    const word = CONTROL ? "taipan-1012" : "wallaby-1013";
    const rows = [
        { word: "quokka-1001", who: "typed as a message, its turn not stopped", requestBehindTheStop: count(JSON.stringify(same ?? ""), "quokka-1001"), jobs: count(JSON.stringify(g.jobs()), "quokka-1001"), list: count(listed, "quokka-1001"), nextBlock: count(block, "quokka-1001") },
        { word, who: CONTROL ? "typed as a message, its turn stopped" : "typed into the answer box, the turn stopped behind the answer", requestBehindTheStop: count(JSON.stringify(same ?? ""), word), jobs: count(JSON.stringify(g.jobs()), word), list: count(listed, word), nextBlock: count(block, word) },
    ];
    g.save("table.json", rows);
    for (const row of rows) console.log(JSON.stringify(row));
    await second.close();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    held?.();
    await g.end(sitting);
}
