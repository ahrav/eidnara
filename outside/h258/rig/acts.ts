// Seat h258: the acts behind one move of the harness. bun acts.ts <p|o> <tag> <n>
// tag names the release in use (as r1100, r1120, r170; r1196, r1195, r11835); n is the move's number (0: the README's release).
// The old session of the week and a new one: state a rule, correct one, fold, the harness's own compaction once, search,
// mark a memory, close. Every request the scripted model got is in peer-<person>/logs/<tag>-old.jsonl and <tag>-new.jsonl.
import { readdirSync, readFileSync, rmSync } from "node:fs";
import { now, peerDir, peerRecords, S, sleep } from "./lib";
import { type Open, short, Walk } from "./walk";
import { moveCorrection, moveMark, moveRule, NOTE2, TODOS } from "./words";

const [person, tag, nArg] = process.argv.slice(2) as [string, string, string];
const n = Number(nArg);
const w = new Walk(person, `${S}/out/acts-${person}-${tag}.json`, { what: "acts", tag, move: n });
const week = JSON.parse(readFileSync(`${S}/out/week-${person}.json`, "utf8")) as { oldSession: string; session1: string };
const bin = w.harness === "pi" ? "pi" : "opencode";

w.sh("before: the harness's release", `${bin} --version`);
w.sh("before: eidnara daemon status", "eidnara daemon status");
w.sh("before: eidnara doctor", `cd "$HOME/eidnara-install" && eidnara doctor --harness ${w.harness}`);
rmSync(`${peerDir(person)}/delay`, { force: true });

async function session(label: string, ref: string | undefined, work: (s: Open) => Promise<void>): Promise<void> {
    let s: Open;
    try {
        s = await w.open(label, ref);
    } catch (error) {
        w.note(`${label}: THE SESSION DID NOT OPEN`, { error: short(String(error), 3000) });
        return;
    }
    w.note(`${label}: opened`, { ref: s.ref, toldAtOpen: s.told.map((t) => short(t, 900)), stderrAtOpen: short(s.stderr().slice(-2500), 2500) });
    try {
        await work(s);
    } catch (error) {
        w.note(`${label}: a step failed`, { error: short(String(error), 1500) });
    }
    await s.quit().catch(() => undefined);
    const all = peerRecords(person, label);
    const talk = all.filter((r) => r.caller === "conversation");
    w.note(`${label}: closed`, {
        stderrAtClose: short(s.stderr().slice(-2500), 2500),
        toldInAll: s.told.filter((t) => !/^\[setStatus\]/.test(t)).length,
        allCalls: Walk.callers(all),
        conversationRequests: talk.length,
        withoutBlock: talk.filter((r) => (r.marks?.block ?? 0) === 0).length,
        withoutEidnaraTools: talk.filter((r) => !(r.toolNames ?? []).some((t) => /^eidnara_/.test(t))).length,
        withoutTodowrite: talk.filter((r) => !(r.toolNames ?? []).includes("todowrite")).length,
        withoutSummary: talk.filter((r) => (r.marks?.summary ?? 0) === 0).length,
        agents: [...new Set(all.map((r) => `${r.caller}: ${r.agent}`))],
    });
}

async function mark(s: Open, label: string, word: string): Promise<void> {
    const listed = await w.command(s, `${label}: /eidnara-memory-mark list ${word}`, `/eidnara-memory-mark list ${word}`);
    const id = /mem_[0-9a-f]{32}/.exec(listed)?.[0];
    if (!id) {
        w.note(`${label}: mark a memory: no id was listed for ${word}`);
        return;
    }
    await w.command(s, `${label}: /eidnara-memory-mark mark_stale ${word}`, `/eidnara-memory-mark mark_stale ${id} --yes`);
    await w.command(s, `${label}: /eidnara-memory-mark list ${word} (behind the mark)`, `/eidnara-memory-mark list ${word}`);
}

