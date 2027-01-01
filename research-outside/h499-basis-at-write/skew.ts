// Outside seat h499: the write skew of a database, through the contract. Two hosts hold the same two pairs, A and B.
// The first corrects A from what B says, the second corrects B from what A says, at nearly one instant on two
// gateways of one daemon. Each correction names a record nobody else corrects, so on the tip both are written, each
// made from a pair that the other has just replaced. With a basis (the other record's pair) one of the two must lose.
//
// Modes: rules (a Read of the other record's pair, each `changed` followed, then the `correct`), rules+basis (the same
// Read, then the `correct` with the pair it holds of the other record as its basis), basis (no Read).
//
// A round is a skew where both corrections answer `written` and each host held the other's old pair when it wrote.
//
// bun skew.ts <out.json> <mode> [rounds=400] [seed=499]
import { writeFileSync } from "node:fs";
import { bound, endDaemon, seeded, spin, startedDaemon, HOST, type Called, type Gateway, type Pair } from "./rig";

const [out, mode, roundsArg, seedArg] = process.argv.slice(2);
if (!["rules", "rules+basis", "basis"].includes(mode)) throw new Error("mode: rules | rules+basis | basis");
const rounds = Number(roundsArg ?? 400);
const random = seeded(Number(seedArg ?? 499));
const reads = mode !== "basis";
const names = mode !== "rules";

interface Made {
    /** The pair of the other record that the host held when it sent its correction. */
    held: Pair;
    write: Called;
}

/** One host's turn: it corrects `own` from what `other` says. */
async function turn(host: Gateway, own: Pair, other: Pair, text: string): Promise<Made> {
    const held = { ...other };
    if (reads) {
        let read = await host.read(held.key, held.revision);
        for (let follows = 0; read.answer.outcome === "changed" && follows < 3; follows++) {
            held.key = read.answer.key;
            held.revision = read.answer.revision;
            read = await host.read(held.key, held.revision);
        }
        if (read.answer.outcome !== "content") throw new Error(`the other record reads ${read.line}`);
    }
    const write = await host.correct(own.key, own.revision, text, names ? [held] : undefined);
    return { held, write };
}

const root = await startedDaemon(`sk-${process.pid}`);
const tally = {
    rounds: 0,
    // Both written, each over the other's old pair: the skew.
    both_written_over_old_pairs: 0,
    // Both written, one of them behind a followed `changed`: one order of the two.
    both_written_one_behind_the_other: 0,
    one_written_one_changed_with_the_others_new_pair: 0,
    both_changed: 0,
    other: 0,
};
const samples: unknown[] = [];
try {
    const first = await bound(root, "ws-sk", "p-1");
    const second = await bound(root, "ws-sk", "p-1");
    for (let round = 0; round < rounds; round++) {
        const a = (await first.put(`A of round ${round}: ship when B says the build is green`)).answer;
        const b = (await first.put(`B of round ${round}: the build is green when A says the tests ran`)).answer;
        const pairA: Pair = { key: a.key, revision: a.revision };
        const pairB: Pair = { key: b.key, revision: b.revision };
        const delay = random() * 2;
        const [one, two] = await Promise.all([
            turn(first, pairA, pairB, `A of round ${round}, corrected from B`),
            spin(delay).then(() => turn(second, pairB, pairA, `B of round ${round}, corrected from A`)),
        ]);
        tally.rounds++;
        const written = (made: Made) => made.write.answer.outcome === "written";
        const heldOld = (made: Made, other: Pair) => made.held.revision === other.revision && made.held.key === other.key;
        const toldOf = (made: Made, other: Pair) =>
            made.write.answer.outcome === "changed" && made.write.answer.key === other.key && made.write.answer.revision === other.revision + 1;
        let cls: keyof typeof tally;
        if (written(one) && written(two)) {
            cls = heldOld(one, pairB) && heldOld(two, pairA) ? "both_written_over_old_pairs" : "both_written_one_behind_the_other";
        } else if ((written(one) && toldOf(two, pairA)) || (written(two) && toldOf(one, pairB))) {
            cls = "one_written_one_changed_with_the_others_new_pair";
        } else if (toldOf(one, pairB) && toldOf(two, pairA)) cls = "both_changed";
        else cls = "other";
        tally[cls]++;
        if (samples.length < 12 && (cls !== "both_written_one_behind_the_other" || samples.length < 2)) {
            samples.push({ round, class: cls, first: one.write.line, second: two.write.line, first_held: one.held, second_held: two.held });
        }
    }
    await Promise.all([first.close(), second.close()]);
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify({ host: HOST, mode, ...tally, samples }, null, 1) + "\n");
console.log(mode, JSON.stringify(tally));
