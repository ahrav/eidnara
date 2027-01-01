// Outside seat h499: the edges of a write's `basis` as answer lines, one workspace, no race. Each line of the output
// names what was sent and what the gateway answered, word for word. On a build without the member every line that
// names a basis is refused, which the first line shows.
//
// bun edges.ts <out.json>
import { writeFileSync } from "node:fs";
import { bound, endDaemon, startedDaemon, HOST, type Called, type Pair } from "./rig";

const [out] = process.argv.slice(2);
const root = await startedDaemon(`ed-${process.pid}`);
const lines: { what: string; answer: string }[] = [];
const note = (what: string, called: Called) => {
    lines.push({ what, answer: called.line });
    console.log(`${what}\n    ${called.line}`);
    return called.answer;
};
try {
    const a = await bound(root, "ws-ed", "p-1");
    const b = await bound(root, "ws-ed", "p-1");
    const other = await bound(root, "ws-ed-other", "p-1");
    const pairOf = (answer: any): Pair => ({ key: answer.key, revision: answer.revision });

    const first = pairOf(note("put A", await a.put("A: the harbor opens at six")));
    const second = pairOf(note("put B", await a.put("B: the ferry leaves at noon")));
    const made = note("put C over [A, B], both current", await a.put("C: made from A and B", [first, second]));
    note("Read of C's pair", await b.read(made.key, made.revision));

    // A correction of A on the second gateway, then writes over the old pair of A.
    const firstNow = pairOf(note("correct A on a second gateway", await b.correct(first.key, first.revision, "A: the harbor opens at seven")));
    note("put D over [A's old pair, B]", await a.put("D: made from the old A and B", [first, second]));
    note("put D over [B, A's old pair] (the stale pair second)", await a.put("D: made from B and the old A", [second, first]));
    note("Find for D: nothing was written", await a.find("made from", 10));
    note("put D over [A's new pair, B]", await a.put("D: made from the new A and B", [firstNow, second]));

    // A correct and a retire with a basis.
    const secondNow = pairOf(note("correct B over [A's new pair]", await a.correct(second.key, second.revision, "B: the ferry leaves at one", [firstNow])));
    note("correct B over [A's old pair]", await a.correct(secondNow.key, secondNow.revision, "B: the ferry leaves at two", [first]));
    note("correct of B's old pair over [A's new pair]: the write's own pair is judged as before", await a.correct(second.key, second.revision, "B: the ferry leaves at three", [firstNow]));
    note("retire of C over [A's old pair]", await a.write({ retire: { key: made.key, revision: made.revision } }, [first]));

    // A write sent again under its write_id once its basis has moved: the receipt answers ahead of the basis.
    const line = { handle: a.handle, source: "memory", write_id: "w-sent-again", deadline_ms: 5000, basis: [firstNow], put: { content: { category: "FACT", summary: "E: made from the new A", rationale: "" } } };
    note("put E over [A's new pair], write_id w-sent-again", await a.call("write", line));
    const firstLater = pairOf(note("correct A once more", await b.correct(firstNow.key, firstNow.revision, "A: the harbor opens at eight")));
    note("the same write sent again behind the correction", await a.call("write", line));
    note("the same write_id over another basis", await a.call("write", { ...line, basis: [firstLater] }));
    note("the same write_id with no basis", await a.call("write", { ...line, basis: undefined }));

    // A retired record and a key never written in a basis.
    note("retire B", await a.retire(secondNow.key, secondNow.revision));
    note("put F over [B's retired pair]", await a.put("F: made from the retired B", [secondNow]));
    note("put F over a key never written", await a.put("F: made from nothing", [{ key: "mem_00000000000000000000000000000000", revision: 1 }]));
    note("put F over a pair of another workspace", await other.put("F: made from a neighbour's record", [firstLater]));

    // The bounds of the member.
    const sixteen: Pair[] = [];
    for (let j = 0; j < 16; j++) sixteen.push(pairOf((await a.put(`G${j}: one of sixteen`)).answer));
    note("put H over 16 pairs", await a.put("H: made from sixteen", sixteen));
    note("put H over 17 pairs", await a.put("H: made from seventeen", [...sixteen, firstLater]));
    note("put H over an empty list", await a.put("H: made from none", []));
    note("put H over one pair named twice", await a.put("H: made from one twice", [firstLater, firstLater]));
    note("put H over a pair with a further member", await a.call("write", { ...line, write_id: "w-further", basis: [{ ...firstLater, label: "inferred" }] }));
    note("put H over a revision past 2^53-1", await a.put("H: made from a revision out of range", [{ key: firstLater.key, revision: 2 ** 53 }]));
    await Promise.all([a.close(), b.close(), other.close()]);
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify({ host: HOST, lines }, null, 1) + "\n");
