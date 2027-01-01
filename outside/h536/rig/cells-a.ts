// Cells T (a deadline) and L (a late reply) of outside seat h536. Each cell is the life of one record's reference, with
// the host doing what the rows of "The caller's action for each word" say; `why` quotes the sentence it followed.
import { appendFileSync } from "node:fs";
import { Gw, RECORDS, Rec, bind, cutoff, findLine, referLine, retireLine, sleep, truth, word } from "./lib";

export interface Row {
    cell: string;
    event: string;
    steps: string[];
    stands_in_host: string[];
    stands_in_store: string[] | string;
    told: string;
    gap: string;
    once: string;
    absent: string;
}

export function keep(row: Row) {
    appendFileSync(`${RECORDS}/table.jsonl`, `${JSON.stringify(row)}\n`);
    console.log(JSON.stringify(row));
}

const same = (a: string[], b: string[] | string) => Array.isArray(b) && a.length === b.length && a.every((v, i) => v === b[i]);

export async function open(rec: Rec, name: string, ws: string) {
    const gw = new Gw(rec, name);
    const bound = await bind(gw, ws);
    return { gw, h: bound.handle as string, bound };
}

const K = "docs/plan-7";
const F = ["harbor plan", "team north"];
const Q = "harbor";

async function t1() {
    const rec = new Rec("T1-refer-deadline-record-stands");
    const ws = `t1-${Date.now()}`;
    const { gw, h } = await open(rec, "A", ws);
    const first = await gw.ask(referLine(h, "wid-refer-1", K, 7, 1, F, 2), cutoff(2));
    rec.note(`why: row unavailable, "its outcome is unknown; send it again a bounded number of times, each under a new request id but with the same write_id, form, pair and content"`);
    const between = await truth(rec, ws, Q, "between");
    const again = await gw.ask(referLine(h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a timeout (deadline_ms 2) on the first refer; the record stands",
        steps: [`refer order 1 -> ${word(first)}`, `store between: ${JSON.stringify(between)}`, `same refer again -> ${word(again)}`],
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: "unavailable, then written",
        gap: "yes: the answer unavailable",
        once: same([`${K}@7`], store) ? "yes" : "NO",
        absent: "n/a",
    });
}

async function t2() {
    const rec = new Rec("T2-refer-deadline-record-deleted");
    const ws = `t2-${Date.now()}`;
    const { gw, h } = await open(rec, "A", ws);
    const first = await gw.ask(referLine(h, "wid-refer-1", K, 7, 1, F, 2), cutoff(2));
    rec.note("the host's record is deleted here");
    rec.note(`why: row unavailable, "Ahead of a retire of host_references, send each refer of its key whose outcome is unknown again under the retry bound above, with its pair, order and fields unchanged, and defer the retire unless each such refer answers written, changed, missing or denied"`);
    const again = await gw.ask(referLine(h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    const retired = await gw.ask(retireLine(h, "wid-retire-1", K, 7), cutoff(5000));
    await gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a timeout (deadline_ms 2) on the first refer; the record is deleted before the host knows the outcome",
        steps: [`refer order 1 -> ${word(first)}`, `same refer again -> ${word(again)}`, `retire -> ${word(retired)}`],
        stands_in_host: [],
        stands_in_store: store,
        told: "unavailable, written, written",
        gap: "yes: the answer unavailable",
        once: same([], store) ? "yes" : "NO",
        absent: same([], store) ? "yes" : "NO",
    });
}

async function t3() {
    const rec = new Rec("T3-retire-deadline-then-granted-again");
    const ws = `t3-${Date.now()}`;
    const { gw, h } = await open(rec, "A", ws);
    const first = await gw.ask(referLine(h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    rec.note("the principal's access ends here: the host retires");
    const retired = await gw.ask(retireLine(h, "wid-retire-1", K, 7, 2), cutoff(2));
    const between = await truth(rec, ws, Q, "between");
    rec.note("the access is granted again here, at the same revision");
    rec.note(`why: row unavailable, "Ahead of a refer of host_references, settle each retire of its key whose outcome is unknown in the same way, and hold the refer back until that retire answers written, changed or missing"`);
    const settled = await gw.ask(retireLine(h, "wid-retire-1", K, 7), cutoff(5000));
    const second = await gw.ask(referLine(h, "wid-refer-2", K, 7, 2, F), cutoff(5000));
    await gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a timeout (deadline_ms 2) on a retire; the access is then granted again",
        steps: [`refer order 1 -> ${word(first)}`, `retire -> ${word(retired)}`, `store between: ${JSON.stringify(between)}`, `same retire again -> ${word(settled)}`, `refer order 2 -> ${word(second)}`],
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: "unavailable, written, written",
        gap: "yes: the answer unavailable",
        once: same([`${K}@7`], store) ? "yes" : "NO",
        absent: "n/a",
    });
}

async function t4() {
    const rec = new Rec("T4-retire-deadline-no-effect");
    const ws = `t4-${Date.now()}`;
    const { gw, h } = await open(rec, "A", ws);
    const first = await gw.ask(referLine(h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    rec.note("the host's record is deleted here");
    const retired = await gw.ask(retireLine(h, "wid-retire-1", K, 7, 1), cutoff(1));
    const found = await gw.ask(findLine(h, Q), cutoff(5000));
    rec.note(`why: row unavailable, "send it again a bounded number of times"`);
    const settled = await gw.ask(retireLine(h, "wid-retire-1", K, 7), cutoff(5000));
    await gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a timeout (deadline_ms 1) on the retire of a deleted record",
        steps: [`refer order 1 -> ${word(first)}`, `retire -> ${word(retired)}`, `a Find between: ${JSON.stringify(found.results)} ${JSON.stringify(found.sources)}`, `same retire again -> ${word(settled)}`],
        stands_in_host: [],
        stands_in_store: store,
        told: "unavailable, written",
        gap: "yes: the answer unavailable; the Find between names the deleted record's pair as complete and stale",
        once: same([], store) ? "yes" : "NO",
        absent: same([], store) ? "yes, behind the resend" : "NO",
    });
}

