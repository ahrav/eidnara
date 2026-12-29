// The last screenful of a terminal record as words: bun screen.ts <file> [needle]
const raw: string = require("fs").readFileSync(process.argv[2], "utf8");
const needle = process.argv[3];
const cleaned = raw.replace(/\x1b\][^\x07\x1b]*(\x07|\x1b\\)/g, " ").replace(/\x1b\[[0-9;?<>=]*[A-Za-z~$]/g, " ").replace(/\x1bP[^\x1b]*\x1b\\/g, " ").replace(/[\x00-\x1f]/g, " ").replace(/[█▀▄░┃╹━─│╭╮╰╯⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏]+/g, " ").replace(/\s+/g, " ");
if (needle) {
    let at = cleaned.indexOf(needle);
    let n = 0;
    while (at >= 0 && n < 4) { console.log(`@${at}: ${cleaned.slice(Math.max(0, at - 200), at + 500)}`); at = cleaned.indexOf(needle, at + needle.length); n++; }
    console.log(`occurrences: ${cleaned.split(needle).length - 1} of ${cleaned.length} chars`);
} else console.log(cleaned.slice(-2500));
