// Seat h270: a stranger that is given the inode number of a removed folder must not be given its rules.
// bun probe-reuse.ts <lane> <port>   (H270_BUILD=2 for the prototype)
// The decision is stated in Pi in a plain folder; the folder is removed; new folders are made beside it until one has
// the removed folder's inode number; the gateway is mapped to that one.
import { mkdirSync, rmSync, statSync } from "node:fs";
import { BUILD } from "./lib";
import { DECISION, extractor, gateway, has, makeCell, makePlaces, now, open, run, short, sleep, stop, waitFor } from "./common";

const [laneName, port] = process.argv.slice(2) as [string, string];
const c = makeCell(`${BUILD ? "p" : ""}reuse`, { name: laneName, port: Number(port) }, { kind: "inode reuse probe" });
const place = makePlaces(c).K2;
const birth = (path: string): string => run("stat", ["-c", "%i %w", path], c.env, c.root).out.trim();
try {
    const label = `${c.cell}-a0`;
    const session = await open(c, "pi", place, label);
    await session.prompt(DECISION);
    const read = await waitFor(() => extractor(c, label).length > 0, 60_000);
    await sleep(2_000);
    const list = await session.command("/eidnara-memory-mark list");
    c.steps.push({ step: label, surface: "pi", place, at: now(), extractorAsked: read, listHas: has(list) });
    await session.quit();
    await gateway(c, `${c.cell}-before-gw`, place, "the folder before it is removed");
    const was = statSync(place).ino;
    const wasBirth = birth(place);
    rmSync(place, { recursive: true, force: true });
    run("sync", [], c.env, c.root);
    await sleep(5_000);
    let stranger = "";
    let made = 0;
    for (let round = 0; round < 6 && !stranger; round++) {
        for (let n = 0; n < 2_000 && !stranger; n++) {
            const path = `${c.root}/stranger-${round}-${n}`;
            mkdirSync(path);
            made += 1;
            if (statSync(path).ino === was) stranger = path;
        }
        if (!stranger) await sleep(3_000);
    }
    c.steps.push({ step: "the stranger", at: now(), removedFolder: wasBirth, foldersMade: made, stranger: stranger || null, strangerIs: stranger ? birth(stranger) : null });
    if (stranger) await gateway(c, `${c.cell}-stranger-gw`, stranger, "a new folder at another path with the removed folder's inode number");
    stop(c, "stop", c.root);
} catch (error) {
    c.steps.push({ step: "THE PROBE BROKE", at: now(), error: String(error).slice(0, 2000) });
}
c.save();
for (const s of c.steps) console.log(`${s.at} ${s.step} | ${s.has ?? s.listHas ?? ""} | ${short(JSON.stringify({ removedFolder: s.removedFolder, foldersMade: s.foldersMade, stranger: s.stranger, strangerIs: s.strangerIs, find: s.find }), 500)}`);
process.exit(0);
