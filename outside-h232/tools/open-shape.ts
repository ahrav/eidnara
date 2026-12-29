// open-shape.ts LAB: the shape of each request of the step o10 of lab LAB: per message its role, its length and its
// first characters, and where the rule's sentence stands.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h232.s3sLaR";
const lab = process.argv[2] as string;
const WORDS = ["vorpaquin", "selmbrudak"];
const textOf = (blocks: any): string => (typeof blocks === "string" ? blocks : (blocks ?? []).map((block: any) => (typeof block?.text === "string" ? block.text : block?.type === "tool_result" ? JSON.stringify(block.content) : "")).join("\n"));
for (const line of readFileSync(join(S, `model-requests-${lab}.jsonl`), "utf8").split("\n").filter(Boolean)) {
    const entry = JSON.parse(line);
    if (entry.phase !== "o10") continue;
    const body = JSON.parse(entry.body);
    const system = textOf(body.system);
    const messages: any[] = body.messages ?? [];
    console.log(`${entry.t.slice(11, 23)} caller=${entry.caller} system=${system.length}b words=${WORDS.map((word) => system.split(word).length - 1).join("/")} messages=${messages.length}`);
    messages.forEach((message, index) => {
        const text = textOf(message.content);
        console.log(`   [${index}] ${message.role} ${text.length}b words=${WORDS.map((word) => text.split(word).length - 1).join("/")} ${JSON.stringify(text.slice(0, 110))}`);
    });
}
