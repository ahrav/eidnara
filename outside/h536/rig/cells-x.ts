// Cells L3 (a line that waits inside a running gateway), TM1 (a timeout, then memory off, then a deletion) and D1 (the
// causes of one word) of outside seat h536.
import { Gw, Rec, bind, cutoff, findLine, hostCommand, referLine, retireLine, rid, setConfig, signalDaemon, sleep, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const K = "docs/plan-7";
const F = ["harbor plan", "team north"];
const Q = "harbor";
const OFF = '{ "memory": { "enabled": false } }\n';
const ON = '{ "memory": { "enabled": true } }\n';
const show = (answer: Record<string, unknown>) => `${JSON.stringify(answer.results)} ${JSON.stringify(answer.sources)}`;
const same = (a: string[], b: string[] | string) => Array.isArray(b) && a.length === b.length && a.every((v, i) => v === b[i]);

async function l3() {
    const rec = new Rec("L3-retire-waits-inside-a-running-gateway");
    const ws = `l3-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    rec.note("the daemon makes no progress for 3 s (SIGSTOP); a reader's Find of 5,000 ms waits on it in gateway A, and the retire of 1,000 ms waits behind that Find inside A");
    signalDaemon(rec, "SIGSTOP");
    const slowFind = a.gw.ask(findLine(a.h, Q), cutoff(5000));
    await sleep(20);
    const retired = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7, 1000), cutoff(1000));
    rec.note("the access is granted again here; the host binds a new gateway, which answers once the daemon runs again");
    setTimeout(() => signalDaemon(rec, "SIGCONT"), 1750);
    let b: Awaited<ReturnType<typeof open>> | undefined;
    const binds: string[] = [];
    for (let i = 0; i < 8; i++) {
        const tried = await open(rec, `B${i}`, ws);
        binds.push(word(tried.bound));
        if (typeof tried.bound.handle === "string") {
            b = tried;
            break;
        }
        await tried.gw.close();
        await sleep(250);
    }
    if (b === undefined) throw new Error("no binding");
    const settled = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    const second = await b.gw.ask(referLine(b.h, "wid-refer-2", K, 7, 2, F), cutoff(5000));
    const found = await slowFind;
    await sleep(1500);
    await b.gw.close();
    await a.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a late reply: a retire that waits inside a running gateway behind a Find that waits on a daemon that makes no progress",
        steps: [
            `refer order 1 on A -> ${word(first)}`,
            `retire on A, behind the waiting Find -> ${word(retired)}`,
            `Binds of a new gateway -> ${binds.join(", ")}`,
            `same retire on B -> ${word(settled)}`,
            `refer order 2 on B -> ${word(second)}`,
            `A's Find -> ${word(found)}; A's answer to the late retire is in the record`,
        ],
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: "unavailable (own), written, written",
        gap: "yes",
        once: same([`${K}@7`], store) ? "yes: gateway A shed the line that waited inside it" : "NO",
        absent: "n/a",
    });
}

async function tm1() {
    const rec = new Rec("TM1-refer-deadline-then-off-then-deleted");
    const ws = `tm1-${Date.now()}`;
    setConfig(rec, ON);
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F, 2), cutoff(2));
    await a.gw.close();
    rec.note("the user turns memory off; the host's record is deleted; the host binds anew");
    setConfig(rec, OFF);
    const b = await open(rec, "B", ws);
    rec.note(`why: row unavailable, "Ahead of a retire of host_references, send each refer of its key whose outcome is unknown again ... behind a denied, send the retire on that same binding, and where it is denied as well, begin again with the refer on a later binding"`);
    const referOff = await b.gw.ask(referLine(b.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    const retireOff = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    await b.gw.close();
    rec.note("the user turns memory on again");
    setConfig(rec, ON);
    const c = await open(rec, "C", ws);
    const found = await c.gw.ask(findLine(c.h, Q), cutoff(5000));
    const referOn = await c.gw.ask(referLine(c.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    const retireOn = await c.gw.ask(retireLine(c.h, "wid-retire-1", K, 7), cutoff(5000));
    await c.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a timeout on the refer, then memory off, then the record's deletion, then memory on again",
        steps: [
            `refer order 1 (deadline_ms 2) -> ${word(first)}`,
            `same refer on B (off) -> ${word(referOff)}`,
            `retire on B (off) -> ${word(retireOff)}`,
            `Find on C (on again) -> ${show(found)}`,
            `same refer on C -> ${word(referOn)}`,
            `retire on C -> ${word(retireOn)}`,
        ],
        stands_in_host: [],
        stands_in_store: store,
        told: "unavailable, denied, denied, written, written",
        gap: "in part: denied names no cause",
        once: same([], store) ? "yes" : "NO",
        absent: Array.isArray(found.results) && found.results.length === 0 ? "yes" : "NO: the first Find behind the return named the deleted record's pair, whose hand-in the host had been told was unavailable and then denied",
    });
}

/** One retire that is denied for each cause that the row `denied` names for a write, and the gateway's log line of each. */
async function d1() {
    const rec = new Rec("D1-one-word-for-each-cause");
    const ws = `d1-${Date.now()}`;
    setConfig(rec, ON);
    const seen: string[] = [];
    const logOf = (gw: Gw) => gw;
    const note = (cause: string, answer: Record<string, unknown>) => seen.push(`${cause} -> ${JSON.stringify({ ...answer, request_id: "…" })}`);

    const a = await open(rec, "A", ws);
    await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    // 1. Bind's operations do not list write.
    const g1 = new Gw(rec, "no-write");
    const h1 = (await bind(g1, ws, { operations: ["find"] })).handle as string;
    note("Bind's operations list no write", await g1.ask(retireLine(h1, "wid-retire-1", K, 7), cutoff(5000)));
    await g1.close();
    // 2. The host has ended the source.
    const g2 = new Gw(rec, "ended");
    const h2 = (await bind(g2, ws, { operations: ["find", "write", "end"] })).handle as string;
    const ended = await g2.ask({ end: { request_id: rid("e"), handle: h2, source: "host_references" } }, 5000);
    rec.note(`end -> ${JSON.stringify(ended)}`);
    note("the host has ended the source", await g2.ask(retireLine(h2, "wid-retire-1", K, 7), cutoff(5000)));
    await g2.close();
    // 3. Memory is off when the binding is made.
    setConfig(rec, OFF);
    const g3 = new Gw(rec, "memory-off");
    const h3 = (await bind(g3, ws)).handle as string;
    note("the binding was made while memory was off", await g3.ask(retireLine(h3, "wid-retire-1", K, 7), cutoff(5000)));
    await g3.close();
    setConfig(rec, ON);
    // 4. A binding of version 1.
    const g4 = new Gw(rec, "version-1");
    const h4 = (await bind(g4, ws, { versions: [1] })).handle as string;
    note("the binding is of version 1", await g4.ask(retireLine(h4, "wid-retire-1", K, 7), cutoff(5000)));
    await g4.close();
    // 5. The workspace is archived.
    const archived = hostCommand(rec, ["workspace", "archive", "--workspace", ws, "--operator", "op-1"]);
    rec.note(`archive exit ${archived.status}`);
    const g6 = new Gw(rec, "archived");
    const h6 = (await bind(g6, ws)).handle as string;
    note("the workspace is archived", await g6.ask(retireLine(h6, "wid-retire-1", K, 7), cutoff(5000)));
    await g6.close();
    const restored = hostCommand(rec, ["workspace", "restore", "--workspace", ws, "--operator", "op-1"]);
    rec.note(`restore exit ${restored.status}`);
    await a.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "one retire denied for each of five causes that the row denied names for a write",
        steps: seen,
        stands_in_host: [`${K}@7`],
        stands_in_store: store,
        told: "denied, five times",
        gap: "the word is one; the record holds each line of the gateway's log",
        once: same([`${K}@7`], store) ? "yes" : "NO",
        absent: "n/a",
    });
}


async function a1() {
    const rec = new Rec("A1-deleted-while-the-workspace-is-archived");
    const ws = `a1-${Date.now()}`;
    setConfig(rec, ON);
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    rec.note("the operator archives the workspace; the host's record is deleted; gateway A, bound before, runs on");
    const archived = hostCommand(rec, ["workspace", "archive", "--workspace", ws, "--operator", "op-1"]);
    const deniedA = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7), cutoff(5000));
    const foundA = await a.gw.ask(findLine(a.h, Q), cutoff(5000));
    const b = await open(rec, "B", ws);
    const deniedB = await b.gw.ask(retireLine(b.h, "wid-retire-1", K, 7), cutoff(5000));
    await b.gw.close();
    hostCommand(rec, ["status"]);
    rec.note("the operator restores the workspace; a reader's question comes first");
    const restored = hostCommand(rec, ["workspace", "restore", "--workspace", ws, "--operator", "op-1"]);
    const foundBack = await a.gw.ask(findLine(a.h, Q), cutoff(5000));
    const paid = await a.gw.ask(retireLine(a.h, "wid-retire-1", K, 7), cutoff(5000));
    await a.gw.close();
    const store = await truth(rec, ws, Q);
    keep({
        cell: rec.cell,
        event: "a source deletion while the operator has the workspace archived; then restored",
        steps: [
            `refer order 1 -> ${word(first)}`,
            `archive -> exit ${archived.status}`,
            `retire on A, bound before the archive -> ${word(deniedA)}`,
            `Find on A under the archive -> ${show(foundA)}`,
            `retire on B, bound under the archive -> ${word(deniedB)}`,
            `restore -> exit ${restored.status}`,
            `Find on A behind the restore -> ${show(foundBack)}`,
            `same retire on A -> ${word(paid)}`,
        ],
        stands_in_host: [],
        stands_in_store: store,
        told: "denied, denied; written",
        gap: "in part: denied names no cause",
        once: same([], store) ? "yes" : "NO",
        absent: Array.isArray(foundBack.results) && foundBack.results.length === 0 ? "yes" : "NO: the first Find behind the restore named the deleted record's pair",
    });
}
const cells: Record<string, () => Promise<void>> = { L3: l3, TM1: tm1, D1: d1, A1: a1 };
for (const name of process.argv.slice(2)) await cells[name]!();
