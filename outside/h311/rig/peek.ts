// Seat h311 rig: prints, for each request of a dump (one JSON body a line), the text around a needle. bun peek.ts <requests.jsonl> <needle> [before] [after] [max]
import { readFileSync } from "node:fs";
const [file, needle, before = "100", after = "600", max = "5"] = process.argv.slice(2) as string[];
const lines = readFileSync(file as string, "utf8").split("\n").filter((line) => line.length > 0);
let printed = 0;
const seen = new Set<string>();
lines.forEach((line, index) => {
    let at = line.indexOf(needle as string);
    while (at >= 0 && printed < Number(max)) {
        const piece = line.slice(Math.max(0, at - Number(before)), at + Number(after));
        if (!seen.has(piece)) {
            seen.add(piece);
            printed += 1;
            console.log(`--- request ${index + 1}, at ${at}\n${piece}`);
        }
        at = line.indexOf(needle as string, at + 1);
    }
});
console.log(`${lines.length} requests; ${lines.filter((line) => line.includes(needle as string)).length} hold the needle`);
