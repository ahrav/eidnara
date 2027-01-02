// "The form filled twice", by one hand: one part id with two texts. The contract: "A part handed in again ... with equal
// `id`, `by` and `text` takes no further effect ... where any of the three members differs, also under an equal `id`, it
// is a part of its own." One person hands in the id `p-1` with a first sentence, works it, then hands in `p-1` with a
// second sentence (as a host does whose ids count anew in each conversation under one host session), and works that.
import { Gateway, scene, stop, extraction } from "./lib";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const s = scene("si");
try {
    const g = new Gateway(s, "mirel");
    await g.bind("ward", "mirel", "s-1");
    const state = async (id: string, text: string, word: string) => {
        const offer = (await g.offer(user(id, text))).outcome;
        let w: any = { outcome: "idle" };
        for (let t = 0; t < 10 && w.outcome !== "work"; t += 1) {
            w = await g.work();
            if (w.outcome !== "work") await new Promise((r) => setTimeout(r, 500));
        }
        const result = w.outcome === "work" ? (await g.result(w.work_id, extraction(w, [word]))).outcome : "no work";
        return { offer, work: w.outcome === "work" ? JSON.parse(w.prompt).messages.map((m: any) => m.text) : w.outcome, result };
    };
    const found = async () => {
        const f = await g.find("release branch changelog zqa01 zqa02 zqa03 zqa04");
        const out = [];
        for (const r of f.results ?? []) out.push({ key: r.key, revision: r.revision, summary: (await g.read(r.key, r.revision)).content?.summary });
        return out;
    };
    rows["1_p-1_first_text"] = await state("p-1", "Cut every release from the branch zqa01.", "zqa01");
    rows["2_finds"] = await found();
    rows["3_p-1_second_text"] = await state("p-1", "Keep every changelog entry short zqa02.", "zqa02");
    rows["4_finds"] = await found();
    // Both in one request is refused by the contract's own bound on a request; two requests at once, unworked.
    rows["5_p-2_third_text_offer"] = (await g.offer(user("p-2", "Tag every release on a Monday zqa03."))).outcome;
    rows["6_p-2_fourth_text_offer"] = (await g.offer(user("p-2", "Sign every release tag zqa04."))).outcome;
    let w: any = { outcome: "idle" };
    for (let t = 0; t < 10 && w.outcome !== "work"; t += 1) {
        w = await g.work();
        if (w.outcome !== "work") await new Promise((r) => setTimeout(r, 500));
    }
    rows["7_work_of_both"] = w.outcome === "work" ? JSON.parse(w.prompt).messages : w.outcome;
    if (w.outcome === "work") rows["8_result"] = (await g.result(w.work_id, extraction(w, ["zqa03", "zqa04"]))).outcome;
    rows["9_finds"] = await found();
    let again: any = { outcome: "idle" };
    for (let t = 0; t < 6 && again.outcome !== "work"; t += 1) {
        again = await g.work();
        if (again.outcome !== "work") await new Promise((r) => setTimeout(r, 700));
    }
    rows["10_work_behind_it"] = again.outcome === "work" ? JSON.parse(again.prompt).messages : again.outcome;
    await g.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
