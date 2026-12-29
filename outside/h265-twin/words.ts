// Where the text of one workspace still stands: of the rows that name the workspace, how many hold one of the fixture's words.
// usage: bun words.ts <snapshot dir> <tokens file of the workspace> <words file>
// A column that SQLite printed as X'..' is read as UTF-8 before the words are looked for.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const [snap, tokensFile, wordsFile] = process.argv.slice(2);
if (!snap || !tokensFile || !wordsFile) throw new Error("usage");
const tokens = readFileSync(tokensFile, "utf8").split("\n").filter((text) => text !== "");
const words = readFileSync(wordsFile, "utf8").split("\n").filter((text) => text !== "").map((word) => word.toLowerCase());
const plain = (line: string) => line.replace(/X'([0-9A-Fa-f]*)'/g, (_, hex: string) => Buffer.from(hex, "hex").toString("utf8"));
console.log("store\ttable\trows of the workspace\trows with a word\tbytes of those rows");
let [all, withWord, bytes] = [0, 0, 0];
for (const store of ["kernel", "store", "search"]) {
    const dir = join(snap, "rows", store);
    if (!existsSync(dir)) continue;
    for (const file of readdirSync(dir).sort()) {
        let [n, hit, size] = [0, 0, 0];
        for (const line of readFileSync(join(dir, file), "utf8").split("\n")) {
            if (line === "" || !tokens.some((token) => line.includes(token))) continue;
            n += 1;
            const text = plain(line).toLowerCase();
            if (words.some((word) => text.includes(word))) { hit += 1; size += text.length; }
        }
        if (hit > 0) console.log([store, file.replace(/\.rows$/, ""), n, hit, size].join("\t"));
        all += n; withWord += hit; bytes += size;
    }
}
console.log(["all", "all", all, withWord, bytes].join("\t"));
