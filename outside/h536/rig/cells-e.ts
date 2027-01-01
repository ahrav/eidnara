// Cell L2e of outside seat h536: the late retire of L2 against a hand-in under another revision of the host's own.
import { Rec, cutoff, findLine, referLine, retireLine, sleep, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const K = "docs/plan-7";
const F = ["harbor plan", "team north"];
const Q = "harbor";
const same = (a: string[], b: string[] | string) => Array.isArray(b) && a.length === b.length && a.every((v, i) => v === b[i]);

const rec = new Rec("L2e-retire-late-hand-in-under-another-revision");
const ws = `l2e-${Date.now()}`;
const a = await open(rec, "A", ws);
const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
rec.note("the principal's access ends here: the host retires; gateway A is stopped by SIGSTOP and takes the line up late");
a.gw.signal("SIGSTOP");
const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7, 1000), cutoff(1000));
rec.note("the access is granted again here; the host hands the record in under a revision of its own that no retire of it names: 8, with order 2");
const b = await open(rec, "B", ws);
const settled = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
const second = await b.gw.ask(referLine(b.h, "wid-refer-2", K, 8, 2, F), cutoff(5000));
rec.note("gateway A runs again (SIGCONT)");
a.gw.signal("SIGCONT");
await sleep(1500);
const after = await b.gw.ask(findLine(b.h, Q), cutoff(5000));
await b.gw.close();
await a.gw.close();
const store = await truth(rec, ws, Q);
keep({
    cell: rec.cell,
    event: "a late reply: a retire taken up behind the client's cutoff (gateway A left running); the access is granted again and the host hands the record in under another revision",
    steps: [
        `refer ${K}@7 order 1 on A -> ${word(first)}`,
        `retire ${K}@7 on A -> ${word(retired)}`,
        `same retire on B -> ${word(settled)}`,
        `refer ${K}@8 order 2 on B -> ${word(second)}`,
        `Find on B 1.5 s behind A's late answer -> ${JSON.stringify(after.results)}`,
    ],
    stands_in_host: [`${K}@8`],
    stands_in_store: store,
    told: "unavailable (own), written, written; A's late answer is in the record",
    gap: "yes",
    once: same([`${K}@8`], store) ? "yes: the late retire names a revision that stands no longer and takes nothing out" : "NO",
    absent: "n/a",
});
