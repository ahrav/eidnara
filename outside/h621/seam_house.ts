// Seam "the corridor and the desks are the whole house's": the two bounds that the contract states over all workspaces
// of one daemon ("8,192 for all workspaces of one daemon", "at most sixteen [leases] for all workspaces of one daemon").
// One workspace under eight names fills the first; sixteen names hold the second. What a person of another workspace is
// answered then, and what she can tell of the others' count from her own answers.
import { Gateway, scene, stop } from "./lib";

const rows: Record<string, unknown> = {};
const s = scene("hs");
const parts = (tag: string, from: number, n: number) => {
    const out = [];
    for (let i = from; i < from + n; i += 1) out.push({ id: `${tag}-${i}`, by: "user", text: `Keep rule ${tag} number ${i} as it stands.` });
    return out;
};
/** Hands in up to `n` parts, 32 to an offer; returns how many offers were accepted and the first other word. */
async function fill(g: Gateway, tag: string, n: number) {
    let accepted = 0;
    for (let at = 0; at < n; at += 32) {
        const answer = await g.offer(parts(tag, at, Math.min(32, n - at)));
        if (answer.outcome !== "accepted") return { accepted_offers: accepted, ended_by: answer.outcome };
        accepted += 1;
    }
    return { accepted_offers: accepted, ended_by: "none" };
}
try {
    // The neighbour workspace: one person with one part that waits, handed in while the house is empty.
    const mirel = new Gateway(s, "mirel");
    await mirel.bind("ward", "mirel", "s-1");
    rows["0_mirel_offer_in_an_empty_house"] = (await mirel.offer(parts("zqm-first", 0, 1))).outcome;
    // Sixteen names of another workspace each hand one part in and take its lease.
    const crowd: Gateway[] = [];
    const leases: string[] = [];
    for (let i = 0; i < 16; i += 1) {
        const g = new Gateway(s, `crowd${i}`);
        await g.bind("annex", `name-${i}`, "s-1");
        await g.offer(parts(`zqc${i}`, 0, 1));
        const w = await g.work();
        leases.push(w.outcome);
        crowd.push(g);
        // The daemon admits five connections: each gateway ends once it holds its lease, and the lease stands.
        await g.end();
    }
    rows["1_sixteen_names_of_annex_take_a_lease_each"] = leases.join(" ");
    const t0 = Date.now();
    rows["2_mirel_work_while_sixteen_leases_stand"] = (await mirel.work()).outcome;
    // Ask once a second until work comes, at most 200 s (a lease lasts at most 180 s).
    let waited = -1;
    for (let t = 0; t < 200; t += 1) {
        const w = await mirel.work();
        if (w.outcome === "work") {
            waited = Math.round((Date.now() - t0) / 1000);
            await mirel.outcome(w.work_id, "cancelled");
            break;
        }
        await new Promise((r) => setTimeout(r, 1000));
    }
    rows["3_seconds_until_mirel_is_given_her_work"] = waited;
    // Eight names of annex hand in 1,024 parts each: 8,192 less the 16 that wait already and Mirel's one.
    const filled: unknown[] = [];
    for (let i = 0; i < 8; i += 1) {
        const g = new Gateway(s, `fill${i}`);
        await g.bind("annex", `filler-${i}`, "s-1");
        filled.push(await fill(g, `zqf${i}`, 1024));
        await g.end();
    }
    rows["4_eight_names_of_annex_hand_in_1024_parts_each"] = filled;
    rows["5_mirel_offer_of_one_part_in_the_full_house"] = (await mirel.offer(parts("zqm-late", 0, 1))).outcome;
    const fresh = new Gateway(s, "nina");
    await fresh.bind("clinic", "nina", "s-1");
    rows["6_a_person_of_a_third_workspace_offers_one_part"] = (await fresh.offer(parts("zqn", 0, 1))).outcome;
    await fresh.end();
    await mirel.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
