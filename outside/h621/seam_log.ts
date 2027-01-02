// Seam "a name in the log": what the daemon's one log, which every person of the data root shares, and each person's own
// gateway log hold of a person's words and name when her capture goes wrong in each way a host's model can make it.
import { Gateway, scene, stop, host, extraction, count, scan } from "./lib";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const s = scene("lg");
try {
    const mirel = new Gateway(s, "mirel");
    await mirel.bind("ward", "mirel", "s-1");
    const outcomes: string[] = [];
    const bad = [
        (w: any) => "no JSON at all zqmlog01",
        (w: any) => JSON.stringify({ version: 1, decisions: [{ message_id: "no-such-source-zqmlog02", memories: [] }] }),
        (w: any) => JSON.stringify({ version: 1, decisions: JSON.parse(w.prompt).messages.map((m: any) => ({ message_id: m.id, memories: [{ category: "CONFIG_VALUES", content: "forged zqmlog03", quote: "a quotation that the message does not hold zqmlog03", speaker: "user" }] })) }),
        (w: any) => JSON.stringify({ version: 7, decisions: "zqmlog04" }),
        (w: any) => "x".repeat(131072),
    ];
    for (let i = 0; i < bad.length; i += 1) {
        await mirel.offer(user(`m-${i}`, `Keep the ward quiet after ten zqmpart0${i}.`));
        // A part that failed rests; ask until work comes or twelve seconds pass.
        let w: any = { outcome: "idle" };
        for (let t = 0; t < 24 && w.outcome !== "work"; t += 1) {
            w = await mirel.work();
            if (w.outcome !== "work") await new Promise((r) => setTimeout(r, 500));
        }
        if (w.outcome !== "work") {
            outcomes.push(`no work for case ${i}: ${w.outcome}`);
            continue;
        }
        outcomes.push(`case ${i}: ${(await mirel.result(w.work_id, bad[i](w))).outcome}`);
    }
    // The three outcomes that hold no output.
    for (const word of ["refused", "cancelled", "failed"]) {
        let w: any = { outcome: "idle" };
        for (let t = 0; t < 24 && w.outcome !== "work"; t += 1) {
            w = await mirel.work();
            if (w.outcome !== "work") await new Promise((r) => setTimeout(r, 500));
        }
        outcomes.push(w.outcome === "work" ? `${word}: ${(await mirel.outcome(w.work_id, word)).outcome}` : `no work for ${word}`);
    }
    rows.outcomes = outcomes;
    const mine = (await mirel.end()).stderr;
    const log = readFileSync(join(s.root, "data", ".eidnara-coordination", "eidnara.log"), "utf8");
    rows.daemon_log_lines = log.split("\n").filter(Boolean).length;
    rows.daemon_log_words = Object.fromEntries(["zqm", "mirel", "ward", "Keep the ward"].map((w) => [w, count(log, w)]));
    rows.daemon_log_tail = log.split("\n").filter(Boolean).slice(-12);
    rows.gateway_log_words = Object.fromEntries(["zqm", "mirel", "ward", "Keep the ward"].map((w) => [w, count(mine, w)]));
    rows.gateway_log_outcomes = mine.split("\n").filter(Boolean).map((l) => JSON.parse(l).outcome ?? JSON.parse(l).event).join(" ");
    rows.files_holding = scan(join(s.root, "data"), ["zqmlog01", "zqmlog02", "zqmlog03", "zqmlog04", "zqmpart"]);
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
