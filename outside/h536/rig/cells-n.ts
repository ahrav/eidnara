// Cells N1 and N2 of outside seat h536, for the default branch behind pull request #2721 (a `retire` of a host's
// reference names its order): a `retire` with no `order`, as a host of yesterday's build sends it (N1), and a host
// whose count of hand-ins fell back, doing what the section on a `write`'s request now says (N2).
import { Rec, cutoff, findLine, referLine, rid, truth, word } from "./lib";
import { keep, open } from "./cells-a";

const K = "docs/plan-7";
const F = ["harbor plan", "team north"];
const which = process.argv[2] ?? "N1";
const retire = (handle: string, writeId: string, revision: number, order?: number) => ({
    write: {
        request_id: rid("w"),
        handle,
        source: "host_references",
        write_id: writeId,
        deadline_ms: 5000,
        retire: order === undefined ? { key: K, revision } : { key: K, revision, order },
    },
});

if (which === "N1") {
    const rec = new Rec("N1-a-retire-with-no-order");
    const ws = `n1-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 1, F), cutoff(5000));
    rec.note("the host's record is deleted; the host is one written for the contract as it stood until 11:17 UTC on 1 January");
    const old = await a.gw.ask(retire(a.h, "wid-retire-1", 7), cutoff(5000));
    const found = await a.gw.ask(findLine(a.h, "harbor"), cutoff(5000));
    const now = await a.gw.ask(retire(a.h, "wid-retire-1", 7, 1), cutoff(5000));
    await a.gw.close();
    const store = await truth(rec, ws, "harbor");
    keep({
        cell: rec.cell,
        event: "a mismatched version of the host's own program: a retire of host_references with no order, as the contract gave it until pull request #2721",
        steps: [`refer order 1 -> ${word(first)}`, `retire with no order -> ${JSON.stringify(old)}`, `Find -> ${JSON.stringify(found.results)}`, `retire with order 1 -> ${word(now)}`],
        stands_in_host: [],
        stands_in_store: store,
        told: "malformed_request; written",
        gap: "yes: the refusal, and the log's fault (in the record)",
        once: Array.isArray(store) && store.length === 0 ? "yes" : "NO",
        absent: "yes, behind the retire that names its order",
    });
} else {
    const rec = new Rec("N2-a-count-that-fell-back-by-the-new-words");
    const ws = `n2-${Date.now()}`;
    const a = await open(rec, "A", ws);
    const first = await a.gw.ask(referLine(a.h, "wid-refer-1", K, 7, 5, F), cutoff(5000));
    rec.note("the host restarts and its count begins again at 1; the record is deleted");
    const low = await a.gw.ask(retire(a.h, "wid-retire-1", 7, 1), cutoff(5000));
    const found = await a.gw.ask(findLine(a.h, "harbor"), cutoff(5000));
    rec.note(`why: row changed, "where it does not, it sends a new retire with the order of its newest hand-in of the key, or, where its count fell back, with the one that the section on a write's request gives"; that section, "at an order above every order that it can have sent for it, answered or not, and leaves room below 2^53-1"`);
    const high = 2 ** 40;
    const above = await a.gw.ask(retire(a.h, "wid-retire-2", 7, high), cutoff(5000));
    rec.note("the record is made anew at revision 8; the host counts on from there");
    const anew = await a.gw.ask(referLine(a.h, "wid-refer-2", K, 8, high + 1, ["harbor plan"]), cutoff(5000));
    await a.gw.close();
    const store = await truth(rec, ws, "harbor");
    keep({
        cell: rec.cell,
        event: "a restart of the host whose count of hand-ins fell back, on the default branch behind #2721",
        steps: [
            `refer order 5 -> ${word(first)}`,
            `retire at order 1, the fallen count's -> ${JSON.stringify(low)}`,
            `Find -> ${JSON.stringify(found.results)}`,
            `retire at order 2^40 -> ${JSON.stringify(above)}`,
            `refer of the new record at order 2^40+1 -> ${JSON.stringify(anew)}`,
        ],
        stands_in_host: [`${K}@8`],
        stands_in_store: store,
        told: "changed with the host's own pair; written; written",
        gap: "yes: changed, and the row now says what it asks",
        once: Array.isArray(store) && store.length === 1 && store[0] === `${K}@8` ? "yes" : "NO",
        absent: "n/a",
    });
}
