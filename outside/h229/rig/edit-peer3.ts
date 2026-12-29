// Third edit of the peer: the last tool result of a long request in its digest, and a refusal past the model's window.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h229.nEBdg8/rig/peer.ts";
let t = readFileSync(file, "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
must(
    `        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),`,
    `        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),
        lastToolResult: ((body.messages ?? []).at(-1)?.content ?? []).filter((b) => b.toolResult).map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\\n")).join("\\n").slice(0, 4000),`,
);
must(
    `        const { caller, reply } = decide(body);`,
    `        // A model of 200,000 tokens, counted at four bytes a token over the whole request: a longer one is refused as Bedrock refuses it.
        if (raw.length > 800_000) {
            log({ caller: "refused-too-long", model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], bytes: raw.length, messages: (body.messages ?? []).length });
            res.writeHead(400, { "content-type": "application/json", "x-amzn-errortype": "ValidationException:http://internal.amazon.com/coral/com.amazon.bedrock/" });
            res.end(JSON.stringify({ message: "Input is too long for requested model." }));
            return;
        }
        const { caller, reply } = decide(body);`,
);
writeFileSync(file, t);
const cellFile = "/data/tsw/tmp/h229.nEBdg8/rig/cell.ts";
let c = readFileSync(cellFile, "utf8");
const a = `tools: "", toolNames: r.cut.tools ?? [] };`;
if (!c.includes(a)) throw new Error("cell: missing");
c = c.replace(a, `tools: (r.cut as { lastToolResult?: string }).lastToolResult ?? "", toolNames: r.cut.tools ?? [] };`);
writeFileSync(cellFile, c);
console.log("edited");
