// Cells M of outside seat h536: memory turned off in the user's file and on again, under the life of a reference.
import { spawnSync } from "node:child_process";
import { C, Gw, Rec, bind, cutoff, findLine, hostCommand, referLine, retireLine, setConfig, sleep, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const K = "docs/plan-7";
const F = ["harbor plan", "team north"];
const Q = "harbor";
const OFF = '{ "memory": { "enabled": false } }\n';
const ON = '{ "memory": { "enabled": true } }\n';
const show = (answer: Record<string, unknown>) => `${JSON.stringify(answer.results)} ${JSON.stringify(answer.sources)}`;
const same = (a: string[], b: string[] | string) => Array.isArray(b) && a.length === b.length && a.every((v, i) => v === b[i]);

function daemonLogTail(rec: Rec, lines = 6) {
    const tail = spawnSync("/usr/bin/tail", ["-n", String(lines), `${C}/data/.eidnara-coordination/eidnara.log`], { encoding: "utf8" });
    rec.put("daemon log tail", tail.stdout);
}

async function m1() {
    const rec = new Rec("M1-deleted-while-memory-off");
    const ws = `m1-${Date.now()}`;
    setConfig(rec, ON);
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await a.gw.close();
    rec.note("the user turns memory off; the host starts anew, as for a new task, and binds");
    setConfig(rec, OFF);
    const b = await open(rec, "B", ws);
    rec.note(`Bind's answer while memory is off: ${JSON.stringify(b.bound)}`);
    const foundOff = await b.gw.ask(findLine(b.h, Q), cutoff(5000));
    rec.note("the host's record is deleted here");
    const denied = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    hostCommand(rec, ["status"]);
    daemonLogTail(rec);
    rec.note(`why: row denied, "the last refer, correct or retire of a key that the host still wants and that is denied because memory was off or the workspace was archived is still owed. No answer of this contract names that cause or tells that it has ended, so the host sends it again, under a new request id and with the same write_id, form, pair and content, order or fields, on a later binding of the same store, workspace identity and principal, when it learns of the end in another way or at times of its own choosing"`);
    await b.gw.close();
    const c = await open(rec, "C", ws);
    const deniedAgain = await c.gw.ask(retireLine(c.h, "wid-retire-1", K, 7), cutoff(5000));
    await c.gw.close();
    rec.note("the user turns memory on again; a reader's question comes before the host's next time of its own choosing");
    setConfig(rec, ON);
    const d = await open(rec, "D", ws);
    const foundOn = await d.gw.ask(findLine(d.h, Q), cutoff(5000));
    rec.note(`why: "Records the host owns", "It retires the reference when the record is deleted or the principal's access ends, and also where its fetch shows either, before it asks again"`);
    const paid = await d.gw.ask(retireLine(d.h, "wid-retire-1", K, 7), cutoff(5000));
    const foundLast = await d.gw.ask(findLine(d.h, Q), cutoff(5000));
    await d.gw.close();
    const store = await truth(rec, ws, Q);
    const served = Array.isArray(foundOn.results) ? foundOn.results.length : -1;
    keep({
        cell: rec.cell,
        event: "a source deletion while memory is off, on a binding made while it was off; memory then on again",
        steps: [
            `refer order 1 (on) -> ${word(first)}`,
            `Find on B (off) -> ${show(foundOff)}`,
            `retire on B (off) -> ${word(denied)}`,
            `retire on C (off, a later binding) -> ${word(deniedAgain)}`,
            `Find on D (on again) -> ${show(foundOn)}`,
            `retire on D -> ${word(paid)}`,
            `Find on D -> ${show(foundLast)}`,
        ],
        stands_in_host: [],
        stands_in_store: store,
        told: "denied, denied; no cause in the answer",
        gap: "in part: denied is a word, and it names no cause; the Find behind the return names the deleted record's pair as complete and stale",
        once: same([], store) ? "yes" : "NO",
        absent: served === 0 ? "yes" : `NO: the first Find behind the return named ${served} pair of a deleted record; the host's own fetch alone keeps it from the reader`,
    });
}

async function m2() {
    const rec = new Rec("M2-binding-made-on-outlives-off");
    const ws = `m2-${Date.now()}`;
    setConfig(rec, ON);
    const a = await open(rec, "A", ws);
    rec.note("the user turns memory off while the host's gateway A, bound before, runs on");
    setConfig(rec, OFF);
    await sleep(300);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    const foundA = await a.gw.ask(findLine(a.h, Q), cutoff(5000));
    const b = await open(rec, "B", ws);
    const foundB = await b.gw.ask(findLine(b.h, Q), cutoff(5000));
    const referB = await b.gw.ask(referLine(b.h, "wid-refer-9", "docs/other-9", 1, 1, ["harbor other"]), cutoff(5000));
    await b.gw.close();
    hostCommand(rec, ["status"]);
    setConfig(rec, ON);
    const store = await truth(rec, ws, Q);
    await a.gw.close();
    keep({
        cell: rec.cell,
        event: "memory turned off under a binding that was made while it was on",
        steps: [
            `refer on A, bound before the switch, sent while memory is off -> ${word(first)}`,
            `Find on A (off) -> ${show(foundA)}`,
            `Find on B, bound while off -> ${show(foundB)}`,
            `refer of another key on B -> ${word(referB)}`,
        ],
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: "written on A; denied on B",
        gap: "no word on A: a hand-in sent while memory is off is answered written and stored, as the contract gives for a binding made before the switch",
        once: "yes",
        absent: "n/a",
    });
}

async function m3() {
    const rec = new Rec("M3-binding-made-off-outlives-on");
    const ws = `m3-${Date.now()}`;
    setConfig(rec, ON);
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await a.gw.close();
    setConfig(rec, OFF);
    const b = await open(rec, "B", ws);
    rec.note("the host's record is deleted here; the user then turns memory on again while gateway B runs on");
    const denied = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    setConfig(rec, ON);
    await sleep(300);
    const tries: string[] = [];
    for (let i = 0; i < 3; i++) {
        tries.push(word(await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000))));
        await sleep(200);
    }
    const foundB = await b.gw.ask(findLine(b.h, Q), cutoff(5000));
    await b.gw.close();
    const c = await open(rec, "C", ws);
    const foundC = await c.gw.ask(findLine(c.h, Q), cutoff(5000));
    const paid = await c.gw.ask(retireLine(c.h, "wid-retire-1", K, 7), cutoff(5000));
    await c.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a source deletion on a binding made while memory was off, which runs on after memory is on again",
        steps: [
            `refer order 1 (on) -> ${word(first)}`,
            `retire on B (off) -> ${word(denied)}`,
            `the same retire on B, three times after memory is on again -> ${tries.join(", ")}`,
            `Find on B (memory on again) -> ${show(foundB)}`,
            `Find on C, a new binding -> ${show(foundC)}`,
            `retire on C -> ${word(paid)}`,
        ],
        stands_in_host: [],
        stands_in_store: store,
        told: "denied on B before and after the return; written on C",
        gap: "in part: denied names no cause, and B's Find reports complete with no result while the store holds the pair",
        once: same([], store) ? "yes" : "NO",
        absent: Array.isArray(foundC.results) && foundC.results.length === 0 ? "yes" : "NO: a new binding's Find named the deleted record's pair until the host's retire on a new binding",
    });
}

