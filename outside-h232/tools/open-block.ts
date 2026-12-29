// open-block.ts LAB HARNESS TURN: the whole first message (the block) of the request of that typed turn of the step o10.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h232.s3sLaR";
const [lab, harness, turn] = process.argv.slice(2) as [string, string, string];
const textOf = (blocks: any): string => (typeof blocks === "string" ? blocks : (blocks ?? []).map((block: any) => (typeof block?.text === "string" ? block.text : "")).join("\n"));
for (const line of readFileSync(join(S, `model-requests-${lab}.jsonl`), "utf8").split("\n").filter(Boolean)) {
    const entry = JSON.parse(line);
    if (entry.phase !== "o10" || entry.caller !== "conversation") continue;
    const messages: any[] = JSON.parse(entry.body).messages ?? [];
    if (!textOf(messages.at(-1)?.content).includes(`An open session (${harness}), turn ${turn}`)) continue;
    console.log(textOf(messages[0].content));
}
