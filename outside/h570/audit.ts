// Seat h570: counts over every run file: the Finds of the road `stated`, those whose results hold a candidate (`h:`),
// and the index's words by the build that answered (the tip's gateway, the prototype's with and without its variable).
import { readdirSync, readFileSync } from "node:fs";
import { HOME } from "./lib";
let stated = 0, withCandidate = 0, files = 0, finds = 0;
const words: Record<string, Record<string, number>> = {};
for (const file of readdirSync(`${HOME}/runs`).filter((name) => name.endsWith(".jsonl") && !name.startsWith("race-") && !name.startsWith("smoke"))) {
    const lines = readFileSync(`${HOME}/runs/${file}`, "utf8").trim().split("\n");
    const head = JSON.parse(lines[0]);
    const build = head.program.includes("/proto/") ? (head.env.EIDNARA_PROTOTYPE_LEVEL_MARK ? "prototype with its variable" : "prototype without its variable") : "tip";
    files += 1;
    for (const line of lines.slice(1)) {
        const row = JSON.parse(line);
        if (row.road === "read") continue;
        finds += 1;
        if (row.road === "stated") { stated += 1; if (row.res.some((one: string) => one.startsWith("h:"))) withCandidate += 1; }
        const report = (row.cov as string[]).find((one) => one.startsWith("host_references:")) ?? "host_references:(none)";
        const word = report.split(":").slice(1).filter((part) => part !== "").join(", ");
        (words[build] ??= {})[word] = ((words[build] ??= {})[word] ?? 0) + 1;
    }
}
console.log(`${files} run files, ${finds} Finds; road stated: ${stated} Finds, ${withCandidate} with a candidate among the results`);
for (const [build, counts] of Object.entries(words)) console.log(`${build}: ${JSON.stringify(counts)}`);