/** A retire that the gateway takes up late, behind the client's own cutoff, while the record comes back. */
async function lateRetire(cell: string, how: "left running" | "input closed" | "killed") {
    const rec = new Rec(cell);
    const ws = `${cell.slice(0, 3).toLowerCase()}-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    rec.note("the principal's access ends here: the host retires; gateway A is stopped by SIGSTOP and takes the line up late");
    a.gw.signal("SIGSTOP");
    const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7, 1000), cutoff(1000));
    rec.note("the access is granted again here, at the same revision");
    rec.note(`why: client rules, "a client that cannot wait ends the gateway and binds a new one"; row unavailable, "each once the earlier line has its answer or on a new gateway", and "hold the refer back until that retire answers written, changed or missing"`);
    if (how === "input closed") {
        rec.note(`why: client rules, "It may end its gateway by closing the gateway's input"`);
        a.gw.child.stdin.end();
    }
    if (how === "killed") {
        rec.note("the host kills gateway A, which no sentence of the contract asks of it");
        a.gw.signal("SIGKILL");
        await sleep(200);
    }
    const b = await open(rec, "B", ws);
    const settled = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    const second = await b.gw.ask(referLine(b.h, "wid-refer-2", K, 7, 2, F), cutoff(5000));
    const found = await b.gw.ask(findLine(b.h, Q), cutoff(5000));
    if (how !== "killed") {
        rec.note("gateway A runs again (SIGCONT)");
        a.gw.signal("SIGCONT");
    }
    await sleep(1500);
    const after = await b.gw.ask(findLine(b.h, Q), cutoff(5000));
    const store = await truth(rec, ws, Q);
    rec.note(`why: row written, "a further refer at a higher order brings it back"`);
    const third = await b.gw.ask(referLine(b.h, "wid-refer-3", K, 7, 3, F), cutoff(5000));
    const back = await truth(rec, ws, Q, "back");
    await b.gw.close();
    await a.gw.close();
    keep({
        cell: rec.cell,
        event: `a late reply: a retire taken up behind the client's cutoff (gateway A ${how}); the access is granted again meanwhile`,
        steps: [
            `refer order 1 on A -> ${word(first)}`,
            `retire on A -> ${word(retired)}`,
            `same retire on B -> ${word(settled)}`,
            `refer order 2 on B -> ${word(second)}`,
            `Find on B -> ${JSON.stringify(found.results)}`,
            `Find on B 1.5 s later -> ${JSON.stringify(after.results)} ${JSON.stringify(after.sources)}`,
            `refer order 3 on B -> ${word(third)}; store then ${JSON.stringify(back)}`,
        ],
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: "unavailable (own), written, written; the late answer of A is dropped by the client rule",
        gap: same([`${K}@7`], store) ? "yes" : "NO: no answer, report or log line of B says that the reference of order 2 is gone",
        once: same([`${K}@7`], store) ? "yes" : "NO: the one retire took effect twice, the second time on the later hand-in",
        absent: "n/a",
    });
}

async function l1() {
    const rec = new Rec("L1-refer-late-record-deleted");
    const ws = `l1-${Date.now()}`;
    const a = await open(rec, "A", ws);
    rec.note("gateway A is stopped by SIGSTOP and takes the line up late");
    a.gw.signal("SIGSTOP");
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F, 1000), cutoff(1000));
    rec.note(`why: row unavailable, "each once the earlier line has its answer or on a new gateway"`);
    const b = await open(rec, "B", ws);
    const again = await b.gw.ask(referLine(b.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    rec.note("the host's record is deleted here; no refer of the key has an unknown outcome left on B");
    const retired = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    rec.note("gateway A runs again (SIGCONT)");
    a.gw.signal("SIGCONT");
    await sleep(1500);
    const store = await truth(rec, ws, Q);
    await b.gw.close();
    await a.gw.close();
    keep({
        cell: rec.cell,
        event: "a late reply: a refer taken up behind the client's cutoff; the record is deleted meanwhile",
        steps: [`refer order 1 on A -> ${word(first)}`, `same refer on B -> ${word(again)}`, `retire on B -> ${word(retired)}`, "A runs again and answers the late line (see the record)"],
        stands_in_host: [],
        stands_in_store: store,
        told: "unavailable (own), written, written",
        gap: "yes: the client's own unavailable",
        once: same([], store) ? "yes" : "NO: the late refer brought the retired reference back",
        absent: same([], store) ? "yes" : "NO",
    });
}

const cells: Record<string, () => Promise<void>> = {
    T1: t1,
    T2: t2,
    T3: t3,
    T4: t4,
    L1: l1,
    L2: () => lateRetire("L2-retire-late-access-granted-again", "left running"),
    L2b: () => lateRetire("L2b-retire-late-input-closed", "input closed"),
    L2c: () => lateRetire("L2c-retire-late-gateway-killed", "killed"),
};

if (import.meta.main) {
    for (const name of process.argv.slice(2)) {
        await cells[name]!();
    }
}
