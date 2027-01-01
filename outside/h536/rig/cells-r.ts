// Cells R (a restart), V (a mismatched version) and L2d of outside seat h536.
import { Gw, Rec, bind, cutoff, daemonPid, findLine, hostCommand, referLine, retireLine, signalDaemon, sleep, startArgs, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const K = "docs/plan-7";
const F = ["harbor plan", "team north"];
const Q = "harbor";
const show = (answer: Record<string, unknown>) => `${JSON.stringify(answer.results)} ${JSON.stringify(answer.sources)}`;
const same = (a: string[], b: string[] | string) => Array.isArray(b) && a.length === b.length && a.every((v, i) => v === b[i]);

async function r1() {
    const rec = new Rec("R1-gateway-killed-behind-a-refer");
    const ws = `r1-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const pending = a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    a.gw.signal("SIGKILL");
    const first = await pending;
    const between = await truth(rec, ws, Q, "between");
    rec.note(`why: row unavailable, "After the gateway's output ends, start a new gateway and bind again", and "send it again ... with the same write_id, form, pair and content"`);
    const b = await open(rec, "B", ws);
    const again = await b.gw.ask(referLine(b.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await b.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a restart: the gateway is killed behind a refer's line",
        steps: [`refer order 1 on A -> ${word(first)}`, `store between: ${JSON.stringify(between)}`, `same refer on B -> ${word(again)}`],
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: "unavailable (own, output ended), written",
        gap: "yes: the output's end",
        once: same([`${K}@7`], store) ? "yes" : "NO",
        absent: "n/a",
    });
}

async function r2() {
    const rec = new Rec("R2-daemon-stopped-record-deleted");
    const ws = `r2-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    rec.note("the operator stops the daemon; the host's record is deleted while it is down");
    hostCommand(rec, ["stop"]);
    const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7), cutoff(5000));
    await sleep(300);
    const exitA = a.gw.ended ? String(a.gw.exit) : "still runs";
    rec.note(`why: row unavailable, "After the gateway's output ends, start a new gateway and bind again"`);
    const b = new Gw(rec, "B");
    const refused = await bind(b, ws);
    await b.close();
    hostCommand(rec, ["status"]);
    rec.note("the operator starts the daemon again");
    hostCommand(rec, startArgs());
    const c = await open(rec, "C", ws);
    const found = await c.gw.ask(findLine(c.h, Q), cutoff(5000));
    const again = await c.gw.ask(retireLine(c.h, "wid-retire-1", K, 7), cutoff(5000));
    await c.gw.close();
    await a.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a restart: the daemon is stopped and started; the record is deleted while it is down",
        steps: [
            `refer order 1 on A -> ${word(first)}`,
            `retire on A, daemon stopped -> ${word(retired)}; A's exit: ${exitA}`,
            `Bind on B, daemon stopped -> ${word(refused)}`,
            `Find on C, daemon started again -> ${show(found)}`,
            `same retire on C -> ${word(again)}`,
        ],
        stands_in_host: [],
        stands_in_store: store,
        told: "unavailable, daemon_unreachable, written",
        gap: "yes: unavailable and the gateway's end, then daemon_unreachable",
        once: same([], store) ? "yes" : "NO",
        absent: Array.isArray(found.results) && found.results.length === 0 ? "yes" : "NO: the first Find behind the restart named the deleted record's pair; the host's own fetch alone keeps it from the reader",
    });
}

async function r3() {
    const rec = new Rec("R3-daemon-killed-under-a-refer");
    const ws = `r3-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const pending = a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await sleep(2);
    signalDaemon(rec, "SIGKILL");
    const first = await pending;
    await sleep(300);
    const exitA = a.gw.ended ? String(a.gw.exit) : "still runs";
    hostCommand(rec, ["status"]);
    hostCommand(rec, startArgs());
    hostCommand(rec, ["status"]);
    const between = await truth(rec, ws, Q, "between");
    const b = await open(rec, "B", ws);
    const again = await b.gw.ask(referLine(b.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await b.gw.close();
    await a.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a restart: the daemon is killed 2 ms behind a refer's line and started again",
        steps: [`refer order 1 on A -> ${word(first)}; A's exit: ${exitA}`, `store behind the new start: ${JSON.stringify(between)}`, `same refer on B -> ${word(again)}`],
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: `${word(first)}, ${word(again)}`,
        gap: "yes",
        once: same([`${K}@7`], store) ? "yes" : "NO",
        absent: "n/a",
    });
}

