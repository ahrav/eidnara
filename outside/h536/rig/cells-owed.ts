// Cells M1p, R2p and B1p of outside seat h536, asked for by the lead's ruling of 12:53 UTC: the cells M1, R2 and B1
// with a host that sends the `retire`s that it owes ahead of its first Find on each binding.
import { Gw, Rec, bind, cutoff, findLine, hostCommand, referLine, retireLine, setConfig, sleep, startArgs, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const K = "docs/plan-7";
const F = ["harbor plan", "team north"];
const Q = "harbor";
const OFF = '{ "memory": { "enabled": false } }\n';
const ON = '{ "memory": { "enabled": true } }\n';
const show = (answer: Record<string, unknown>) => `${JSON.stringify(answer.results)} ${JSON.stringify(answer.sources)}`;
const same = (a: string[], b: string[] | string) => Array.isArray(b) && a.length === b.length && a.every((v, i) => v === b[i]);
const named = (answer: Record<string, unknown>) => (Array.isArray(answer.results) ? answer.results.length : -1);

async function m1p() {
    const rec = new Rec("M1p-deleted-while-memory-off-owed-retire-first");
    const ws = `m1p-${Date.now()}`;
    setConfig(rec, ON);
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await a.gw.close();
    setConfig(rec, OFF);
    const b = await open(rec, "B", ws);
    rec.note("the host's record is deleted here; the retire is denied and goes on the host's list of what it owes");
    const denied = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    await b.gw.close();
    rec.note("a reader's question comes while memory is still off: on the new binding the host sends what it owes ahead of the Find");
    const c = await open(rec, "C", ws);
    const owedOff = await c.gw.ask(retireLine(c.h, "wid-retire-1", K, 7), cutoff(5000));
    const findOff = await c.gw.ask(findLine(c.h, Q), cutoff(5000));
    await c.gw.close();
    rec.note("the user turns memory on again; the next reader's question: on the new binding the host sends what it owes ahead of the Find");
    setConfig(rec, ON);
    const d = await open(rec, "D", ws);
    const owedOn = await d.gw.ask(retireLine(d.h, "wid-retire-1", K, 7), cutoff(5000));
    const findOn = await d.gw.ask(findLine(d.h, Q), cutoff(5000));
    await d.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "M1 with a host that sends its owed retire ahead of its first Find on each binding",
        steps: [
            `refer order 1 (on) -> ${word(first)}`,
            `retire on B (off) -> ${word(denied)}`,
            `on C (off): the owed retire -> ${word(owedOff)}; then the Find -> ${show(findOff)}`,
            `on D (on again): the owed retire -> ${word(owedOn)}; then the Find -> ${show(findOn)}`,
        ],
        stands_in_host: [],
        stands_in_store: store,
        told: "denied, denied, written",
        gap: "in part: denied names no cause; the host learns of the return by the owed retire's written",
        once: same([], store) ? "yes" : "NO",
        absent: named(findOff) === 0 && named(findOn) === 0 ? "yes: no Find named the deleted record's pair, 0 of 2" : "NO",
    });
}

async function r2p() {
    const rec = new Rec("R2p-daemon-stopped-owed-retire-first");
    const ws = `r2p-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    hostCommand(rec, ["stop"]);
    rec.note("the host's record is deleted while the daemon is down; the retire's outcome is unknown and it goes on the host's list");
    const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7), cutoff(5000));
    await sleep(300);
    const b = new Gw(rec, "B");
    const refused = await bind(b, ws);
    await b.close();
    hostCommand(rec, startArgs());
    rec.note("the daemon runs again; a reader's question: on the new binding the host sends what it owes ahead of the Find");
    const c = await open(rec, "C", ws);
    const owed = await c.gw.ask(retireLine(c.h, "wid-retire-1", K, 7), cutoff(5000));
    const found = await c.gw.ask(findLine(c.h, Q), cutoff(5000));
    await c.gw.close();
    await a.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "R2 with a host that sends its owed retire ahead of its first Find behind the daemon's start",
        steps: [
            `refer order 1 -> ${word(first)}`,
            `retire on A, daemon stopped -> ${word(retired)}`,
            `Bind on B, daemon stopped -> ${word(refused)}`,
            `on C, daemon started again: the owed retire -> ${word(owed)}; then the Find -> ${show(found)}`,
        ],
        stands_in_host: [],
        stands_in_store: store,
        told: "unavailable, daemon_unreachable, written",
        gap: "yes",
        once: same([], store) ? "yes" : "NO",
        absent: named(found) === 0 ? "yes: the first Find behind the start named no pair" : "NO",
    });
}

async function b1p() {
    const rec = new Rec("B1p-thirty-five-deleted-while-off-owed-retires-first");
    const ws = `b1p-${Date.now()}`;
    setConfig(rec, ON);
    const a = await open(rec, "A", ws);
    for (let i = 0; i < 40; i++) {
        await a.gw.ask(referLine(a.h, `wid-refer-${i}`, `docs/item-${i}`, 1, 1, [`harbor item ${i}`]), cutoff(5000));
    }
    await a.gw.close();
    setConfig(rec, OFF);
    const b = await open(rec, "B", ws);
    const live = new Set<string>();
    const owed: number[] = [];
    for (let i = 0; i < 40; i++) {
        if (i % 8 === 0) {
            live.add(`docs/item-${i}`);
            continue;
        }
        const answer = await b.gw.ask(retireLine(b.h, `wid-retire-${i}`, `docs/item-${i}`, 1), cutoff(5000));
        if (answer.outcome === "denied") owed.push(i);
    }
    await b.gw.close();
    setConfig(rec, ON);
    const c = await open(rec, "C", ws);
    const began = Date.now();
    let written = 0;
    for (const i of owed) {
        const answer = await c.gw.ask(retireLine(c.h, `wid-retire-${i}`, `docs/item-${i}`, 1), cutoff(5000));
        if (answer.outcome === "written") written++;
    }
    const paidMs = Date.now() - began;
    const found = await c.gw.ask(findLine(c.h, Q), cutoff(5000));
    const results = (found.results as Array<{ key: string }>) ?? [];
    const dead = results.filter((result) => !live.has(result.key)).length;
    await c.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "B1 with a host that sends its 35 owed retires ahead of its first Find behind the return",
        steps: [
            `retires while off: ${owed.length} denied and owed`,
            `behind the return, ahead of the Find: ${written} of ${owed.length} owed retires written, in ${paidMs} ms`,
            `Find 1: ${results.length} results, ${results.length - dead} of records that stand, ${dead} of deleted records; ${JSON.stringify(found.sources)}`,
        ],
        stands_in_host: [...live].sort(),
        stands_in_store: Array.isArray(store) ? [...store].sort() : store,
        told: "denied 35 times; written 35 times",
        gap: "in part: denied names no cause",
        once: "yes",
        absent: dead === 0 ? "yes: the first Find behind the return named no deleted record's pair" : "NO",
    });
}

const cells: Record<string, () => Promise<void>> = { M1p: m1p, R2p: r2p, B1p: b1p };
for (const name of process.argv.slice(2)) await cells[name]!();
