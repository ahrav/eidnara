// Seat h299: the name a harness runs under, said plainly in check.ts: bun patch6.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("check.ts", "utf8");
const from = `        if (e.session !== "same" || (e.acts ?? []).some((a: any) => a.act === "newsession" && e.harness === "pi")) running = e.session === "same" && e.harness !== "pi" ? running : fileName;`;
if (!t.includes(from)) throw new Error("anchor not found");
t = t.replace(
    from,
    `        // A new process reads the file. A process that goes on keeps its name; Pi reads the file anew for a new session in it.
        const madeNew = (e.acts ?? []).some((a: any) => a.act === "newsession");
        if (e.session !== "same" || (madeNew && e.harness === "pi")) running = fileName;`,
);
writeFileSync("check.ts", t);
console.log("patched");
