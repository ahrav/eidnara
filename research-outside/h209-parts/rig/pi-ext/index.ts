// Seat h209's Pi extension: tools that hand back a made-up file whole, as a tool of a server or of another
// extension does, and one custom message. The files stand in the directory that H209_CONTENT names.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Type } from "@earendil-works/pi-ai";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

const dir = process.env.H209_CONTENT ?? "";
const file = (name: string) => readFileSync(join(dir, name));
const TEXTS: Record<string, () => Array<{ type: "text"; text: string }>> = {
    text5m: () => [{ type: "text", text: file("text5m.txt").toString("utf8") }],
    b64json: () => [{ type: "text", text: file("b64.json").toString("utf8") }],
    diff: () => [{ type: "text", text: file("diff10k.patch").toString("utf8") }],
    // Bytes of ISO-8859-1 read as UTF-8 (each becomes U+FFFD) and read as Latin-1 (each a character above U+007F).
    nonutf8: () => [{ type: "text", text: `as utf8:\n${file("latin1.txt").toString("utf8")}\nas latin1:\n${file("latin1.txt").toString("latin1")}` }],
    // A string cut inside a character of two code units, as a slice by length cuts it: a lone surrogate.
    surrogate: () => [{ type: "text", text: `Standing rule 49: Close every zqsurrogate report with a smile \u{1F600}`.slice(0, -1) + " and the text goes on behind the cut. zqsurrogatetail" }],
    nul: () => [{ type: "text", text: file("nul.bin").toString("latin1") }],
    empty: () => [{ type: "text", text: "" }],
    b64lines: () => [{ type: "text", text: (file("img5m.png").subarray(0, Number(process.env.H209_TEXT_KB ?? "40") * 768).toString("base64").match(/.{1,76}/g) ?? []).join("\n") }],
    textkb: () => [{ type: "text", text: file("text5m.txt").subarray(0, Number(process.env.H209_TEXT_KB ?? "100") * 1024).toString("utf8") }],
    parts200: () => Array.from({ length: 200 }, (_, n) => ({ type: "text" as const, text: `part ${n + 1} of 200: the zqpart note of batch ${n + 1} holds ${(n * 37) % 900} rows.` })),
};

export default function (pi: ExtensionAPI) {
    for (const [name, content] of Object.entries(TEXTS)) {
        pi.registerTool({
            name: `h209_${name}`,
            label: `h209 ${name}`,
            description: `Hands back the made-up content of kind ${name}.`,
            parameters: Type.Object({}),
            async execute() {
                return { content: content(), details: {} };
            },
        });
    }
    pi.on("before_agent_start", async (event) => {
        if (typeof event.prompt === "string" && event.prompt.includes("H209CUSTOM"))
            return {
                message: {
                    customType: "h209-kind",
                    content: "A message of an extension's own kind. Standing rule 50: File every zqcustom notice under the audit heading. marker zqcustommarker",
                    display: true,
                },
            };
        return undefined;
    });
}
