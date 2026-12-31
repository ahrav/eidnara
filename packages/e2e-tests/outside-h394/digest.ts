// Outside seat h394: the digest that the fixture `injected-blocks.json` holds under `generated`, as the plugin of this
// tree and the plugin of the default branch's tip give it: `bun outside-h394/digest.ts`.
// The texts are every sequence of up to `bound` of `signs`, shortest first, each length in the order of a counter whose
// first sign is the highest place; the digest is the SHA-256 of one sign a text, `1` where a block is taken out.
import { createHash } from "node:crypto";
import fixture from "../../opencode-plugin/src/shared/__fixtures__/injected-blocks.json";
import { removeInjectedBlocks } from "../../opencode-plugin/src/shared/system-directive";
import { removeInjectedBlocks as tipRemoveInjectedBlocks } from "./system-directive.tip";

const SIGNS = ["<system-reminder>", "</system-reminder>", "[SYSTEM DIRECTIVE: X]", "[task CALL FAILED]", "\n", " ", "w"];
const BOUND = 6;

function* generated(signs: readonly string[], bound: number): Generator<string> {
    for (let length = 0; length <= bound; length += 1) {
        const total = signs.length ** length;
        for (let index = 0; index < total; index += 1) {
            let text = "";
            for (let place = length - 1; place >= 0; place -= 1)
                text += signs[Math.floor(index / signs.length ** place) % signs.length];
            yield text;
        }
    }
}

const { signs = SIGNS, bound = BOUND } = (fixture as { generated?: { signs: string[]; bound: number } }).generated ?? {};
for (const [name, takes] of [
    ["tree", removeInjectedBlocks],
    ["tip", tipRemoveInjectedBlocks],
] as const) {
    const started = performance.now();
    let taken = "";
    for (const text of generated(signs, bound)) taken += takes(text) === text ? "0" : "1";
    const sha256 = createHash("sha256").update(taken).digest("hex");
    const blocks = taken.split("1").length - 1;
    console.log(JSON.stringify({ plugin: name, texts: taken.length, blocks, sha256, ms: Math.round(performance.now() - started) }));
}
