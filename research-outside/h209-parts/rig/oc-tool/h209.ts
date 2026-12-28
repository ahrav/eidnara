// Seat h209's OpenCode tools (`.opencode/tool/h209.ts` of the work directory): each hands back a made-up file
// whole, as a tool of a server does. The files stand in the directory that H209_CONTENT names.
import { readFileSync } from "node:fs";
import { join } from "node:path";

const dir = process.env.H209_CONTENT ?? "";
const file = (name: string) => readFileSync(join(dir, name));
const make = (name: string, content: () => string) => ({
    description: `Hands back the made-up content of kind ${name}.`,
    args: {},
    async execute() {
        return content();
    },
});
export const text5m = make("text5m", () => file("text5m.txt").toString("utf8"));
export const b64json = make("b64json", () => file("b64.json").toString("utf8"));
export const diff = make("diff", () => file("diff10k.patch").toString("utf8"));
export const nonutf8 = make("nonutf8", () => `as utf8:\n${file("latin1.txt").toString("utf8")}\nas latin1:\n${file("latin1.txt").toString("latin1")}`);
export const surrogate = make("surrogate", () => `${"Standing rule 49: Close every zqsurrogate report with a smile \u{1F600}".slice(0, -1)} and the text goes on behind the cut. zqsurrogatetail`);
export const nul = make("nul", () => file("nul.bin").toString("latin1"));
export const empty = make("empty", () => "");
export const b64lines = make("b64lines", () => (file("img5m.png").subarray(0, Number(process.env.H209_TEXT_KB ?? "40") * 768).toString("base64").match(/.{1,76}/g) ?? []).join("\n"));
