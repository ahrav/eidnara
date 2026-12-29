// Seat h253: one person's scripted week with Eidnara. bun week.ts <person>
// Session 1: ten typed rules, a note of the agent. Session 2 (the long one, later "the old session"): ten more rules,
// filler turns until a summary of Eidnara's stands in a request, a second note, a search, and a last typed rule whose
// reading for memory the scripted model holds back, so that it waits. Then the harness is closed, as at a week's end.
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, peerDir, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";
import { NOTE, NOTE2, RULES, SESSION_RULE, WAITING } from "./words";

const person = process.argv[2] as string;
const harness = person.startsWith("p") ? "pi" : "opencode";
const env = personEnv(person);
const home = homeOf(person);
const repo = `${home}/work/shop`;
const rec = `${S}/out/rec/${person}`;
mkdirSync(rec, { recursive: true });
const out: Record<string, unknown> = { person, harness, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/week-${person}.json`, JSON.stringify(out, null, 1));
const short = (t: string, n = 1200): string => (t.length > n ? `${t.slice(0, n)} [cut at ${n} of ${t.length}]` : t);

interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; ref: string }
async function open(label: string): Promise<Open> {
    setCell(person, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${rec}/${label}.jsonl`);
        const state = (await pi.rpc("get_state")) as { data?: { sessionFile?: string; sessionId?: string } };
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit(), ref: state.data?.sessionFile ?? "" };
    }
    const oc = await OcSession.open(repo, env, `${rec}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), ref: oc.id };
}
async function typed(s: Open, label: string, what: string, line: string): Promise<string> {
    const from = peerRecords(person, label).length;
    const toldFrom = s.told.length;
    let answer: string;
    try {
        answer = await s.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(400);
    const sent = peerRecords(person, label).slice(from).filter((r) => r.caller === "conversation");
    steps.push({ step: what, at: now(), typed: short(line, 300), answered: short(answer, 500), requests: sent.map((r) => ({ bytes: r.bytes, messages: r.messages, marks: r.marks, eidnaraTools: (r.toolNames ?? []).filter((n) => /eidnara|todowrite/.test(n)) })), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
    save();
    return answer;
}
async function command(s: Open, what: string, line: string): Promise<string> {
    let said: string;
    try {
        said = await s.command(line);
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    steps.push({ step: what, at: now(), typed: line, said: short(said, 6000) });
    save();
    return said;
}
/** Waits until the extractor has named a memory for each of the rules numbered from..to. */
async function captured(labels: string[], fromRule: number, toRule: number, timeoutMs = 150_000): Promise<number> {
    const have = (): number => {
        const text = labels.flatMap((l) => peerRecords(person, l)).filter((r) => r.caller === "memory_capture").map((r) => r.reply?.text ?? "").join("\n");
        let n = 0;
        for (let i = fromRule; i <= toRule; i++) if (text.includes(`"content":"${RULES[i - 1]}`) || text.includes(`zarquon${String(i).padStart(2, "0")} profile before a merge.","quote"`)) n++;
        return n;
    };
    await waitFor(() => have() === toRule - fromRule + 1, timeoutMs, 500);
    await sleep(2500);
    steps.push({ step: `wait: rules ${fromRule} to ${toRule} read for memory`, at: now(), extractorNamed: have(), of: toRule - fromRule + 1 });
    save();
    return have();
}

rmSync(`${peerDir(person)}/delay`, { force: true });
// ---- session 1
{
    const label = "week-s1";
    const s = await open(label);
    out.session1 = s.ref;
    steps.push({ step: "S1 opened", at: now(), toldAtOpen: [...s.told] });
    await typed(s, label, "S1 hello", "Hello.");
    await sleep(3000);
    await command(s, "S1 /eidnara-status", "/eidnara-status");
    for (let i = 1; i <= 10; i++) await typed(s, label, `S1 rule ${i}`, RULES[i - 1] as string);
    await captured([label], 1, 10);
    await typed(s, label, "S1 the agent writes a note (eidnara_note)", `Please keep a note of this for later.\nCALL eidnara_note {"action":"write","content":"${NOTE}"}`);
    await command(s, "S1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await s.quit();
    steps.push({ step: "S1 closed", at: now() });
    save();
}
// ---- session 2, the long one
{
    const label = "week-s2";
    const s = await open(label);
    out.oldSession = s.ref;
    steps.push({ step: "S2 opened", at: now(), toldAtOpen: [...s.told] });
    const first = await typed(s, label, "S2 a rule for this session", SESSION_RULE);
    out.firstRequestOfS2 = first.slice(0, 100);
    for (let i = 11; i <= 20; i++) await typed(s, label, `S2 rule ${i}`, RULES[i - 1] as string);
    await captured(["week-s1", label], 11, 20);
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
        turns.push({ turn, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 60), requests: requests.map((r) => ({ bytes: r.bytes, messages: r.messages, summaries: r.marks?.summary ?? 0 })), summarizerCalls: all.filter((r) => r.caller === "history_summarizer").length, toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 400)) });
        out.fold = { foldedAtTurn: foldedAt, turns };
        save();
        if (foldedAt < 0 && requests.some((r) => (r.marks?.summary ?? 0) > 0)) foldedAt = turn;
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 3) break;
        if (foldedAt > 0 && turn >= foldedAt + 2) break;
    }
    out.fold = { foldedAtTurn: foldedAt, turns };
    await sleep(2000);
    await typed(s, label, "S2 the agent writes a second note behind the fold (eidnara_note)", `Keep a note of where we are.\nCALL eidnara_note {"action":"write","content":"${NOTE2}"}`);
    await typed(s, label, "S2 the agent searches memory (eidnara_search)", `CALL eidnara_search {"query":"zarquon03 migration profile"}`);
    await command(s, "S2 /eidnara-status (before the waiting message)", "/eidnara-status");
    // The last typed rule: the scripted model holds its reading back, so that it waits.
    writeFileSync(`${peerDir(person)}/delay`, "3600000");
    await typed(s, label, "S2 a last rule, whose reading for memory is held back", WAITING);
    await sleep(9000);
    await command(s, "S2 /eidnara-status (end)", "/eidnara-status");
    await s.quit();
    steps.push({ step: "S2 closed", at: now() });
    save();
}
const status = run("eidnara", ["daemon", "status"], env, repo);
steps.push({ step: "the week's end: eidnara daemon status", at: now(), status: status.status, said: short(status.out, 3000) });
out.ended = new Date().toISOString();
out.delayStands = existsSync(`${peerDir(person)}/delay`);
save();
console.log(`WEEK-DONE ${person} ${now()} fold at ${(out.fold as { foldedAtTurn: number }).foldedAtTurn}`);
process.exit(0);
