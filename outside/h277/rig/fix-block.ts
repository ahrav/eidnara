// Reads the block of the new sessions of one cell again from the scripted model's log: the first request of a new
// session behind the cell's start (the first cell reused a label of an earlier try). bun fix-block.ts <cell>
import { readFileSync, writeFileSync } from "node:fs";
import { OUT, S, valuesOf } from "./hands";
const name = process.argv[2] as string;
const record = JSON.parse(readFileSync(`${OUT}/${name}.json`, "utf8"));
for (const harness of ["pi", "oc"]) {
    const rows = readFileSync(`${S}/peer-a/logs/${name}.new-${harness}.jsonl`, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
    const first = rows.filter((r: { caller: string; at: string; body?: unknown; cut?: unknown }) => r.caller === "conversation" && r.at > record.began && !JSON.stringify(r.body ?? r.cut ?? "").includes("You sort statements that a user made")).at(0);
    const whole = JSON.stringify(first?.body ?? first?.cut ?? "");
    const blocks = [...whole.matchAll(/<project-memory>[\s\S]*?<\/project-memory>/g)].map((m) => m[0].replaceAll("\\n", "\n"));
    const block = blocks.sort((a, b) => b.length - a.length)[0] ?? "";
    for (const [topic, per] of Object.entries(record.newSession[harness].per) as Array<[string, { block: string[]; blockLines: string[] }]>) {
        per.block = valuesOf(block, topic);
        per.blockLines = block.split("\n").filter((l) => l.toLowerCase().includes(topic));
    }
    record.newSession[harness].blockBytes = block.length;
    record.newSession[harness].blockReadAgainFrom = first?.at;
}
writeFileSync(`${OUT}/${name}.json`, JSON.stringify(record, null, 1));
console.log("fixed", name);
