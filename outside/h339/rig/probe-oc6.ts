// Seat h339: case 6 in OpenCode, on the data root and the checkouts that the serial playing left.
// (a) rows 6.6 and 6.7: is ada's rule given at the path where globex's checkout stands now, and at the moved path?
// (b) rows 6.11 and 6.12: one session id in two projects, as OpenCode lets a person reach it: a server started in
//     globex's checkout opens, by its id, a session that was made in acme's. bun probe-oc6.ts <tag of a played world>
import { rowsNaming } from "./ctx";
import { endPeers, oc, person, rootDir, S, sentTo, sleep } from "./people";
const tag = process.argv[2] ?? "s3";
const root = rootDir(`${tag}m`);
const ada = await person(`oc6-${tag}-ada`, null, root);
const gus = await person(`oc6-${tag}-gus`, null, root);
const base = `${S}/w/${tag}/c6`;
for (const [who, place, name] of [[gus, `${base}/app`, "gus at the path (globex's checkout)"], [ada, `${base}/app-moved`, "ada at the moved path"]] as const) {
    const label = `oc6-${tag}-${place.endsWith("moved") ? "moved" : "path"}`;
    const o = await oc(who, place, label);
    await o.prompt("What do we do at the bar?");
    await sleep(2000);
    await o.prompt("And at the bar again?");
    await o.quit();
    const sent = sentTo(who, label, "conversation");
    console.log(`(a) OpenCode, ${name}: requests hold ada's rule: ${sent.includes("zq6a5")}${sent.includes("zq6a5") ? ` ("${(/[^\n]*zq6a5[^\n]*/.exec(sent)?.[0] ?? "").slice(0, 100)}")` : ""}`);
}
const a = await oc(ada, `${base}/pa`, `oc6-${tag}-a`);
await a.prompt("The fuel pump is serviced in may zq6o11.");
const id = a.id;
await a.quit();
await sleep(1500);
const before = rowsNaming(root, id);
const g = await oc(gus, `${base}/pg`, `oc6-${tag}-g`, id);
const listed = ((await (await fetch(`${g.url}/session`)).json()) as Array<{ id: string }>).some((s) => s.id === id);
const answer = await g.prompt("What is next here?");
await sleep(2000);
const status = await g.command("eidnara-status", "");
const removed = await g.remove();
await sleep(4000);
console.log(`(b) gus's OpenCode, started in globex's checkout, lists acme's session: ${listed}; opened by its id it answers "${answer.slice(0, 40)}"; his model was sent ada's words: ${sentTo(gus, `oc6-${tag}-g`, "conversation").includes("zq6o11")}; told: ${g.told.join(" | ").slice(0, 330) || "nothing"}; status says: ${(status.split("\\n").filter((l) => /not open|another|refus|unavailable|Memory Project|Block, capture/i.test(l)).join(" / ") || status.slice(0, 200)).slice(0, 420)}; delete: ${removed.slice(0, 20)}; rows that name the id before ${Object.values(before).reduce((x, y) => x + y, 0)} in ${Object.keys(before).length} tables, 4 s behind the delete ${Object.values(rowsNaming(root, id)).reduce((x, y) => x + y, 0)} in ${Object.keys(rowsNaming(root, id)).length}`);
await g.quit();
endPeers();
process.exit(0);
