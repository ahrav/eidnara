// Cell L4 of outside seat h536: a retire under a daemon that makes no progress, answered `unavailable` by the gateway
// at the deadline; whether it takes effect once the daemon runs again, behind a later hand-in.
import { Rec, cutoff, findLine, referLine, retireLine, signalDaemon, sleep, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const K = "docs/plan-7";
const F = ["harbor plan", "team north"];
const same = (a: string[], b: string[] | string) => Array.isArray(b) && a.length === b.length && a.every((v, i) => v === b[i]);

const runs = Number(process.argv[2] ?? "1");
let stands = 0;
const seen: string[] = [];
const rec = new Rec("L4-retire-under-a-daemon-that-makes-no-progress");
for (let run = 0; run < runs; run++) {
    const ws = `l4-${Date.now()}`;
    const a = await open(rec, `A${run}`, ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    signalDaemon(rec, "SIGSTOP");
    const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7, 1000), cutoff(1000));
    signalDaemon(rec, "SIGCONT");
    rec.note("the access is granted again; the earlier line has its answer, so the host goes on with gateway A");
    const settled = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7), cutoff(5000));
    const second = await a.gw.ask(referLine(a.h, "wid-refer-2", K, 7, 2, F), cutoff(5000));
    await sleep(1500);
    const found = await a.gw.ask(findLine(a.h, "harbor"), cutoff(5000));
    await a.gw.close();
    const store = await truth(rec, ws, "harbor", `truth${run}`);
    if (same([`${K}@7`], store)) stands++;
    seen.push(`run ${run + 1}: refer -> ${word(first)}; retire under the stopped daemon -> ${word(retired)}; same retire -> ${word(settled)}; refer order 2 -> ${word(second)}; Find 1.5 s later -> ${JSON.stringify(found.results)}`);
}
keep({
    cell: rec.cell,
    event: `a timeout: a retire of deadline_ms 1000 under a daemon that makes no progress (SIGSTOP), which runs again at the answer; the access is granted again; ${runs} runs`,
    steps: seen,
    stands_in_host: [`${K}@7`],
    stands_in_store: `${stands} of ${runs} runs hold ${K}@7 at the end`,
    told: "unavailable (the gateway's), written, written",
    gap: "yes: the answer unavailable",
    once: stands === runs ? `yes, ${stands} of ${runs}` : `NO in ${runs - stands} of ${runs}`,
    absent: "n/a",
});
