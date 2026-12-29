// Seat h258: one person's scripted week with Eidnara on the README's release of the harness. bun week.ts <p|o>
// Session 1: ten typed rules, a note of the agent, a to-do list. Session 2 (the long one, later "the old session"): five more
// rules, a correction of rule 3, filler turns until a summary of Eidnara's stands in a request, a second note, a search, and a
// last typed rule whose reading for memory the scripted model holds back, so that it waits. Then the harness is closed.
import { existsSync, rmSync, writeFileSync } from "node:fs";
import { now, peerDir, peerRecords, S, sleep } from "./lib";
import { short, Walk } from "./walk";
import { CORRECTION, NOTE, NOTE2, RULES, SESSION_RULE, TODOS, WAITING } from "./words";

const person = process.argv[2] as string;
const w = new Walk(person, `${S}/out/week-${person}.json`, { what: "week" });
const word = (i: number): string => `zarquon${String(i).padStart(2, "0")}`;

w.sh("the harness's release", w.harness === "pi" ? "pi --version" : "opencode --version");
rmSync(`${peerDir(person)}/delay`, { force: true });
// ---- session 1
{
    const label = "week-s1";
    const s = await w.open(label);
    w.out.session1 = s.ref;
    w.note("S1 opened", { toldAtOpen: [...s.told] });
    await w.typed(s, label, "S1 hello", "Hello.");
    await sleep(3000);
    await w.command(s, "S1 /eidnara-status", "/eidnara-status");
    for (let i = 1; i <= 10; i++) await w.typed(s, label, `S1 rule ${i}`, RULES[i - 1] as string, 400);
    await w.captured([label], Array.from({ length: 10 }, (_, i) => word(i + 1)));
    await w.typed(s, label, "S1 the agent writes a note (eidnara_note)", `Please keep a note of this for later.\nCALL eidnara_note {"action":"write","content":"${NOTE}"}`);
    await w.typed(s, label, "S1 the agent keeps a to-do list (todowrite)", `Keep a list of what is open.\nCALL todowrite ${JSON.stringify(TODOS)}`);
    await w.command(s, "S1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await s.quit();
    w.note("S1 closed", { stderrTail: short(s.stderr().slice(-1200), 1200) });
}
// ---- session 2, the long one
{
    const label = "week-s2";
    const s = await w.open(label);
    w.out.oldSession = s.ref;
    w.note("S2 opened", { toldAtOpen: [...s.told] });
    await w.typed(s, label, "S2 a rule for this session", SESSION_RULE);
    for (let i = 11; i <= 15; i++) await w.typed(s, label, `S2 rule ${i}`, RULES[i - 1] as string, 400);
    await w.captured(["week-s1", label], Array.from({ length: 5 }, (_, i) => word(i + 11)));
    await w.typed(s, label, "S2 a correction of rule 3", CORRECTION, 2500);
    await w.captured([label], ["zarquon33"], 60_000);
    let foldedAt = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let turn = 1; turn <= 30; turn++) {
        const from = peerRecords(person, label).length;
        const toldFrom = s.told.length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the topic${turn} module.\nFILL 48 topic${turn}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1200);
        const all = peerRecords(person, label).slice(from);
        const requests = all.filter((r) => r.caller === "conversation");
        turns.push({ turn, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 60), requests: requests.map((r) => ({ bytes: r.bytes, messages: r.messages, summaries: r.marks?.summary ?? 0, block: r.marks?.block ?? 0 })), summarizerCalls: all.filter((r) => r.caller === "history_summarizer").length, toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 400)) });
        w.out.fold = { foldedAtTurn: foldedAt, turns };
        w.save();
        if (foldedAt < 0 && requests.some((r) => (r.marks?.summary ?? 0) > 0)) foldedAt = turn;
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 3) break;
        if (foldedAt > 0 && turn >= foldedAt + 2) break;
    }
    w.out.fold = { foldedAtTurn: foldedAt, turns };
    await sleep(2000);
    await w.typed(s, label, "S2 the agent writes a second note behind the fold (eidnara_note)", `Keep a note of where we are.\nCALL eidnara_note {"action":"write","content":"${NOTE2}"}`);
    await w.typed(s, label, "S2 the agent searches memory (eidnara_search)", `CALL eidnara_search {"query":"zarquon07 smoke test profile"}`);
    await w.command(s, "S2 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await w.command(s, "S2 /eidnara-status (before the waiting message)", "/eidnara-status");
    // The last typed rule: the scripted model holds its reading back, so that it waits.
    writeFileSync(`${peerDir(person)}/delay`, "3600000");
    await w.typed(s, label, "S2 a last rule, whose reading for memory is held back", WAITING);
    await sleep(9000);
    await w.command(s, "S2 /eidnara-status (end)", "/eidnara-status");
    await s.quit();
    w.note("S2 closed", { stderrTail: short(s.stderr().slice(-1200), 1200) });
}
w.sh("the week's end: eidnara daemon status", "eidnara daemon status");
w.sh("the week's end: eidnara doctor", `cd "$HOME/eidnara-install" && eidnara doctor --harness ${w.harness}`);
w.out.ended = new Date().toISOString();
w.out.delayStands = existsSync(`${peerDir(person)}/delay`);
w.save();
console.log(`WEEK-DONE ${person} ${now()} fold at ${(w.out.fold as { foldedAtTurn: number }).foldedAtTurn}`);
process.exit(0);
