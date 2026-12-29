// Seat h270: a plain folder moved to another file system and back, through Pi and the gateway.
// bun probe-crossfs.ts <lane> <port> <directory on another file system>   (H270_BUILD=2 for the prototype)
// The decision is stated in Pi in a plain folder; the folder is moved with `mv` to the other file system, where a new
// Pi session and the gateway are asked; it is moved back, and the gateway is asked at the old path.
import { mkdirSync } from "node:fs";
import { PRE } from "./lib";
import { ask, DECISION, extractor, gateway, has, makeCell, makePlaces, now, open, run, short, sleep, stop, waitFor } from "./common";

const [laneName, port, other] = process.argv.slice(2) as [string, string, string];
const c = makeCell(`${PRE}xfs`, { name: laneName, port: Number(port) }, { kind: "another file system" });
const place = makePlaces(c).K2;
const sh = (command: string): string => run("bash", ["-c", command], c.env, c.root).out.trim();
const identity = (where: string): string => sh(`stat -c 'dev=%d ino=%i born=%w' "${where}"; stat -f -c 'type=%T' "${where}"`).replace(/\n/g, " | ");
try {
    const label = `${c.cell}-a0`;
    const session = await open(c, "pi", place, label);
    await session.prompt(DECISION);
    const read = await waitFor(() => extractor(c, label).length > 0, 60_000);
    await sleep(2_000);
    const list = await session.command("/eidnara-memory-mark list");
    c.steps.push({ step: label, surface: "pi", place, at: now(), extractorAsked: read, listHas: has(list), identity: identity(place) });
    await session.quit();
    await gateway(c, `${c.cell}-before-gw`, place, "the folder before the move");
    mkdirSync(other, { recursive: true });
    const moved = `${other}/plain`;
    c.steps.push({ step: "mv to the other file system", at: now(), said: sh(`mv "${place}" "${moved}" && echo moved`), identity: identity(moved) });
    await ask(c, "pi", moved, `${c.cell}-moved-h1`, "the folder on the other file system");
    await gateway(c, `${c.cell}-moved-gw`, moved, "the folder on the other file system");
    c.steps.push({ step: "mv back", at: now(), said: sh(`mv "${moved}" "${place}" && echo moved`), identity: identity(place) });
    await gateway(c, `${c.cell}-back-gw`, place, "the folder at its old path again");
    stop(c, "stop", place);
} catch (error) {
    c.steps.push({ step: "THE PROBE BROKE", at: now(), error: String(error).slice(0, 2000) });
}
c.save();
for (const s of c.steps) console.log(`${s.at} ${s.step} | ${s.has ?? s.listHas ?? ""} | ${s.statusProject ?? ""} | ${short(String(s.identity ?? s.said ?? s.find ?? ""), 300)}`);
process.exit(0);
