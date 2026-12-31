// A timing of the command's own digest of one file, by the outside seat h456: readFileSync and SHA-256, five times.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
for (const path of process.argv.slice(2)) {
    const times: number[] = [];
    for (let i = 0; i < 5; i++) {
        const began = performance.now();
        createHash("sha256").update(readFileSync(path)).digest("hex");
        times.push(Math.round(performance.now() - began));
    }
    console.log(path.split("/").slice(-2).join("/"), times.join(" "));
}
