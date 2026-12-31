// One Pi session of the person's, typed line by line: bun pi-run.ts <cell> <place> <model> <line>...
// A line that begins with "/" is one of the product's commands; "WAIT <ms>" waits; every other line is a typed message.
import { mkdirSync, writeFileSync } from "node:fs";
import { now, PiSession, S, sleep } from "./lib";

const [cell, place, model, ...lines] = process.argv.slice(2) as [string, string, string, ...string[]];
mkdirSync(`${S}/out/pi`, { recursive: true });
const record = `${S}/out/pi/${cell}.jsonl`;
const out: Array<Record<string, unknown>> = [];
const say = (entry: Record<string, unknown>): void => {
    out.push({ at: now(), ...entry });
    console.log(JSON.stringify({ at: now(), ...entry }));
};
const pi = await PiSession.open(place, model, record);
await sleep(1500);
say({ opened: place, model, told: [...pi.told] });
let toldSeen = pi.told.length;
for (const line of lines) {
    const wait = /^WAIT (\d+)$/.exec(line);
    if (wait) {
        await sleep(Number(wait[1]));
    } else if (line.startsWith("/")) {
        const answer = await pi.command(line, Number(process.env.H460_QUIET_MS ?? 5000));
        say({ typed: line, surface: answer });
    } else {
        const answer = await pi.prompt(line);
        say({ typed: line, agent: answer });
    }
    if (pi.told.length > toldSeen) {
        say({ toldUnasked: pi.told.slice(toldSeen) });
        toldSeen = pi.told.length;
    }
}
await pi.quit();
say({ quit: true, stderrTail: pi.stderr.slice(-800) });
writeFileSync(`${S}/out/pi/${cell}.summary.json`, JSON.stringify(out, null, 1));
process.exit(0);
