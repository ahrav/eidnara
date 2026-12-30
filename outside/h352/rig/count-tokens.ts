// Seat h352: the tokens of a text file by the repository's own test counter (ai-tokenizer's Claude encoding, as
// packages/test-token-counter.ts sets it up). bun count-tokens.ts <file>...   Run from the checkout's root.
import { readFileSync } from "node:fs";
import { deterministicTestTokenCount } from "/data/tsw/checkout/packages/test-token-counter";

for (const file of process.argv.slice(2)) {
    const text = readFileSync(file, "utf8").replace(/\n$/, "");
    console.log(`${file.split("/").at(-1)}: ${text.length} characters, ${deterministicTestTokenCount(text)} tokens`);
}
