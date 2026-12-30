// Seat h299: the rig takes an install directory and a tag from the environment, for the runs on the prototype: bun patch4.ts
import { readFileSync, writeFileSync } from "node:fs";
const swap = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 60)}`);
        t = t.replaceAll(from, to);
    }
    writeFileSync(file, t);
};
swap("lib.ts", [
    ['export const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";', 'export const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";\n/** The install directory under S: `i` is the tip, `i-proto` the prototype. */\nexport const INSTALL = process.env.H299_INSTALL ?? "i";'],
    ["${S}/i/node_modules/@eidnara/host-linux-x64-gnu", "${S}/${INSTALL}/node_modules/@eidnara/host-linux-x64-gnu"],
    ["${S}/i/node_modules/.bin", "${S}/${INSTALL}/node_modules/.bin"],
]);
swap("story.ts", [
    ['const runName = `${storyId}-${harnessArg === "opencode" ? "oc" : harnessArg}`;', 'const runName = `${storyId}-${harnessArg === "opencode" ? "oc" : harnessArg}${process.env.H299_TAG ?? ""}`;'],
    [
        'rmSync(`${home}/.pi/agent/sessions`, { recursive: true, force: true });',
        'rmSync(`${home}/.pi/agent/sessions`, { recursive: true, force: true });\nif (INSTALL !== "i")\n    for (const file of [`${home}/.pi/agent/settings.json`, `${home}/.config/opencode/opencode.jsonc`]) writeFileSync(file, readFileSync(file, "utf8").replaceAll("/i/node_modules/", `/${INSTALL}/node_modules/`));',
    ],
    ["import { eidnara, type Lane,", "import { eidnara, INSTALL, type Lane,"],
    ['commit: "a611e993f"', 'commit: INSTALL === "i" ? "a611e993f" : "a611e993f with the prototype of the seat\'s branch"'],
]);
swap("launch.sh", [['name=$story-$harness; [ "$harness" = opencode ] && name=$story-oc', 'name=$story-$harness; [ "$harness" = opencode ] && name=$story-oc; name=$name$H299_TAG']]);
console.log("patched");