// ---- the old session of the week
await session(`${tag}-old`, week.oldSession, async (s) => {
    const label = `${tag}-old`;
    await w.typed(s, label, `${label}: a typed message`, "Let us go on with the shop importer.", 2500);
    const first = peerRecords(person, label).filter((r) => r.caller === "conversation").at(-1);
    const summariesAtOpen = first?.marks?.summary ?? 0;
    await w.command(s, `${label}: /eidnara-status`, "/eidnara-status");
    const rule = moveRule(n, "old");
    await w.typed(s, label, `${label}: state a rule`, rule, 400);
    await w.captured([label], [/zarquon\d+/.exec(rule)?.[0] as string], 75_000);
    const fix = moveCorrection(n, "old");
    await w.typed(s, label, `${label}: correct one (${fix.oldWord} to ${fix.newWord})`, fix.text, 2500);
    await w.captured([label], [fix.newWord], 75_000);
    // fold: filler turns until the summarizer was asked again and a request holds more summaries than at the open
    const turns: Array<Record<string, unknown>> = [];
    let folded = -1;
    for (let turn = 1; turn <= 12; turn++) {
        const from = peerRecords(person, label).length;
        const toldFrom = s.told.length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the move${n}topic${turn} module.\nFILL 48 move${n}topic${turn}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1500);
        const all = peerRecords(person, label).slice(from);
        const requests = all.filter((r) => r.caller === "conversation" || r.caller === "refused-too-long");
        turns.push({ turn, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 80), requests: requests.map((r) => ({ caller: r.caller, bytes: r.bytes, messages: r.messages, summaries: r.marks?.summary ?? 0, block: r.marks?.block ?? 0 })), summarizerCalls: all.filter((r) => r.caller === "history_summarizer").length, toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
        const summarizerSoFar = peerRecords(person, label).filter((r) => r.caller === "history_summarizer").length;
        if (folded < 0 && summarizerSoFar > 0 && requests.some((r) => (r.marks?.summary ?? 0) > summariesAtOpen)) folded = turn;
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 3) break;
        if (folded > 0 && turn >= folded + 1) break;
    }
    w.note(`${label}: fold`, { summariesAtOpen, foldedAtTurn: folded, summarizerCalls: peerRecords(person, label).filter((r) => r.caller === "history_summarizer").length, summarizerAgents: [...new Set(peerRecords(person, label).filter((r) => r.caller === "history_summarizer").map((r) => r.agent))], turns });
    // the harness's own compaction, once
    {
        const from = peerRecords(person, label).length;
        const toldFrom = s.told.length;
        const said = await s.compact().catch((e) => `NO ANSWER: ${String(e).slice(0, 900)}`);
        await sleep(3000);
        w.note(`${label}: the harness's own compaction, once`, { said: short(said, 2500), modelWasSent: peerRecords(person, label).slice(from).map(Walk.requestOf), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 1200)) });
    }
    await w.typed(s, label, `${label}: a typed message behind the compaction`, "And the next step for the importer.", 2500);
    await w.typed(s, label, `${label}: search (eidnara_search)`, `CALL eidnara_search {"query":"zarquon07 smoke test profile"}`);
    await mark(s, label, moveMark(n, "old"));
    await w.typed(s, label, `${label}: the to-do list (todowrite)`, `Go on with the list.\nCALL todowrite ${JSON.stringify({ todos: TODOS.todos.map((t, i) => (i === 0 ? { ...t, status: "completed" } : { ...t, status: "in_progress" })) })}`);
    await w.command(s, `${label}: /eidnara-status (end)`, "/eidnara-status");
});

// ---- a new session
await session(`${tag}-new`, undefined, async (s) => {
    const label = `${tag}-new`;
    await w.typed(s, label, `${label}: a typed message`, "Hello again.", 2500);
    await w.command(s, `${label}: /eidnara-status`, "/eidnara-status");
    const rule = moveRule(n, "new");
    await w.typed(s, label, `${label}: state a rule`, rule, 400);
    await w.captured([label], [/zarquon\d+/.exec(rule)?.[0] as string], 75_000);
    const fix = moveCorrection(n, "new");
    await w.typed(s, label, `${label}: correct one (${fix.oldWord} to ${fix.newWord})`, fix.text, 2500);
    await w.captured([label], [fix.newWord], 75_000);
    await w.typed(s, label, `${label}: search (eidnara_search)`, `CALL eidnara_search {"query":"zarquon05 release tag profile"}`);
    await w.typed(s, label, `${label}: a note of the agent (eidnara_note)`, `Keep a note of where we are.\nCALL eidnara_note {"action":"write","content":"${NOTE2} (move ${n})"}`);
    await mark(s, label, moveMark(n, "new"));
    await w.command(s, `${label}: /eidnara-memory-mark list waitword99`, "/eidnara-memory-mark list waitword99");
    await w.command(s, `${label}: /eidnara-status (end)`, "/eidnara-status");
});

// ---- a third session, opened behind both: what its first request holds of the rules, the corrections and the marks
await session(`${tag}-check`, undefined, async (s) => {
    const label = `${tag}-check`;
    await w.typed(s, label, `${label}: a typed message`, "Good morning.", 2500);
    const last = peerRecords(person, label).filter((r) => r.caller === "conversation").at(-1);
    const raw = JSON.stringify(last?.body ?? last?.cut ?? "");
    const words = [...new Set(raw.match(/zarquon\d\d|waitword\d\d/g) ?? [])].sort();
    const inForce = [...new Set([...raw.matchAll(/with the (zarquon\d\d) profile before a merge/g)].map((m) => m[1] as string))].sort();
    w.note(`${label}: the made-up words in the first request of a session behind the acts`, { rulesGiven: inForce, rulesGivenCount: inForce.length, waiting: raw.includes("waitword99"), words, count: words.length });
});

w.sh("behind: eidnara daemon status", "eidnara daemon status");
w.sh("behind: eidnara doctor", `cd "$HOME/eidnara-install" && eidnara doctor --harness ${w.harness}`);
w.sh("behind: the harness's release (did it move by itself?)", `${bin} --version`);
if (w.harness === "opencode") w.sh("behind: OpenCode's own log, lines that name Eidnara at ERROR or WARN", `cd "$HOME/.local/share/opencode/log" 2>/dev/null && for f in $(ls -t | head -8); do grep -i -E "eidnara" "$f" | grep -E "^(ERROR|WARN)" | cut -c1-400; done | sort | uniq -c | sort -rn | head -40; echo "files: $(ls | wc -l)"`);
else {
    const names = readdirSync(`${S}/out/rec/${person}`).filter((f) => f.startsWith(`${tag}-`));
    const errors = names.flatMap((f) => readFileSync(`${S}/out/rec/${person}/${f}`, "utf8").split("\n").filter((l) => /"type":"extension_error"/.test(l)).map((l) => `${f}: ${l.slice(0, 700)}`));
    w.note("behind: Pi's own extension_error events in the three sessions", { count: errors.length, errors: errors.slice(0, 20) });
}
w.out.ended = new Date().toISOString();
w.save();
console.log(`ACTS-DONE ${person} ${tag} ${now()}`);
process.exit(0);
