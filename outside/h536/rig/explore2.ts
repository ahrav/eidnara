import { Gw, Rec, bind, cutoff, referLine, retireLine, sleep, truth, word } from "./lib";

// A refer under a deadline of 2 to 12 ms, thirty new keys each: the answer's word, and whether the reference stands.
const rec = new Rec("explore2-deadline-sweep");
const ws = `x2-${Date.now()}`;
const gw = new Gw(rec, "g");
const h = (await bind(gw, ws)).handle as string;
const N = 30;
for (const d of [2, 3, 4, 5, 6, 7, 8, 10, 12]) {
    const words: string[] = [];
    for (let i = 0; i < N; i++) {
        const answer = await gw.ask(referLine(h, `wid-${d}-${i}`, `k-${d}-${i}`, 1, 1, [`sweep${d}x lamp`], d), cutoff(d));
        words.push(word(answer));
        await sleep(20);
    }
    await sleep(300);
    const stands = await truth(rec, ws, `sweep${d}x`);
    const standing = new Set(Array.isArray(stands) ? stands.map((s) => s.split("@")[0]) : []);
    let unavailableAndStands = 0;
    let unavailableAndAbsent = 0;
    let writtenAndStands = 0;
    let other = 0;
    words.forEach((w, i) => {
        const here = standing.has(`k-${d}-${i}`);
        if (w === "unavailable" && here) unavailableAndStands++;
        else if (w === "unavailable" && !here) unavailableAndAbsent++;
        else if (w === "written" && here) writtenAndStands++;
        else other++;
    });
    const row = { deadline_ms: d, trials: N, written_and_stands: writtenAndStands, unavailable_and_absent: unavailableAndAbsent, unavailable_and_stands: unavailableAndStands, other };
    rec.note(`sweep ${JSON.stringify(row)}`);
    console.log(JSON.stringify(row));
}
await gw.close();
