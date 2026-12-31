// The outside seat h453: holds every history of a directory to a few rules that no run of the product should break,
// as a Jepsen checker reads a history, and prints each breach with its lines' instants.
//
//   use-after-end       a request that the daemon dispatched on a route behind that route's end
//   answer-behind-end   a request that a daemon answered `ok` behind its route's end, though it started ahead of it
//   stuck               a request with no end in a process that went on writing for 5 s or more behind its start
//   work-behind-drop    the time a read's work went on behind the drop of its request (the longest is printed)
//
// Usage: bun outside-h453/check-history.ts <directory of *.history> [more directories]
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { load } from "./read-history";

const pairs = (text: string): Record<string, string> =>
    Object.fromEntries(
        text
            .split(" ")
            .filter((pair) => pair.includes("="))
            .map((pair) => [pair.slice(0, pair.indexOf("=")), pair.slice(pair.indexOf("=") + 1)]),
    );

let [histories, requests, breaches] = [0, 0, 0];
let longest = { us: 0, where: "" };
const behind: number[] = [];
const tally = new Map<string, number>();
const breach = (rule: string, where: string, what: string) => {
    breaches += 1;
    tally.set(rule, (tally.get(rule) ?? 0) + 1);
    if ((tally.get(rule) ?? 0) <= 12) console.log(`${rule}\t${where}\t${what}`);
};

for (const directory of process.argv.slice(2)) {
    for (const file of readdirSync(directory).filter((name) => name.endsWith(".history")).sort()) {
        const where = join(directory, file);
        const history = load(where);
        histories += 1;
        const served = history.spans.filter((span) => span.layer === "daemon");
        requests += served.length;
        const gone = new Map<string, number>();
        for (const mark of history.marks) {
            if (mark.layer === "daemon" && mark.event === "route_gone") gone.set(`${mark.pid}/${pairs(mark.detail).route}`, mark.at);
        }
        for (const span of served) {
            const ended = gone.get(`${span.pid}/${span.detail.route}`);
            if (ended !== undefined && span.invoked > ended) {
                breach("use-after-end", where, `${span.operation} route=${span.detail.route} started ${span.invoked - ended} us behind the route's end`);
            }
            if (ended !== undefined && span.invoked <= ended && span.ended !== undefined && span.ended > ended && span.outcome === "ok") {
                breach("answer-behind-end", where, `${span.operation} route=${span.detail.route} answered ok ${span.ended - ended} us behind the route's end`);
            }
            const last = history.lastOf.get(span.pid) ?? 0;
            if (span.ended === undefined && span.dropped === undefined && last - span.invoked >= 5_000_000) {
                breach("stuck", where, `${span.operation} route=${span.detail.route} has no end, and its process wrote for ${Math.round((last - span.invoked) / 1000)} ms behind its start`);
            }
        }
        // A read's work that ended behind the drop of the one request of its process that was in flight with it.
        for (const work of history.spans.filter((span) => span.layer === "daemon_work" && span.ended !== undefined)) {
            const dropped = served.filter((span) => span.pid === work.pid && span.dropped !== undefined && span.invoked <= work.invoked && span.dropped >= work.invoked && span.dropped <= (work.ended ?? 0));
            for (const span of dropped) {
                const us = (work.ended ?? 0) - (span.dropped ?? 0);
                behind.push(us);
                if (us > longest.us) longest = { us, where };
            }
        }
    }
}
behind.sort((a, b) => a - b);
const at = (share: number) => behind[Math.min(behind.length - 1, Math.floor(behind.length * share))] ?? 0;
console.log(`histories=${histories} daemon_requests=${requests} breaches=${breaches} ${[...tally].map(([rule, count]) => `${rule}=${count}`).join(" ")}`);
console.log(`work-behind-drop: ${behind.length} reads; median ${at(0.5)} us, 99th ${at(0.99)} us, longest ${longest.us} us in ${longest.where}`);
