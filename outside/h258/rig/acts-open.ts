// Seat h258: the harness is moved while a session of it is open. bun acts-open.ts <tag> <n> <move command...>
// Pi: the old session is opened on the release in use, one message is typed, the move is made in another shell
// (`pi update`), and the same open session goes on: a rule, a correction, a fold, Pi's own compaction, a search, a mark.
import { readFileSync } from "node:fs";
import { now, peerRecords, S, sleep } from "./lib";
import { short, Walk } from "./walk";
import { moveCorrection, moveMark, moveRule } from "./words";

const [tag, nArg, ...move] = process.argv.slice(2) as string[];
const n = Number(nArg);
const person = "p";
const w = new Walk(person, `${S}/out/acts-${person}-${tag}.json`, { what: "acts-open", tag, move: n });
const week = JSON.parse(readFileSync(`${S}/out/week-${person}.json`, "utf8")) as { oldSession: string };
const label = `${tag}-open`;
w.sh("before: the harness's release", "pi --version");
const s = await w.open(label, week.oldSession);
w.note(`${label}: opened`, { toldAtOpen: s.told.map((t) => short(t, 600)) });
await w.typed(s, label, `${label}: a typed message before the move`, "Before the update: where were we with the importer.", 2500);
w.sh("the move, in another shell, with the session open", move.join(" "), 240_000, { HTTPS_PROXY: "", NODE_EXTRA_CA_CERTS: "" });
w.sh("behind the move: the harness's release on disk", "pi --version");
try {
    await w.typed(s, label, `${label}: a typed message behind the move`, "Behind the update: let us go on.", 2500);
    await w.command(s, `${label}: /eidnara-status`, "/eidnara-status");
    const rule = moveRule(n, "old");
    await w.typed(s, label, `${label}: state a rule`, rule, 400);
    await w.captured([label], [/zarquon\d+/.exec(rule)?.[0] as string], 75_000);
    const fix = moveCorrection(n, "old");
    await w.typed(s, label, `${label}: correct one (${fix.oldWord} to ${fix.newWord})`, fix.text, 2500);
    await w.captured([label], [fix.newWord], 75_000);
    const turns: Array<Record<string, unknown>> = [];
    for (let turn = 1; turn <= 9; turn++) {
        const from = peerRecords(person, label).length;
        const toldFrom = s.told.length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the open${n}topic${turn} module.\nFILL 48 open${n}topic${turn}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1500);
        const all = peerRecords(person, label).slice(from);
        turns.push({ turn, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 80), requests: all.filter((r) => r.caller === "conversation").map((r) => ({ bytes: r.bytes, messages: r.messages, summaries: r.marks?.summary ?? 0, block: r.marks?.block ?? 0 })), summarizerCalls: all.filter((r) => r.caller === "history_summarizer").length, toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
    }
    w.note(`${label}: fold`, { summarizerCalls: peerRecords(person, label).filter((r) => r.caller === "history_summarizer").length, summarizerAgents: [...new Set(peerRecords(person, label).filter((r) => r.caller === "history_summarizer").map((r) => /pi\/[\d.]+/.exec(r.agent ?? "")?.[0]))], turns });
    const said = await s.compact().catch((e) => `NO ANSWER: ${String(e).slice(0, 900)}`);
    w.note(`${label}: Pi's own compaction, once`, { said: short(said, 1500) });
    await w.typed(s, label, `${label}: search (eidnara_search)`, `CALL eidnara_search {"query":"zarquon07 smoke test profile"}`);
    const word = moveMark(n, "old");
    const listed = await w.command(s, `${label}: /eidnara-memory-mark list ${word}`, `/eidnara-memory-mark list ${word}`);
    const id = /mem_[0-9a-f]{32}/.exec(listed)?.[0];
    if (id) {
        await w.command(s, `${label}: /eidnara-memory-mark mark_stale ${word}`, `/eidnara-memory-mark mark_stale ${id} --yes`);
        await w.command(s, `${label}: /eidnara-memory-mark list ${word} (behind the mark)`, `/eidnara-memory-mark list ${word}`);
    }
    await w.command(s, `${label}: /eidnara-status (end)`, "/eidnara-status");
} catch (error) {
    w.note(`${label}: a step failed`, { error: short(String(error), 1500) });
}
await s.quit().catch(() => undefined);
const all = peerRecords(person, label);
const talk = all.filter((r) => r.caller === "conversation");
w.note(`${label}: closed`, { stderrAtClose: short(s.stderr().slice(-2500), 2500), conversationRequests: talk.length, withoutBlock: talk.filter((r) => (r.marks?.block ?? 0) === 0).length, withoutEidnaraTools: talk.filter((r) => !(r.toolNames ?? []).some((t) => /^eidnara_/.test(t))).length, withoutSummary: talk.filter((r) => (r.marks?.summary ?? 0) === 0).length, allCalls: Walk.callers(all), agents: [...new Set(all.map((r) => `${r.caller}: ${/pi\/[\d.]+/.exec(r.agent ?? "")?.[0]}`))] });
const errors = readFileSync(`${S}/out/rec/${person}/${label}.jsonl`, "utf8").split("\n").filter((l) => /"type":"extension_error"/.test(l));
w.note("Pi's own extension_error events in the open session", { count: errors.length, errors: errors.slice(0, 10).map((l) => l.slice(0, 700)) });
w.sh("behind: eidnara doctor", `cd "$HOME/eidnara-install" && eidnara doctor --harness pi`);
w.out.ended = new Date().toISOString();
w.save();
console.log(`ACTS-OPEN-DONE ${tag} ${now()}`);
process.exit(0);
