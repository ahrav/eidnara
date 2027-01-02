// h717 run 9: what one stored line costs as the workspace grows. One host session puts memories into one workspace of
// root c; the time of each put is the session's own clock around the request and its answer.
import { writeFileSync } from "node:fs";
import { OUT, say, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";

transcriptTo("run9-transcript.log");
const C = "c";
startRoot(C);
const ROWS = Number(process.env.H717_ROWS ?? 24000);
const ID = process.env.H717_W ?? "grow";
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const session = await Session.open(C, ID, "ana", `c-grow-${ID}`);
const other = await Session.open(C, `${ID}-small`, "ana", `c-grow-${ID}-small`);
let [sum, worst, smallSum] = [0, 0, 0];
const began = performance.now();
for (let n = 0; n < ROWS; n++) {
    const answer = await session.put(`g-${n}`, { category: "FACT", summary: `growmark row ${n} the harbour master logged vessel ${n} at the north mole`, rationale: "" });
    if (answer.val.outcome !== "written") throw new Error(answer.raw);
    sum += answer.ms;
    worst = Math.max(worst, answer.ms);
    if (n % 20 === 19) smallSum += (await other.put(`s-${n}`, { category: "FACT", summary: `smallmark note ${n}`, rationale: "" })).ms;
    if (n % 2000 === 1999) {
        row(`puts ${n - 1999} to ${n}: mean ${(sum / 2000).toFixed(2)} ms, longest ${worst.toFixed(1)} ms; a put into a workspace of ${(n + 1) / 20} memories on the same root meanwhile: mean ${(smallSum / 100).toFixed(2)} ms (n 100)`);
        [sum, worst, smallSum] = [0, 0, 0];
    }
}
row(`${ROWS} puts in ${Math.round(performance.now() - began)} ms; show: ${ws(C, "show", ID).out.trim()}`);
await session.close();
await other.close();
writeFileSync(`${OUT}/run9-table.txt`, rows.join("\n") + "\n");
say("run 9 ended");
