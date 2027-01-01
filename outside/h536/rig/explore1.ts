import { Gw, Rec, bind, cutoff, findLine, referLine, retireLine, signalDaemon, sleep, truth, word } from "./lib";

const rec = new Rec("explore1");
const ws = `x1-${Date.now()}`;
const gw = new Gw(rec, "g");
const bound = await bind(gw, ws);
const h = bound.handle as string;
console.log("bind", JSON.stringify(bound));
console.log("refer", JSON.stringify(await gw.ask(referLine(h, "wid-1", "doc-1", 7, 1, ["harbor plan"]), cutoff(5000))));
console.log("find", JSON.stringify(await gw.ask(findLine(h, "harbor"), cutoff(5000))));
console.log("retire", JSON.stringify(await gw.ask(retireLine(h, "wid-2", "doc-1", 7), cutoff(5000))));
console.log("find", JSON.stringify(await gw.ask(findLine(h, "harbor"), cutoff(5000))));

// A deadline of 1 ms, twenty new keys.
const tally: Record<string, number> = {};
for (let i = 0; i < 20; i++) {
    const answer = await gw.ask(referLine(h, `wid-d-${i}`, `fast-${i}`, 1, 1, ["quick lamp"], 1), cutoff(1));
    tally[word(answer)] = (tally[word(answer)] ?? 0) + 1;
    await sleep(50);
}
console.log("deadline 1 ms:", JSON.stringify(tally));
await sleep(500);
console.log("truth quick:", JSON.stringify(await truth(rec, ws, "quick")));

// The daemon stopped with SIGSTOP under a refer of 1,000 ms.
signalDaemon(rec, "SIGSTOP");
const t0 = Date.now();
const stalled = await gw.ask(referLine(h, "wid-s", "stall-1", 1, 1, ["stalled crane"], 1000), cutoff(1000));
console.log("stalled refer:", JSON.stringify(stalled), Date.now() - t0, "ms");
signalDaemon(rec, "SIGCONT");
await sleep(1500);
console.log("truth stalled:", JSON.stringify(await truth(rec, ws, "stalled")));
console.log("exit", await gw.close());