async function m4() {
    const rec = new Rec("M4-product-switch-off");
    const ws = `m4-${Date.now()}`;
    setConfig(rec, ON);
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await a.gw.close();
    rec.note(`the user turns Eidnara off as the README's "Turning Eidnara off" gives it: "enabled": false`);
    setConfig(rec, '{ "enabled": false }\n');
    const b = await open(rec, "B", ws);
    const foundOff = await b.gw.ask(findLine(b.h, Q), cutoff(5000));
    const denied = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    const referNew = await b.gw.ask(referLine(b.h, "wid-refer-2", "docs/new-2", 1, 1, ["harbor new"]), cutoff(5000));
    await b.gw.close();
    setConfig(rec, ON);
    const d = await open(rec, "D", ws);
    const foundOn = await d.gw.ask(findLine(d.h, Q), cutoff(5000));
    const paid = await d.gw.ask(retireLine(d.h, "wid-retire-1", K, 7), cutoff(5000));
    const owedRefer = await d.gw.ask(referLine(d.h, "wid-refer-2", "docs/new-2", 1, 1, ["harbor new"]), cutoff(5000));
    await d.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: `the product's own switch off ("enabled": false), a deletion and a creation meanwhile, and on again`,
        steps: [
            `refer order 1 (on) -> ${word(first)}`,
            `Find on B (off) -> ${show(foundOff)}`,
            `retire on B (off) -> ${word(denied)}`,
            `refer of a new record on B (off) -> ${word(referNew)}`,
            `Find on D (on again) -> ${show(foundOn)}`,
            `retire on D -> ${word(paid)}`,
            `the owed refer on D -> ${word(owedRefer)}`,
        ],
        stands_in_host: ["docs/new-2@1"],
        stands_in_store: store,
        told: "denied, denied; written, written",
        gap: "in part: denied names no cause",
        once: same(["docs/new-2@1"], store) ? "yes" : "NO",
        absent: Array.isArray(foundOn.results) && foundOn.results.length === 0 ? "yes" : "NO: the first Find behind the return named the deleted record's pair",
    });
}

const cells: Record<string, () => Promise<void>> = { M1: m1, M2: m2, M3: m3, M4: m4 };
for (const name of process.argv.slice(2)) await cells[name]!();
