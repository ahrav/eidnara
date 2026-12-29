// Prints the rows of one table of a snapshot that name a workspace and hold a word, with X'..' columns read as UTF-8.
import { readFileSync } from "node:fs";
const [file, tokensFile, wordsFile, max] = process.argv.slice(2);
const tokens = readFileSync(tokensFile!, "utf8").split("\n").filter((t) => t !== "");
const words = readFileSync(wordsFile!, "utf8").split("\n").filter((t) => t !== "").map((w) => w.toLowerCase());
const plain = (line: string) => line.replace(/X'([0-9A-Fa-f]*)'/g, (_, hex: string) => Buffer.from(hex, "hex").toString("utf8"));
for (const line of readFileSync(file!, "utf8").split("\n")) {
    if (line === "" || !tokens.some((t) => line.includes(t))) continue;
    const text = plain(line);
    const low = text.toLowerCase();
    const hit = words.filter((w) => low.includes(w));
    if (hit.length > 0) console.log(`[${hit.join(",")}] ${text.slice(0, Number(max ?? 400))}`);
}
