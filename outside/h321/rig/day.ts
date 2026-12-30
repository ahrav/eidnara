// Seat h321 (after h258's week.ts): one person's scripted day with Eidnara, in two projects under one data root. bun day.ts <p|o|pr|or>
// Session 1 (shop): six typed rules, a note of the agent. Session 2 (shop, later "the old session"): three more rules, a correction of
// rule 3, filler turns until a summary of Eidnara's stands in a request, a search. Session 3 (depot, the neighbour): three rules.
import { now, peerRecords, S, sleep } from "./lib";
import { short, Walk } from "./walk";
import { CORRECTION, NOTE, RULES, SESSION_RULE } from "./words";

const person = process.argv[2] as string;
const w = new Walk(person, `${S}/out/day-${person}.json`, { what: "day" });
const word = (i: number): string => `zarquon${String(i).padStart(2, "0")}`;
export const DEPOT_RULES = ["crane check", "pallet count", "gate log"].map((thing, i) => `In the depot we always run the ${thing} with the zarquon9${i + 1} profile before a merge.`);

w.sh("the harness's release", w.harness === "pi" ? "pi --version" : "opencode --version");
{
    const label = "day-s1";
    const s = await w.open(label);
    w.out.session1 = s.ref;
    w.note("S1 opened", { toldAtOpen: [...s.told] });
    await w.typed(s, label, "S1 hello", "Hello.");
    await sleep(3000);
    await w.command(s, "S1 /eidnara-status", "/eidnara-status");
    for (let i = 1; i <= 6; i++) await w.typed(s, label, `S1 rule ${i}`, RULES[i - 1] as string, 400);
    await w.captured([label], Array.from({ length: 6 }, (_, i) => word(i + 1)));
    await w.typed(s, label, "S1 the agent writes a note (eidnara_note)", `Please keep a note of this for later.\nCALL eidnara_note {"action":"write","content":"${NOTE}"}`);
    await w.command(s, "S1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await s.quit();
    w.note("S1 closed", { stderrTail: short(s.stderr().slice(-1200), 1200) });
}
{
    const label = "day-s2";
    const s = await w.open(label);
    w.out.oldSession = s.ref;
    w.note("S2 opened", { toldAtOpen: [...s.told] });
    await w.typed(s, label, "S2 a rule for this session", SESSION_RULE);
    for (let i = 7; i <= 9; i++) await w.typed(s, label, `S2 rule ${i}`, RULES[i - 1] as string, 400);
    await w.captured(["day-s1", label], Array.from({ length: 3 }, (_, i) => word(i + 7)));
    await w.typed(s, label, "S2 a correction of rule 3", CORRECTION, 2500);
    await w.captured([label], ["zarquon33"], 60_000);
    let foldedAt = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let turn = 1; turn <= 30; turn++) {
        const from = peerRecords(person, label).length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the topic${turn} module.\nFILL 48 topic${turn}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1200);
        const requests = peerRecords(person, label).slice(from).filter((r) => r.caller === "conversation");
        turns.push({ turn, at: now(), answerChars: answer.length, requests: requests.map((r) => ({ bytes: r.bytes, messages: r.messages, summaries: r.marks?.summary ?? 0, block: r.marks?.block ?? 0 })) });
        if (foldedAt < 0 && requests.some((r) => (r.marks?.summary ?? 0) > 0)) foldedAt = turn;
        w.out.fold = { foldedAtTurn: foldedAt, turns };
        w.save();
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => Number(t.answerChars) < 400).length >= 3) break;
        if (foldedAt > 0 && turn >= foldedAt + 1) break;
    }
    w.out.fold = { foldedAtTurn: foldedAt, turns };
    await sleep(2000);
    await w.typed(s, label, "S2 the agent searches memory (eidnara_search)", `CALL eidnara_search {"query":"zarquon05 release tag profile"}`);
    await w.command(s, "S2 /eidnara-status (end)", "/eidnara-status");
    await s.quit();
    w.note("S2 closed", { stderrTail: short(s.stderr().slice(-1200), 1200) });
}
{
    const label = "day-s3";
    w.repo = `${w.home}/work/depot`;
    const s = await w.open(label);
    w.out.depotSession = s.ref;
    w.note("S3 (depot) opened", { toldAtOpen: [...s.told] });
    for (let i = 0; i < 3; i++) await w.typed(s, label, `S3 depot rule ${i + 1}`, DEPOT_RULES[i] as string, 400);
    await w.captured([label], ["zarquon91", "zarquon92", "zarquon93"]);
    await w.command(s, "S3 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await s.quit();
    w.note("S3 closed", { stderrTail: short(s.stderr().slice(-1200), 1200) });
    w.repo = `${w.home}/work/shop`;
}
w.sh("the day's end: eidnara daemon status", "eidnara daemon status");
w.sh("the day's end: eidnara doctor", `cd "$HOME/eidnara-install" && eidnara doctor --harness ${w.harness}`);
w.out.ended = new Date().toISOString();
w.save();
console.log(`DAY-DONE ${person} ${now()} fold at ${(w.out.fold as { foldedAtTurn: number }).foldedAtTurn}`);
process.exit(0);
