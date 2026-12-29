// Seat h258: the acts behind a move to OpenCode 2, whose server no longer speaks the API that acts.ts drives. Each typed
// line is one `opencode run --standalone [--session ID] "<line>"`, as a person without the terminal interface types it.
// bun acts2.ts <tag> <n>
import { readFileSync } from "node:fs";
import { now, peerRecords, run, S, setCell, sleep } from "./lib";
import { short, Walk } from "./walk";
import { moveCorrection, moveMark, moveRule, NOTE2, TODOS } from "./words";

const [tag, nArg] = process.argv.slice(2) as [string, string];
const n = Number(nArg);
const person = "o";
const w = new Walk(person, `${S}/out/acts-${person}-${tag}.json`, { what: "acts2", tag, move: n });
const week = JSON.parse(readFileSync(`${S}/out/week-${person}.json`, "utf8")) as { oldSession: string };
const plain = (t: string): string => t.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "");

w.sh("before: the harness's release", "opencode --version");
w.sh("before: opencode plugin list", "timeout 60 opencode plugin list");
w.sh("before: eidnara daemon status", "eidnara daemon status");
w.sh("before: eidnara doctor", `cd "$HOME/eidnara-install" && eidnara doctor --harness opencode; echo "exit $?"`);

function sessions(): string[] {
    const listed = run("bash", ["-c", "timeout 60 opencode --standalone session list"], w.env, w.repo, 90_000);
    return plain(listed.out).split("\n").map((l) => /^(ses_\w+)/.exec(l)?.[1]).filter((x): x is string => Boolean(x));
}

async function typed(label: string, session: string | undefined, step: string, line: string, settleMs = 1500): Promise<string> {
    setCell(person, label);
    const from = peerRecords(person, label).length;
    const args = ["run", "--standalone", ...(session ? ["--session", session] : []), line];
    const done = run("timeout", ["240", "opencode", ...args], w.env, w.repo, 260_000);
    await sleep(settleMs);
    const all = peerRecords(person, label).slice(from);
    const talk = ["conversation", "refused-too-long", "harness_compaction"];
    w.note(step, { typed: short(line, 300), exit: done.status, printed: short(plain(done.out), 1500), modelWasSent: all.filter((r) => talk.includes(r.caller)).map(Walk.requestOf), otherCalls: Walk.callers(all.filter((r) => !talk.includes(r.caller))) });
    return plain(done.out);
}

function closed(label: string): void {
    const all = peerRecords(person, label);
    const talk = all.filter((r) => r.caller === "conversation");
    w.note(`${label}: closed`, {
        allCalls: Walk.callers(all),
        conversationRequests: talk.length,
        withoutBlock: talk.filter((r) => (r.marks?.block ?? 0) === 0).length,
        withoutEidnaraTools: talk.filter((r) => !(r.toolNames ?? []).some((t) => /^eidnara_/.test(t))).length,
        withoutTodowrite: talk.filter((r) => !(r.toolNames ?? []).includes("todowrite")).length,
        withoutSummary: talk.filter((r) => (r.marks?.summary ?? 0) === 0).length,
        toolNames: [...new Set(talk.flatMap((r) => r.toolNames ?? []))].sort(),
        agents: [...new Set(all.map((r) => `${r.caller}: ${r.agent}`))],
    });
}

