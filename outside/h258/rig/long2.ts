// Seat h258: a new session on OpenCode 2 that grows by long turns, with the `compaction` key as Eidnara's setup left it
// or taken out. bun long2.ts <label> <turns>
import { now, peerRecords, run, S, setCell, sleep } from "./lib";
import { short, Walk } from "./walk";
const [label, turnsArg] = process.argv.slice(2) as [string, string];
const person = "o";
const w = new Walk(person, `${S}/out/long2-${label}.json`, { what: "long2", label });
const plain = (t: string): string => t.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "");
w.sh("the harness's release", "opencode --version");
w.sh("opencode.json", `cat "$HOME/.config/opencode/opencode.json"`);
const sessions = (): string[] => plain(run("bash", ["-c", "timeout 60 opencode --standalone session list"], w.env, w.repo, 90_000).out).split("\n").map((l) => /^(ses_\w+)/.exec(l)?.[1]).filter((x): x is string => Boolean(x));
setCell(person, label);
const before = new Set(sessions());
const first = run("timeout", ["240", "opencode", "run", "--standalone", "A new piece of work: the ledger export."], w.env, w.repo, 260_000);
const id = sessions().find((s) => !before.has(s));
w.note("the new session", { session: id, exit: first.status, printed: short(plain(first.out), 300) });
let errors = 0;
const turns: Array<Record<string, unknown>> = [];
for (let turn = 1; turn <= Number(turnsArg) && id; turn++) {
    const from = peerRecords(person, label).length;
    const done = run("timeout", ["240", "opencode", "run", "--standalone", "--session", id, `Tell me about the ledger${turn} module.\nFILL 48 ledger${turn}`], w.env, w.repo, 260_000);
    await sleep(800);
    const all = peerRecords(person, label).slice(from);
    const printed = plain(done.out);
    turns.push({ turn, at: now(), exit: done.status, printedChars: printed.length, printedHead: printed.replace(/\s+/g, " ").slice(0, 110), printedTail: printed.replace(/\s+/g, " ").slice(-90), requests: all.map((r) => `${r.caller}:${r.bytes}:${r.messages}msg:${(r.reply?.text ?? "").slice(0, 30)}`) });
    w.out.turns = turns;
    w.save();
    errors = done.status === 0 ? 0 : errors + 1;
    if (errors >= 3) break;
}
w.out.turns = turns;
w.save();
console.log(`LONG2-DONE ${label} ${now()} turns ${turns.length} lastExit ${turns.at(-1)?.exit}`);
process.exit(0);
