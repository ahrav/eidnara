// gwdur: the gateway's own duration_us of the thirty Finds with candidates (request ids r-1 to r-30) and of the Find f-1, by build.
import { readdirSync, readFileSync } from "node:fs";
const dir = process.argv[2] as string;
const sets: Record<string, number[]> = {};
for (const name of readdirSync(dir).sort()) {
    const match = /^gateway-G-(gw[abc])00\d-1\.log$/.exec(name);
    if (!match) continue;
    for (const line of readFileSync(`${dir}/${name}`, "utf8").split("\n")) {
        if (!line.startsWith("{")) continue;
        const event = JSON.parse(line) as { request_id?: string; duration_us?: number; outcome?: string };
        if (event.request_id?.startsWith("r-") && typeof event.duration_us === "number") (sets[match[1] as string] ??= []).push(event.duration_us);
    }
}
for (const [set, values] of Object.entries(sets)) {
    const sorted = [...values].sort((a, b) => a - b);
    console.log(set, "finds:", sorted.length, "median us:", sorted[Math.floor(sorted.length / 2)], "least:", sorted[0], "p90:", sorted[Math.floor(sorted.length * 0.9)], "most:", sorted.at(-1));
}
