// Second change to the seat's lib.ts: what a Pi command answers as a custom entry of the session (the marks do) is told too.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/lib.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(
    `        if (event.type === "extension_ui_request") {`,
    `        if (event.type === "entry_appended") {\n            const entry = event.entry as { type?: string; customType?: string; data?: { title?: string; text?: string } } | undefined;\n            if (entry?.type === "custom" && typeof entry.data?.text === "string") this.told.push(\`[entry] \${entry.data.title ?? ""} :: \${entry.data.text}\`);\n        }\n        if (event.type === "extension_ui_request") {`,
);
swap(
    `const has = (): boolean => this.told.slice(from).some((x) => !wantNotify || x.startsWith("[notify]"));`,
    `const has = (): boolean => this.told.slice(from).some((x) => !wantNotify || x.startsWith("[notify]") || x.startsWith("[entry]"));`,
);
writeFileSync(file, t);
console.log("lib.ts changed (2)");
