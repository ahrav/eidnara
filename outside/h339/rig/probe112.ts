// Seat h339: row 1.12 in OpenCode, followed further. alice's session, deleted in OpenCode by bob (another name) on the
// shared data root: what of it stands in Eidnara's stores behind the delete, a maintenance pass and a restart of the
// daemon, beside a session that alice deletes herself. bun probe112.ts <tag>
import { grepRoot, rowsNaming, World } from "./ctx";
import { run } from "./lib";
import { captured, checkout, endPeers, oc, S, sentTo, sleep } from "./people";
const tag = process.argv[2] ?? "e2";
const w = new World(tag);
const total = (rows: Record<string, number>): string => `${Object.values(rows).reduce((a, b) => a + b, 0)} rows in ${Object.keys(rows).length} tables`;
try {
    const root = await w.root("m");
    const alice = await w.who("z:alice");
    const bob = await w.who("z:bob");
    const proj = checkout(`${S}/w/${tag}/p`, alice.env);
    const a = await oc(alice, proj, `${tag}-a`);
    await a.prompt("We always coil the lines zq8o1 by the mast.");
    await captured([alice], "zq8o1");
    await a.prompt("The spare anchor lies under the thwart zq8w1.");
    const id = a.id;
    const control = await a.newSession();
    await a.prompt("The spare oar lies in the loft zq8w2.");
    await sleep(3000);
    console.log(`alice's own delete of a second session: rows before ${total(rowsNaming(root, control))}, files with its words ${grepRoot(root, "zq8w2").length}`);
    console.log("  DELETE:", await a.remove());
    await sleep(4000);
    console.log(`  4 s later: ${total(rowsNaming(root, control))} ${JSON.stringify(rowsNaming(root, control))}, files with its words ${grepRoot(root, "zq8w2").length}`);
    await a.quit();
    const before = rowsNaming(root, id);
    console.log(`alice's first session ${id.slice(0, 12)}: ${total(before)}; files with its plain message ${grepRoot(root, "zq8w1").length}`);
    const b = await oc(bob, proj, `${tag}-b`, id);
    console.log("bob opens it and types:", (await b.prompt("What is next?")).slice(0, 40), "| his model was sent alice's words:", sentTo(bob, `${tag}-b`, "conversation").includes("zq8w1"));
    await sleep(1500);
    console.log("  bob is told:", b.told.join(" | ").slice(0, 400));
    console.log("  bob's DELETE:", await b.remove());
    await sleep(4000);
    console.log("  bob is told behind it:", b.told.slice(1).join(" | ").slice(0, 400) || "nothing more");
    console.log(`  4 s later: ${total(rowsNaming(root, id))}; equal to before: ${JSON.stringify(rowsNaming(root, id)) === JSON.stringify(before)}`);
    await b.quit();
    const a2 = await oc(alice, proj, `${tag}-a2`);
    console.log("alice's OpenCode answers for her session:", (await fetch(`${a2.url}/session/${id}`)).status, "| sessions it lists:", ((await (await fetch(`${a2.url}/session`)).json()) as unknown[]).length);
    await a2.prompt("Where is the spare anchor?");
    await sleep(40_000);
    console.log(`40 s and one maintenance pass later, with alice at work: ${total(rowsNaming(root, id))}; files with the plain message ${grepRoot(root, "zq8w1").length} ${grepRoot(root, "zq8w1").slice(0, 3).join(", ")}`);
    await a2.quit();
    console.log("restart:", run("eidnara", ["daemon", "restart"], w.op("m").env, `${S}/i`).out.split("\n")[0]);
    const a3 = await oc(alice, proj, `${tag}-a3`);
    await a3.prompt("And the spare oar?");
    await sleep(40_000);
    console.log(`behind a restart of the daemon and 40 s: ${total(rowsNaming(root, id))} ${JSON.stringify(rowsNaming(root, id))}; files with the plain message ${grepRoot(root, "zq8w1").length}`);
    await a3.quit();
} finally {
    endPeers();
}
process.exit(0);
