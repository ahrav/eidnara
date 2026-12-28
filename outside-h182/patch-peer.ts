// Seat h182's scratch patch of the e2e Bedrock peer (test helper, no product code): one hook that
// sees the raw request body and may answer with a text or with one tool call.
import { readFileSync, writeFileSync } from "node:fs";
const file = process.argv[2] as string;
let src = readFileSync(file, "utf8");
if (src.includes("h182")) process.exit(0);
const must = (from: string, to: string) => {
    if (!src.includes(from)) throw new Error(`anchor missing in ${file}: ${from}`);
    src = src.replace(from, to);
};
must(
    "    captures: readonly ScriptedCapture[] | undefined;\n",
    "    captures: readonly ScriptedCapture[] | undefined;\n    /** Seat h182: sees the raw body; a string answers as text, an object answers as one tool call. */\n    h182:\n        | ((capture: CapturedBedrockRequest, raw: unknown) => string | { name: string; input: unknown } | undefined)\n        | undefined;\n",
);
must(
    "                request = converseText(JSON.parse(received.body.toString(\"utf8\")));\n",
    "                rawBody = JSON.parse(received.body.toString(\"utf8\"));\n                request = converseText(rawBody);\n",
);
must("            let request: ConverseRequest;\n", "            let request: ConverseRequest;\n            let rawBody: unknown;\n");
must(
    "            capture.request = request;\n",
    "            capture.request = request;\n            const h182 = this.h182?.(capture, rawBody);\n            if (h182 !== undefined && typeof h182 !== \"string\") return toolUseReply(h182.name, h182.input);\n",
);
if (src.includes("this.says?.(capture.caller, request) ??")) must("this.says?.(capture.caller, request) ??", "h182 ?? this.says?.(capture.caller, request) ??");
else must("const text = answer(capture.caller, request, this.captures);", "const text = h182 ?? answer(capture.caller, request, this.captures);");
src += `
function toolUseReply(name: string, input: unknown): Reply {
    const usage = { inputTokens: 10, outputTokens: 10, totalTokens: 20 };
    return {
        status: 200,
        headers: { "content-type": "application/vnd.amazon.eventstream" },
        body: Buffer.concat([
            encodeEvent("messageStart", { role: "assistant" }),
            encodeEvent("contentBlockStart", {
                contentBlockIndex: 0,
                start: { toolUse: { toolUseId: \`tooluse_h182_\${Date.now().toString(36)}\`, name } },
            }),
            encodeEvent("contentBlockDelta", {
                contentBlockIndex: 0,
                delta: { toolUse: { input: JSON.stringify(input) } },
            }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
            encodeEvent("messageStop", { stopReason: "tool_use" }),
            encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
        ]),
    };
}
`;
writeFileSync(file, src);
