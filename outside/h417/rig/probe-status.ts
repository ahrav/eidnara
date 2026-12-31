// Seat h339: what a person's status says of the file of whoever started the daemon: bun probe-status.ts <tag>
import { World } from "./ctx";
import { checkout, endPeers, oc, pi, S } from "./people";
const tag = process.argv[2] ?? "e3";
const w = new World(tag);
try {
    await w.root("m");
    const bob = await w.who("z:bob");
    const proj = checkout(`${S}/w/${tag}/p`, bob.env);
    const o = await oc(bob, proj, `${tag}-ob`);
    await o.prompt("What is next?");
    const status = await o.command("eidnara-status", "");
    console.log("OpenCode:", status.split("\\n").filter((l) => /config|restart|mismatch/i.test(l)).join("\n").slice(0, 1500));
    await o.quit();
    const p = await pi(bob, proj, `${tag}-pb`);
    await p.prompt("What is next?");
    const ps = (await p.command("/eidnara-status")).join("\n");
    console.log("Pi:", ps.split("\n").filter((l) => /config|restart|mismatch|op-m/i.test(l)).join("\n").slice(0, 800) || "(no line of Pi's status names the daemon's file)");
    await p.quit();
} finally {
    endPeers();
}
process.exit(0);
