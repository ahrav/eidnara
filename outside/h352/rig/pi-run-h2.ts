// One Pi session of the person's, typed line by line: bun pi-run.ts <cell> <place> <line>...
// A line that begins with "/" is one of the product's commands; "WAIT <ms>" waits; "WAITCAPTURE" waits until the
// scripted model has answered a capture request of this cell (at most 90 s); every other line is a typed message.
import { mkdirSync, writeFileSync } from "node:fs";
import { type Lane, now, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

const [cell, place, ...lines] = process.argv.slice(2) as [string, string, ...string[]];
const lane: Lane = { name: "a", port: 18353 };
const dataRoot = process.env.H245_DATA_ROOT ?? `${S}/d`;
const env = personEnv(lane, dataRoot, `${S}/h2`);
mkdirSync(`${S}/out/pi`, { recursive: true });
setCell(lane, cell);
const record = `${S}/out/pi/${cell}.jsonl`;
const out: Array<Record<string, unknown>> = [];
const say = (entry: Record<string, unknown>): void => {
    out.push({ at: now(), ...entry });
    console.log(JSON.stringify({ at: now(), ...entry }));
};
const pi = await PiSession.open(place, env, record);
await sleep(1500);
say({ opened: place, told: [...pi.told] });
let toldSeen = pi.told.length;
for (const line of lines) {
    const wait = /^WAIT (\d+)$/.exec(line);
    if (wait) {
        await sleep(Number(wait[1]));
    } else if (line.startsWith("SH ")) {
        const done = run("bash", ["-c", line.slice(3)], env, place);
        say({ shell: line.slice(3), status: done.status, out: done.out.split("\n").filter((l) => l.trim()).slice(0, 8) });
    } else if (line === "WAITCAPTURE") {
        const before = peerRecords(lane, cell).filter((r) => r.caller === "memory_capture").length;
        const got = await waitFor(() => peerRecords(lane, cell).filter((r) => r.caller === "memory_capture").length > before || peerRecords(lane, cell).some((r) => r.caller === "memory_capture"), 90_000, 500);
        await sleep(3000);
        say({ waitedForCapture: got, captureRequests: peerRecords(lane, cell).filter((r) => r.caller === "memory_capture").length });
    } else if (line.startsWith("/")) {
        const answer = await pi.command(line, Number(process.env.H245_QUIET_MS ?? 5000));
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
