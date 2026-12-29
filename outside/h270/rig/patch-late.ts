// Seat h270: the rig's edits for the late-read variant of the round and for a third build. bun patch-late.ts
// H270_LATE=1: in s1 the scripted model holds capture's answer (<peer dir>/delay) until the first harness is quit, so
// the decision waits and is read behind the correction. H270_BUILD=3: the build in <S>/i3 with the home <S>/h3.
import { readFileSync, writeFileSync } from "node:fs";
const edit = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [a, b] of pairs) {
        if (!t.includes(a)) throw new Error(`${file} not found: ${a.slice(0, 70)}`);
        t = t.replaceAll(a, b);
    }
    writeFileSync(file, t);
};
edit("lib.ts", [
    [
        'export const BUILD = process.env.H270_BUILD ?? "";',
        'export const BUILD = process.env.H270_BUILD ?? "";\n/** The letter a cell\'s name begins with, by its build: none for the tip, p for the prototype, q for the third build. */\nexport const PRE = BUILD === "3" ? "q" : BUILD ? "p" : "";',
    ],
]);
edit("round.ts", [
    ['const c = makeCell(`${process.env.H270_BUILD ? "p" : ""}r${placeArg}${direction}`,', 'const LATE = process.env.H270_LATE === "1";\nconst c = makeCell(`${PRE}${LATE ? "l" : "r"}${placeArg}${direction}`,'],
    ['import { rmSync, writeFileSync } from "node:fs";', 'import { rmSync, writeFileSync } from "node:fs";\nimport { PRE } from "./lib";'],
    ["const hold = `${S}/peer-${laneName}/hold`;\nrmSync(hold, { force: true });", "const hold = `${S}/peer-${laneName}/hold`;\nconst delay = `${S}/peer-${laneName}/delay`;\nrmSync(hold, { force: true });\nrmSync(delay, { force: true });"],
    [
        "async function state(harness: Harness, where: string, label: string, text: string, resume?: string): Promise<string> {\n    const session = await open(c, harness, where, label, resume);",
        "async function state(harness: Harness, where: string, label: string, text: string, resume?: string, late = false): Promise<string> {\n    // Late: capture's answer is held until the harness is quit, so the statement waits to be read.\n    if (late) writeFileSync(delay, \"600000\");\n    const session = await open(c, harness, where, label, resume);",
    ],
    [
        "    await session.quit();\n    c.save();\n    return session.id;",
        "    await session.quit();\n    if (late) {\n        c.steps.push({ step: `${label} capture held`, at: now(), note: \"the scripted model held capture's answer until the harness was quit\" });\n        rmSync(delay, { force: true });\n    }\n    c.save();\n    return session.id;",
    ],
    ["    const first = await state(order[0], place, `${c.cell}-s1`, DECISION);", "    const first = await state(order[0], place, `${c.cell}-s1`, DECISION, undefined, LATE);"],
]);
edit("acts.ts", [
    ['const c = makeCell(`${process.env.H270_BUILD ? "p" : ""}a${placeArg}${direction}`,', "const c = makeCell(`${PRE}a${placeArg}${direction}`,"],
    ['import { basename, dirname } from "node:path";', 'import { basename, dirname } from "node:path";\nimport { PRE } from "./lib";'],
]);
edit("lane.sh", [
    [
        'prefix=${H270_BUILD:+p}$(case "$script" in round.ts) echo r;; acts.ts) echo a;; *) echo x;; esac)',
        'build=$(case "${H270_BUILD:-}" in 3) echo q;; "") echo "";; *) echo p;; esac)\nprefix=$build$(case "$script" in round.ts) [ "${H270_LATE:-}" = 1 ] && echo l || echo r;; acts.ts) echo a;; *) echo x;; esac)',
    ],
]);
console.log("patched");
