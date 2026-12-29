import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("peer.ts", "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 80)}`);
    t = t.replace(a, b);
};
// With the file "reasons" in its directory the scripted agent reasons ahead of its tool calls and writes no text
// beside them, as a model with thinking on does: a step of reasoning and tool calls alone.
must(
    `| { kind: "blocks"; text?: string; tools: Array<{ name: string; input: unknown }> };`,
    `| { kind: "blocks"; text?: string; reasoning?: string; tools: Array<{ name: string; input: unknown }> };`,
);
must(
    `            return { kind: "blocks", text: existsSync(join(DIR, "saytext")) ? \`Running step \${n}.\` : undefined, tools: calls };`,
    `            return { kind: "blocks", text: existsSync(join(DIR, "saytext")) ? \`Running step \${n}.\` : undefined, reasoning: existsSync(join(DIR, "reasons")) ? \`The person asks for step \${n}. I run both parts and drop what I have used.\` : undefined, tools: calls };`,
);
must(
    `        let index = 0;
        if (reply.text) {`,
    `        let index = 0;
        if (reply.reasoning) {
            events.push(
                encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { reasoningContent: { text: reply.reasoning } } }),
                encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { reasoningContent: { signature: "c2lnbmF0dXJlLW9mLW5vLWFjY291bnQtaDI5Mw==" } } }),
                encodeEvent("contentBlockStop", { contentBlockIndex: index }),
            );
            index += 1;
        }
        if (reply.text) {`,
);
// What a request holds of reasoning, for the record.
must(
    `        cachePoints,`,
    `        cachePoints,
        reasoningBlocks: JSON.stringify(body).split('"reasoningContent"').length - 1,`,
);
writeFileSync("peer.ts", t);
console.log("peer patched 4");
