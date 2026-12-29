// Seat h258: one session, a list of typed lines. bun say.ts <p|o> <label> <old|new> <line>...
// A line "CMD:/x" is one of the product's commands; "FOLD:n:word" is n long filler turns.
import { readFileSync } from "node:fs";
import { now, peerRecords, S, sleep } from "./lib";
import { short, Walk } from "./walk";
const [person, label, which, ...lines] = process.argv.slice(2) as string[];
const w = new Walk(person as string, `${S}/out/say-${person}-${label}.json`, { what: "say", label });
const week = JSON.parse(readFileSync(`${S}/out/week-${person}.json`, "utf8")) as { oldSession: string };
w.sh("the harness's release", w.harness === "pi" ? "pi --version" : "opencode --version");
const s = await w.open(label as string, which === "old" ? week.oldSession : undefined);
w.note(`${label}: opened`, { toldAtOpen: s.told.map((t) => short(t, 900)), stderrAtOpen: short(s.stderr().slice(-1500), 1500) });
for (const line of lines) {
    if (line.startsWith("CMD:")) await w.command(s, `${label}: ${line.slice(4)}`, line.slice(4));
    else if (line.startsWith("FOLD:")) {
        const [, count, word] = line.split(":");
        const turns: Array<Record<string, unknown>> = [];
        for (let turn = 1; turn <= Number(count); turn++) {
            const from = peerRecords(person as string, label as string).length;
            const toldFrom = s.told.length;
            let answer: string;
            try {
                answer = await s.prompt(`Tell me about the ${word}topic${turn} module.\nFILL 48 ${word}topic${turn}`);
            } catch (error) {
                answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
            }
            await sleep(1500);
            const all = peerRecords(person as string, label as string).slice(from);
            turns.push({ turn, at: now(), answerHead: answer.slice(0, 60), requests: all.filter((r) => r.caller === "conversation" || r.caller === "refused-too-long").map((r) => ({ caller: r.caller, bytes: r.bytes, messages: r.messages, summaries: r.marks?.summary ?? 0 })), summarizer: all.filter((r) => r.caller === "history_summarizer").map((r) => `${r.model} by ${/(pi|opencode)\/[\d.]+/.exec(r.agent ?? "")?.[0]}`), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 900)) });
        }
        w.note(`${label}: ${count} long turns`, { turns });
    } else await w.typed(s, label as string, `${label}: typed`, line, 2500);
}
await s.quit().catch(() => undefined);
const all = peerRecords(person as string, label as string);
w.note(`${label}: closed`, { stderrAtClose: short(s.stderr().slice(-1500), 1500), told: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 900)), callsByModelAndAgent: Object.entries(all.reduce((m: Record<string, number>, r) => { const k = `${r.caller} | ${r.model} | ${/(pi|opencode)\/[\d.]+/.exec(r.agent ?? "")?.[0]}`; m[k] = (m[k] ?? 0) + 1; return m; }, {})) });
w.save();
console.log(`SAY-DONE ${label} ${now()}`);
process.exit(0);
