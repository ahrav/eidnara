// What one person can read of the others' count from her own answers: the others of another workspace hold N parts,
// and she, who has none waiting, hands in single parts until one is not `accepted`.
import { Gateway, scene, stop } from "./lib";

const parts = (tag: string, from: number, n: number) => {
    const out = [];
    for (let i = from; i < from + n; i += 1) out.push({ id: `${tag}-${i}`, by: "user", text: `Keep rule ${tag} number ${i} as it stands.` });
    return out;
};
const rows: unknown[] = [];
for (const held of [8000, 8100]) {
    const s = scene(`hc${held}`);
    try {
        let left = held;
        for (let i = 0; left > 0; i += 1) {
            const g = new Gateway(s, `fill${i}`);
            await g.bind("annex", `filler-${i}`, "s-1");
            const mine = Math.min(1024, left);
            for (let at = 0; at < mine; at += 32) await g.offer(parts(`zqf${i}`, at, Math.min(32, mine - at)));
            left -= mine;
            await g.end();
        }
        const mirel = new Gateway(s, "mirel");
        await mirel.bind("ward", "mirel", "s-1");
        let accepted = 0;
        let ended = "none";
        for (let i = 0; i < 1100; i += 1) {
            const answer = await mirel.offer(parts("zqm", i, 1));
            if (answer.outcome !== "accepted") {
                ended = answer.outcome;
                break;
            }
            accepted += 1;
        }
        rows.push({ parts_that_wait_in_another_workspace: held, single_parts_of_hers_accepted: accepted, ended_by: ended, what_she_reads: 8192 - accepted });
        await mirel.end();
    } finally {
        stop(s);
    }
}
console.log(JSON.stringify(rows));
