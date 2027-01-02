// h717 run 16: with fifteen sessions bound, one operator's command that runs for a minute (an import of 8,192 lines)
// takes the sixteenth place: what a sixteenth session and a second command are answered meanwhile, and behind it.
import { writeFileSync } from "node:fs";
import { OUT, S, say, startRoot, transcriptTo, ws, wsAsync } from "./lib";
import { Session } from "./session";

transcriptTo("run16-transcript.log");
const A = "a";
startRoot(A);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const sessions: Session[] = [];
for (let n = 1; n <= 15; n++) sessions.push(await Session.open(A, n % 2 ? "ws-2" : "ws-12", `guest${n}`, `a-r16-${n}`));
row(`${sessions.filter((session) => session.bound.handle).length} host sessions bound`);
const importing = wsAsync(A, "import", process.env.H717_W ?? "big-copy", ["--from", `${S}/files/run2-big-at-bound.jsonl`, "--principal", "ana=ana"]);
let [refusedBinds, bound, refusedShows, read] = [0, 0, 0, 0];
let ended = false;
importing.then(() => (ended = true));
for (let n = 0; !ended && n < 40; n++) {
    await Bun.sleep(1500);
    if (ended) break;
    const late = await Session.open(A, "ws-2", `late${n}`, `a-r16-late-${n}`);
    if (late.bound.handle) {
        bound += 1;
        await late.close();
    } else refusedBinds += 1;
    const shown = ws(A, "show", "ws-14");
    shown.status === 0 ? (read += 1) : (refusedShows += 1);
}
const imported = await importing;
row(`the import of 8,192 lines: status ${imported.status}, ${imported.ms} ms: ${imported.out.trim().slice(0, 120)}`);
row(`while it ran: a sixteenth session's Bind: ${refusedBinds} refused with daemon_busy, ${bound} bound; a second command, show of ws-14: ${refusedShows} refused, ${read} read`);
const after = await Session.open(A, "ws-2", "guest16", "a-r16-after");
row(`behind it, a sixteenth session's Bind: ${after.bound.handle ? "bound" : JSON.stringify(after.bound)}`);
if (after.bound.handle) await after.close();
const again = ws(A, "show", "ws-14");
row(`behind it, show of ws-14: status ${again.status}: ${(again.out.trim() || again.err.trim()).split("\n")[0].slice(0, 120)}`);
for (const session of sessions) await session.close();
writeFileSync(`${OUT}/run16-table.txt`, rows.join("\n") + "\n");
say("run 16 ended");
process.exit(0);
