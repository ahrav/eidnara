// Seam "the shared corridor": the bound on waiting parts. docs/portable-contract.md, "What the default branch's build
// serves": "At most 1,024 parts wait for one workspace and principal, those of all its host sessions and of the product's
// integrations together, and 8,192 for all workspaces of one daemon. An `offer` that meets either bound has handed in its
// parts up to it and answers `unavailable`."
import { Gateway, scene, stop, host } from "./lib";

/** Hands in `n` parts of the user's, 32 to an offer, each of its own id and text; returns the outcome of each offer. */
async function handIn(g: Gateway, tag: string, n: number): Promise<string[]> {
    const words: string[] = [];
    for (let at = 0; at < n; at += 32) {
        const parts = [];
        for (let i = at; i < Math.min(n, at + 32); i += 1)
            parts.push({ id: `${tag}-${i}`, by: "user", text: `Keep rule ${tag} number ${i} as it stands.` });
        const answer = await g.offer(parts);
        words.push(answer.outcome ?? answer.refusal);
    }
    return words;
}
const tally = (words: string[]) => {
    const t: Record<string, number> = {};
    for (const w of words) t[w] = (t[w] ?? 0) + 1;
    return t;
};
/** Hands in single parts until one is not `accepted`; returns how many were accepted and the word that ended it. */
async function untilRefused(g: Gateway, tag: string, most: number): Promise<{ accepted: number; ended: string }> {
    for (let i = 0; i < most; i += 1) {
        const answer = await g.offer([{ id: `${tag}-single-${i}`, by: "user", text: `Hold the single rule ${tag} ${i}.` }]);
        if (answer.outcome !== "accepted") return { accepted: i, ended: answer.outcome ?? answer.refusal };
    }
    return { accepted: most, ended: "none" };
}

const rows: unknown[] = [];
for (const k of [0, 1000, 1024]) {
    const s = scene(`q${k}`);
    try {
        const mirel = new Gateway(s, "mirel");
        const tovik = new Gateway(s, "tovik");
        await mirel.bind("ward", "mirel", "s-1");
        await tovik.bind("ward", "tovik", "s-1");
        const hers = tally(await handIn(mirel, "zqm", k));
        // One more of hers, to see her own bound.
        const herNext = k === 1024 ? (await mirel.offer([{ id: "zqm-over", by: "user", text: "One more of hers zqm." }])).outcome : "not sent";
        const his = await untilRefused(tovik, "zqt", 1100);
        const hisWork = (await tovik.work()).outcome;
        const shown = host(s, ["workspace", "show", "--workspace", "ward"]).out.trim();
        rows.push({ mirel_parts_handed_in: k, mirel_offers: hers, mirel_next_offer: herNext, tovik_single_parts_accepted: his.accepted, tovik_ended_by: his.ended, tovik_work: hisWork, show: shown });
        await mirel.end();
        await tovik.end();
    } finally {
        stop(s);
    }
}
console.log(JSON.stringify(rows, null, 1));
