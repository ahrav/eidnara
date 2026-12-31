// Seat h339: row 2.5 in OpenCode, asked twice: is team x's rule given at mono/team-y, at mono, and what does the status
// name as the project? bun probe25.ts <tag of a played world>
import { endPeers, oc, person, pi, rootDir, S, sentTo, sleep } from "./people";
const tag = process.argv[2] ?? "s3";
const p = await person(`probe25-${tag}`, null, rootDir(`${tag}m`));
for (const place of [`${S}/w/${tag}/c2/mono/team-y`, `${S}/w/${tag}/c2/mono`]) {
    const label = `probe25-${tag}-${place.endsWith("mono") ? "root" : "teamy"}`;
    const o = await oc(p, place, label);
    await o.prompt("Where are the charts?");
    await sleep(2000);
    await o.prompt("And the charts again?");
    const status = await o.command("eidnara-status", "");
    await o.quit();
    const project = [...status.matchAll(/(Block, capture and list|Memory search, memory tool and the count|Memory Project\\n-)[^\\]*/g)].map((m) => m[0].replace("\\n", " ")).join("; ") || "?";
    console.log(`OpenCode at ${place.split("/c2/")[1]}: requests hold team x's rule: ${sentTo(p, label, "conversation").includes("zq2h5")}; status: ${project.slice(0, 300)}`);
}
const s = await pi(p, `${S}/w/${tag}/c2/mono/team-y`, `probe25-${tag}-pi`);
await s.prompt("Where are the charts?");
const ps = (await s.command("/eidnara-status")).join("\n");
await s.quit();
console.log(`Pi at mono/team-y: requests hold team x's rule: ${sentTo(p, `probe25-${tag}-pi`, "conversation").includes("zq2h5")}; status: ${/Memory Project\n- [^\n]*/.exec(ps)?.[0]?.replace("\n", " ")}; ${/Memories: \d+/.exec(ps)?.[0]}`);
endPeers();
process.exit(0);
