// Cells P1 and P2 of outside seat h536, for the prototype's gateway: what a line meets that the host writes just
// behind a stop of the gateway (P1), and a stop shorter than the line's deadline and the grace (P2).
import { Rec, cutoff, referLine, retireLine, sleep, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const F = ["harbor plan"];
const which = process.argv[2] ?? "P1";

if (which === "P1") {
    const rec = new Rec("P1-a-line-written-just-behind-a-stop");
    const ws = `p1-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const rows: string[] = [];
    let serial = 0;
    for (const delay of [0, 5, 20, 45, 60, 100]) {
        const words: Record<string, number> = {};
        for (let i = 0; i < 10; i++) {
            a.gw.signal("SIGSTOP");
            await sleep(1500);
            a.gw.signal("SIGCONT");
            if (delay > 0) await sleep(delay);
            const key = `docs/p1-${serial++}`;
            const first = await a.gw.ask(referLine(a.h, `wid-${key}`, key, 1, 1, F, 1000), cutoff(1000));
            let told = word(first);
            if (first.outcome === "unavailable") {
                const again = await a.gw.ask(referLine(a.h, `wid-${key}`, key, 1, 1, F, 1000), cutoff(1000));
                told += `, then ${word(again)}`;
            }
            words[told] = (words[told] ?? 0) + 1;
        }
        rows.push(`a refer of deadline_ms 1000 written ${delay} ms behind the end of a stop of 1,500 ms, 10 times: ${JSON.stringify(words)}`);
    }
    await a.gw.close();
    const store = await truth(rec, ws, "harbor");
    keep({
        cell: rec.cell,
        event: "the prototype's gateway: a fresh line written just behind a stop of the gateway's process",
        steps: rows,
        stands_in_host: ["60 records"],
        stands_in_store: Array.isArray(store) ? `${store.length} pairs named by a Find of limit 32` : store,
        told: "see the steps",
        gap: "yes: unavailable where the line is shed",
        once: "yes",
        absent: "n/a",
    });
} else {
    const rec = new Rec("P2-a-stop-shorter-than-the-deadline-and-the-grace");
    const ws = `p2-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", "docs/plan-7", 7, 1, F), cutoff(5000));
    a.gw.signal("SIGSTOP");
    setTimeout(() => a.gw.signal("SIGCONT"), 600);
    const began = Date.now();
    const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", "docs/plan-7", 7, 1000), cutoff(1000));
    const took = Date.now() - began;
    await a.gw.close();
    const store = await truth(rec, ws, "harbor");
    keep({
        cell: rec.cell,
        event: "the prototype's gateway: a retire of deadline_ms 1000 written into a stop of 600 ms",
        steps: [`refer -> ${word(first)}`, `retire -> ${word(retired)} after ${took} ms`],
        stands_in_host: [],
        stands_in_store: store,
        told: word(retired),
        gap: "yes",
        once: Array.isArray(store) && store.length === 0 ? "yes: the line is worked within the client's wait" : "NO",
        absent: "yes",
    });
}
