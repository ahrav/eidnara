// bun ctx.ts <file> <needle> [before] [after]
const raw: string = require("fs").readFileSync(process.argv[2], "utf8");
const needle = process.argv[3] as string;
const before = Number(process.argv[4] ?? 200);
const after = Number(process.argv[5] ?? 500);
let at = raw.indexOf(needle);
let n = 0;
while (at >= 0 && n < 3) {
    console.log(`@${at}: ${JSON.stringify(raw.slice(Math.max(0, at - before), at + after)).replace(/\\u001b\[[0-9;?<>=]*[A-Za-z~$]/g, "·")}`);
    at = raw.indexOf(needle, at + needle.length);
    n++;
}
console.log(`total chars ${raw.length}; occurrences of ${needle}: ${raw.split(needle).length - 1}`);