// ---- the old session of the week
{
    const label = `${tag}-old`;
    const old = week.oldSession;
    await typed(label, old, `${label}: a typed message`, "Let us go on with the shop importer.", 2500);
    await typed(label, old, `${label}: /eidnara-status`, "/eidnara-status");
    const rule = moveRule(n, "old");
    await typed(label, old, `${label}: state a rule`, rule);
    await w.captured([label], [/zarquon\d+/.exec(rule)?.[0] as string], 30_000);
    const fix = moveCorrection(n, "old");
    await typed(label, old, `${label}: correct one (${fix.oldWord} to ${fix.newWord})`, fix.text);
    await w.captured([label], [fix.newWord], 30_000);
    const turns: Array<Record<string, unknown>> = [];
    for (let turn = 1; turn <= 4; turn++) {
        const from = peerRecords(person, label).length;
        const printed = await typed(label, old, `${label}: fold, filler turn ${turn}`, `Tell me about the move${n}topic${turn} module.\nFILL 48 move${n}topic${turn}`);
        const all = peerRecords(person, label).slice(from);
        turns.push({ turn, at: now(), printedChars: printed.length, requests: all.filter((r) => r.caller === "conversation" || r.caller === "refused-too-long").map((r) => ({ caller: r.caller, bytes: r.bytes, summaries: r.marks?.summary ?? 0, block: r.marks?.block ?? 0 })), summarizerCalls: all.filter((r) => r.caller === "history_summarizer").length });
    }
    w.note(`${label}: fold`, { summarizerCalls: peerRecords(person, label).filter((r) => r.caller === "history_summarizer").length, turns });
    await typed(label, old, `${label}: the harness's own compaction, once (/compact)`, "/compact", 3000);
    await typed(label, old, `${label}: a typed message behind the compaction`, "And the next step for the importer.", 2500);
    await typed(label, old, `${label}: search (eidnara_search)`, `CALL eidnara_search {"query":"zarquon07 smoke test profile"}`);
    await typed(label, old, `${label}: /eidnara-memory-mark list ${moveMark(n, "old")}`, `/eidnara-memory-mark list ${moveMark(n, "old")}`);
    await typed(label, old, `${label}: the to-do list (todowrite)`, `Go on with the list.\nCALL todowrite ${JSON.stringify({ todos: TODOS.todos.map((t, i) => (i === 0 ? { ...t, status: "completed" } : { ...t, status: "in_progress" })) })}`);
    closed(label);
}

// ---- a new session
{
    const label = `${tag}-new`;
    const before = new Set(sessions());
    await typed(label, undefined, `${label}: a typed message`, "Hello again.", 2500);
    const made = sessions().find((s) => !before.has(s));
    w.note(`${label}: the new session`, { session: made ?? "none found" });
    await typed(label, made, `${label}: /eidnara-status`, "/eidnara-status");
    const rule = moveRule(n, "new");
    await typed(label, made, `${label}: state a rule`, rule);
    await w.captured([label], [/zarquon\d+/.exec(rule)?.[0] as string], 30_000);
    const fix = moveCorrection(n, "new");
    await typed(label, made, `${label}: correct one (${fix.oldWord} to ${fix.newWord})`, fix.text);
    await w.captured([label], [fix.newWord], 30_000);
    await typed(label, made, `${label}: search (eidnara_search)`, `CALL eidnara_search {"query":"zarquon05 release tag profile"}`);
    await typed(label, made, `${label}: a note of the agent (eidnara_note)`, `Keep a note of where we are.\nCALL eidnara_note {"action":"write","content":"${NOTE2} (move ${n})"}`);
    await typed(label, made, `${label}: /eidnara-memory-mark list ${moveMark(n, "new")}`, `/eidnara-memory-mark list ${moveMark(n, "new")}`);
    closed(label);
}

w.sh("behind: eidnara daemon status", "eidnara daemon status");
w.sh("behind: eidnara doctor", `cd "$HOME/eidnara-install" && eidnara doctor --harness opencode; echo "exit $?"`);
w.sh("behind: the harness's release", "opencode --version");
w.sh("behind: OpenCode's own log, lines that name Eidnara at WARN or ERROR", `cd "$HOME/.local/share/opencode/log" && grep -i eidnara opencode.log | grep -E "level=(WARN|ERROR)" | sed -E 's/timestamp=[^ ]+ //; s/run=[^ ]+ //; s/ref=[^ ]+ //; s/http.span=[0-9]+ //' | cut -c1-420 | sort | uniq -c | sort -rn | head -12`);
w.out.ended = new Date().toISOString();
w.save();
console.log(`ACTS2-DONE ${tag} ${now()}`);
process.exit(0);
