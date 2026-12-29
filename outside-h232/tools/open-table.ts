// open-table.ts LAB: for the step o10 of lab LAB, each request of the two sessions that stayed open through the act:
// whether what the model was sent holds the rule's own sentence, by harness and typed turn.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h232.s3sLaR";
const lab = process.argv[2] as string;
const RULE = { pi: "ledger export through the vorpaquin relay", oc: "invoice archive on the selmbrudak volume" } as const;
const textOf = (blocks: any[] | undefined): string => (blocks ?? []).map((block) => (typeof block?.text === "string" ? block.text : "")).join("\n");
for (const line of readFileSync(join(S, `model-requests-${lab}.jsonl`), "utf8").split("\n").filter(Boolean)) {
    const entry = JSON.parse(line);
    if (entry.phase !== "o10" || entry.caller !== "conversation") continue;
    const body = JSON.parse(entry.body);
    const system = textOf(body.system);
    if (system.includes("You are a title generator")) continue;
    const messages: any[] = body.messages ?? [];
    const last = textOf(messages.at(-1)?.content);
    const turn = /An open session \((pi|oc)\), turn (\d)/.exec(last);
    if (!turn) continue;
    const h = turn[1] as "pi" | "oc";
    const all = `${system}\n${messages.map((message) => textOf(message.content)).join("\n")}`;
    const where = system.includes(RULE[h]) ? "system" : messages.findIndex((message) => textOf(message.content).includes(RULE[h]));
    console.log(`${lab} ${entry.t.slice(11, 19)} ${h} turn ${turn[2]}: ${all.includes(RULE[h]) ? `HOLDS the rule (in ${where === "system" ? "the system text" : `message ${where} of ${messages.length}`})` : "no rule"}; own rule words ${all.split(RULE[h]).length - 1}, other harness's ${all.split(RULE[h === "pi" ? "oc" : "pi"]).length - 1}`);
}
