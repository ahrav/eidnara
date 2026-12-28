// defang.ts FILE...: puts a middle dot behind the prefix of each key-shaped value in the named text files, in
// place, so that a secret scanner that reads a copy of them stays quiet. Every such value is made up; the runs used
// them without the dot, and `sed 's/\u00b7//g'` takes the dots out again. A file that already has the dots is left as it is.
import { readFileSync, writeFileSync } from "node:fs";

const DOT = "\u00b7";
const RULES: Array<[RegExp, string]> = [
    [/AKIA(?=[A-Z2-7]{8})/g, `AKIA${DOT}`],
    [/ghp_(?=[A-Za-z0-9]{10})/g, `ghp_${DOT}`],
    [/sk-ant-(?=[A-Za-z0-9])/g, `sk-ant-${DOT}`],
    [/sk-or-v1-(?=[0-9a-f])/g, `sk-or-v1-${DOT}`],
    [/sk_live_(?=[A-Za-z0-9])/g, `sk_live_${DOT}`],
    [/\bsk-(?=[A-Za-z0-9]{16})/g, `sk-${DOT}`],
    [/xoxb-(?=[0-9])/g, `xoxb-${DOT}`],
    [/AIza(?=[A-Za-z0-9_-]{10})/g, `AIza${DOT}`],
    [/glpat-(?=[A-Za-z0-9])/g, `glpat-${DOT}`],
    [/\bhf_(?=[A-Za-z]{10})/g, `hf_${DOT}`],
    [/\bSG\.(?=[A-Za-z0-9]{10})/g, `SG.${DOT}`],
    [/npm_(?=[A-Za-z0-9]{10})/g, `npm_${DOT}`],
    [/(\d{10}):AA(?=[A-Za-z0-9])/g, `$1:${DOT}AA`],
    [/hooks\.slack\.com\/services\//g, `hooks.slack.com/${DOT}services/`],
    [/eyJ(?=[A-Za-z0-9_-]{10})/g, `eyJ${DOT}`],
    [/AccountKey=(?=[A-Za-z0-9])/g, `AccountKey=${DOT}`],
    [/BEGIN OPENSSH·PRIVATE KEY/g, `BEGIN OPENSSH${DOT}PRIVATE KEY`],
    [/AWS_SECRET_ACCESS_KEY=(?=[A-Za-z0-9])/g, `AWS_SECRET_ACCESS_KEY=${DOT}`],
    [/postgres:\/\/deploy:(?=T)/g, `postgres://deploy:${DOT}`],
    [/password ·Tr0ub4dor/g, `password ${DOT}Tr0ub4dor`],
];
for (const file of process.argv.slice(2)) {
    const before = readFileSync(file, "utf8");
    let after = before;
    for (const [pattern, replacement] of RULES) after = after.replace(pattern, replacement);
    if (after !== before) writeFileSync(file, after);
    console.log(`${file}: ${after === before ? "unchanged" : `${(after.match(new RegExp(DOT, "g")) ?? []).length} dots`}`);
}
