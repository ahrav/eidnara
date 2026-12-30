// Seat h339: whose waiting messages does a session's status count? bun probe110.ts <tag>
// alice (named) types rules whose reading is held and closes Pi; bob (named), who never typed in the checkout, opens Pi
// and asks for the status before and behind a message of his own, whose reading is held as well.
import { writeFileSync } from "node:fs";
import { World } from "./ctx";
import { peerDir } from "./lib";
import { checkout, endPeers, pi, S, sleep } from "./people";
const tag = process.argv[2] ?? "e1";
const n = Number(process.argv[3] ?? "1");
const w = new World(tag);
const waitLine = (status: string): string => status.split("\n").filter((l) => /wait/i.test(l)).join(" ").replace(/\s+/g, " ").slice(0, 330) || "(no line on waiting messages)";
try {
    await w.root("m");
    const alice = await w.who("x:alice");
    const bob = await w.who("x:bob");
    const carl = await w.who("x:carl", null);
    const proj = checkout(`${S}/w/${tag}/p`, alice.env);
    for (const p of [alice, bob, carl]) writeFileSync(`${peerDir(p.lane)}/slow-capture`, "");
    const a = await pi(alice, proj, `${tag}-a`);
    for (let i = 1; i <= n; i += 1) await a.prompt(`We always tar the hull zq9a${i} in march.`);
    console.log("alice's own status:", waitLine((await a.command("/eidnara-status")).join("\n")));
    await sleep(1000);
    a.kill();
    await sleep(1000);
    const b = await pi(bob, proj, `${tag}-b`);
    console.log("bob, before he types:", waitLine((await b.command("/eidnara-status")).join("\n")));
    await b.prompt("What is next?");
    console.log("bob, behind one message of his own:", waitLine((await b.command("/eidnara-status")).join("\n")));
    await b.quit();
    const c = await pi(carl, proj, `${tag}-c`);
    console.log("carl (no name), before he types:", waitLine((await c.command("/eidnara-status")).join("\n")));
    await c.prompt("What is next?");
    console.log("carl, behind one message of his own:", waitLine((await c.command("/eidnara-status")).join("\n")));
    await c.quit();
} finally {
    endPeers();
}
process.exit(0);
