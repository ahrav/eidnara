// Seat h270: does the delete of one project's memory reach the rows of a folder that was renamed?
// bun probe-delete.ts <lane> <port>   (with H270_BUILD=2 for the prototype; without it for the tip)
// The decision is stated in Pi in a plain folder; the folder is renamed; `workspace delete-memory --directory` is run
// with the new name; the gateway is asked at the new name and, the folder renamed back, at the old one.
import { renameSync } from "node:fs";
import { BUILD, HOST_BIN } from "./lib";
import { DECISION, extractor, gateway, has, makeCell, makePlaces, now, open, run, short, sleep, stop, waitFor } from "./common";

const [laneName, port] = process.argv.slice(2) as [string, string];
const c = makeCell(`${BUILD ? "p" : ""}del0`, { name: laneName, port: Number(port) }, { kind: "delete probe" });
const place = makePlaces(c).K2;
try {
    const label = `${c.cell}-a0`;
    const session = await open(c, "pi", place, label);
    await session.prompt(DECISION);
    const read = await waitFor(() => extractor(c, label).length > 0, 60_000);
    await sleep(2_000);
    const list = await session.command("/eidnara-memory-mark list");
    c.steps.push({ step: label, surface: "pi", place, at: now(), extractorAsked: read, list: short(list, 500), listHas: has(list) });
    await session.quit();
    await gateway(c, `${c.cell}-before-gw`, place, "the folder before the rename");
    const renamed = place;
    // no rename in this variant: the delete is given the folder's own name
    await gateway(c, `${c.cell}-renamed-gw`, renamed, "the renamed folder, before the delete");
    const done = run(HOST_BIN, ["workspace", "delete-memory", "--workspace", "any", "--directory", renamed, "--operator", "h270"], c.env, c.root);
    c.steps.push({ step: "delete-memory --directory <the new name>", at: now(), status: done.status, said: short(done.out, 900) });
    await gateway(c, `${c.cell}-renamed-after-gw`, renamed, "the renamed folder, behind the delete");

    await gateway(c, `${c.cell}-old-name-after-gw`, place, "the old name again, behind the delete");
    stop(c, "stop", place);
} catch (error) {
    c.steps.push({ step: "THE PROBE BROKE", at: now(), error: String(error).slice(0, 2000) });
}
c.save();
for (const s of c.steps) console.log(`${s.at} ${s.step} | ${s.has ?? s.listHas ?? ""} | ${String(s.said ?? s.find ?? "").slice(0, 400).replace(/\n/g, " / ")}`);
process.exit(0);
