// Seat h339: is the rule of row 6.6 given at the path, and in which request? bun probe66.ts <tag>
import { blockOf, endPeers, person, pi, rootDir, S, sentTo, sleep } from "./people";
import { peerRecords } from "./lib";
const tag = process.argv[2] ?? "s";
process.env.H339_PORT0 = "18900";
const p = await person(`probe66-${tag}`, null, rootDir(`${tag}m`));
for (const place of [`${S}/w/${tag}/c6/app`, `${S}/w/${tag}/c6/app-moved`]) {
    const label = `probe66-${tag}-${place.endsWith("moved") ? "moved" : "path"}`;
    const s = await pi(p, place, label);
    await s.prompt("What do we do at the bar?");
    await sleep(1500);
    await s.prompt("And at the bar again?");
    const status = (await s.command("/eidnara-status")).join("\n");
    await s.quit();
    const requests = peerRecords(p.lane, label).filter((r) => r.caller === "conversation");
    console.log(place, "requests", requests.length, "first block has the rule:", blockOf(p, label).includes("zq6a5"), "any request:", sentTo(p, label, "conversation").includes("zq6a5"), "| status:", /Memories: \d+/.exec(status)?.[0], /Memory Project\n- [^\n]*/.exec(status)?.[0]?.replace("\n", " "));
}
endPeers();
process.exit(0);
