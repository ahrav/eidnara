// open-daemon-calls.ts LAB: the daemon's own model calls of the step o10 (every caller but `conversation`): for each,
// how often the request holds each made-up word and each rule's own sentence.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h232.s3sLaR";
const lab = process.argv[2] as string;
const NEEDLES = ["vorpaquin", "selmbrudak", "ledger export through the vorpaquin relay", "invoice archive on the selmbrudak volume"];
for (const line of readFileSync(join(S, `model-requests-${lab}.jsonl`), "utf8").split("\n").filter(Boolean)) {
    const entry = JSON.parse(line);
    if (entry.phase !== "o10" || entry.caller === "conversation") continue;
    console.log(`${lab} ${entry.t.slice(11, 23)} ${entry.caller}: words ${NEEDLES.slice(0, 2).map((needle) => entry.body.split(needle).length - 1).join("/")}, rule sentences ${NEEDLES.slice(2).map((needle) => entry.body.split(needle).length - 1).join("/")}`);
}
