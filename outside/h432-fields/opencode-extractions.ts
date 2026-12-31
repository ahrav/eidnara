// Outside seat h432: one line for each extraction request of a dump of Bedrock Converse bodies (one JSON a line).
import { readFileSync } from "node:fs";

type Block = { text?: string; cachePoint?: unknown };
type Body = { system?: Block[]; messages?: { role: string; content: Block[] }[] };

const shape = (blocks: Block[]): string =>
    blocks.map((block) => (block.cachePoint ? "P" : `t${(block.text ?? "").length}`)).join(",");

const lines = readFileSync(process.argv[2] as string, "utf8").split("\n").filter(Boolean);
console.log(
    "system_blocks|messages|blocks_of_each_message|body_bytes|first_text_opens|first_text_ends|second_text_opens|rows_in_first_text",
);
let all = 0;
for (const line of lines) {
    const body = JSON.parse(line) as Body;
    all += 1;
    const system = (body.system ?? []).map((block) => block.text ?? "").join("");
    if (!system.startsWith("Extract durable project memory from conversa")) continue;
    const messages = body.messages ?? [];
    const texts = messages.flatMap((message) => message.content.flatMap((block) => block.text ?? []));
    const first = texts[0] ?? "";
    const second = texts[1];
    let rows = "";
    if (second !== undefined) {
        // The first text is the prompt up to a row's end: closed as a list it parses, and its rows can be counted.
        try {
            rows = String((JSON.parse(`${first}]}`) as { existing_memories: unknown[] }).existing_memories.length);
        } catch {
            rows = "unparsed";
        }
    }
    console.log(
        [
            shape(body.system ?? []),
            messages.length,
            messages.map((message) => `${message.role[0]}:${shape(message.content)}`).join(" "),
            Buffer.byteLength(line),
            JSON.stringify(first.slice(0, 24)),
            JSON.stringify(first.slice(-1)),
            second === undefined ? "" : JSON.stringify(second.slice(0, 15)),
            rows,
        ].join("|"),
    );
}
console.log(`requests_in_all|${all}`);
