// open-daemon-body.ts LAB TIME: the user message of the daemon's own model call of the step o10 whose time starts with TIME.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h232.s3sLaR";
const [lab, time] = process.argv.slice(2) as [string, string];
for (const line of readFileSync(join(S, `model-requests-${lab}.jsonl`), "utf8").split("\n").filter(Boolean)) {
    const entry = JSON.parse(line);
    if (entry.phase !== "o10" || entry.caller === "conversation" || !entry.t.slice(11).startsWith(time)) continue;
    const body = JSON.parse(entry.body);
    for (const message of body.messages ?? []) for (const block of message.content ?? []) if (typeof block?.text === "string") console.log(block.text);
}
