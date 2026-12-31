// Seat h451: the medians of the gateway's own duration_us for the runs of the order check (prototype, tip, tip, prototype).
import { readFileSync } from "node:fs";
const root = "/home/tsw/research/outside/runs";
const median = (list: number[]) => [...list].sort((a, b) => a - b)[Math.floor((list.length - 1) / 2)];
const p95 = (list: number[]) => [...list].sort((a, b) => a - b)[Math.floor(0.95 * list.length)];
for (const run of process.argv.slice(2)) {
    const times: number[] = [];
    for (const line of readFileSync(`${root}/${run}.stderr`, "utf8").split("\n")) {
        if (!line.startsWith("{")) continue;
        const event = JSON.parse(line);
        if (event.event === "answered" && typeof event.duration_us === "number" && String(event.request_id).startsWith("f")) times.push(event.duration_us);
    }
    console.log(`${run}: ${times.length} Finds, median ${median(times)} us, 95th ${p95(times)} us`);
}