async function r6() {
    const rec = new Rec("R6-host-restarts-and-its-count-falls-back");
    const ws = `r6-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 5, F), cutoff(5000));
    rec.note("the host restarts and its count of hand-ins begins again at 1; a field no longer holds, so it hands the record in again");
    const lower = await a.gw.ask(referLine(a.h, "wid-refer-2", K, 7, 1, ["harbor plan"]), cutoff(5000));
    const findOld = await a.gw.ask(findLine(a.h, "north"), cutoff(5000));
    rec.note("the record is deleted and retired, then made anew under the same key");
    const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7), cutoff(5000));
    const anew = await a.gw.ask(referLine(a.h, "wid-refer-3", K, 8, 2, ["harbor plan"]), cutoff(5000));
    const tries: string[] = [];
    for (const order of [3, 4, 5, 6]) {
        const answer = await a.gw.ask(referLine(a.h, `wid-refer-o${order}`, K, 8, order, ["harbor plan"]), cutoff(5000));
        tries.push(`order ${order} -> ${JSON.stringify(answer)}`);
        if (answer.outcome === "written") break;
    }
    await a.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a restart of the host whose count of hand-ins falls back",
        steps: [
            `refer order 5, fields ${JSON.stringify(F)} -> ${word(first)}`,
            `refer order 1, fields ["harbor plan"] -> ${JSON.stringify(lower)}`,
            `Find for the withdrawn word "north" -> ${show(findOld)}`,
            `retire -> ${word(retired)}`,
            `refer of the new record at order 2 -> ${JSON.stringify(anew)}`,
            ...tries,
        ],
        stands_in_host: [`${K}@8`],
        stands_in_store: store,
        told: "changed with the host's own pair; missing",
        gap: "in part: changed and missing are words; neither names the order that stands, and changed names the very pair that the host sent",
        once: same([`${K}@8`], store) ? "yes, behind the tries" : "NO",
        absent: "n/a",
    });
}

async function v1() {
    const rec = new Rec("V1-a-host-that-offers-version-1");
    const ws = `v1-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    await a.gw.close();
    rec.note("the host is rolled back to a client of version 1; its record is deleted meanwhile");
    const b = new Gw(rec, "B");
    const bound = await bind(b, ws, { versions: [1], sources: ["memory", "host_references"], operations: ["find", "read", "write"] });
    const h = bound.handle as string;
    const found = await b.ask(findLine(h, Q), cutoff(5000));
    rec.note(`against the client rule "a client sends it only where Bind's answer holds version 2", to read the word:`);
    const retired = await b.ask(retireLine(h, "wid-retire-1", K, 7), cutoff(5000));
    await b.close();
    const c = new Gw(rec, "C");
    const three = await bind(c, ws, { versions: [3] });
    await c.close();
    rec.note("the host is of version 2 again");
    const d = await open(rec, "D", ws);
    const foundBack = await d.gw.ask(findLine(d.h, Q), cutoff(5000));
    const paid = await d.gw.ask(retireLine(d.h, "wid-retire-1", K, 7), cutoff(5000));
    await d.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a mismatched version: the host binds under version 1, then offers version 3 alone, then version 2 again; the record is deleted meanwhile",
        steps: [
            `refer order 1 under version 2 -> ${word(first)}`,
            `Bind that offers [1] -> ${JSON.stringify(bound)}`,
            `Find of host_references under version 1 -> ${show(found)}`,
            `retire under version 1 -> ${JSON.stringify(retired)}`,
            `Bind that offers [3] -> ${JSON.stringify(three)}`,
            `Find under version 2 again -> ${show(foundBack)}`,
            `retire under version 2 -> ${word(paid)}`,
        ],
        stands_in_host: [],
        stands_in_store: store,
        told: "see the steps",
        gap: "yes: Bind's version and capabilities, and the words of the steps",
        once: same([], store) ? "yes" : "NO",
        absent: Array.isArray(foundBack.results) && foundBack.results.length === 0 ? "yes" : "NO: the first Find behind the return to version 2 named the deleted record's pair",
    });
}

async function l2d() {
    const rec = new Rec("L2d-retire-late-gateway-seen-gone-first");
    const ws = `l2d-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    a.gw.signal("SIGSTOP");
    const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7, 1000), cutoff(1000));
    rec.note("the access is granted again here; the host closes A's input and waits for A's exit before it goes on; A runs again 300 ms later");
    setTimeout(() => a.gw.signal("SIGCONT"), 300);
    const exit = await a.gw.close(2000);
    const b = await open(rec, "B", ws);
    const settled = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    const second = await b.gw.ask(referLine(b.h, "wid-refer-2", K, 7, 2, F), cutoff(5000));
    await sleep(1500);
    await b.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a late reply: a retire taken up behind the client's cutoff; the host sees gateway A gone before it sends the refer",
        steps: [`refer order 1 on A -> ${word(first)}`, `retire on A -> ${word(retired)}`, `A's input closed, A's exit awaited -> ${exit}`, `same retire on B -> ${word(settled)}`, `refer order 2 on B -> ${word(second)}`],
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: "unavailable (own), written, written",
        gap: "yes",
        once: same([`${K}@7`], store) ? "yes" : "NO",
        absent: "n/a",
    });
}

const cells: Record<string, () => Promise<void>> = { R1: r1, R2: r2, R3: r3, R6: r6, V1: v1, L2d: l2d };
for (const name of process.argv.slice(2)) await cells[name]!();
