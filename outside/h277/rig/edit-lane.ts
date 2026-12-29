// A second lane for the probes beside the cells: its own scripted model (peer-b), its own data root and daemon, and
// its own repository, chosen by the environment of the run (H277_LANE=b).
import { readFileSync, writeFileSync } from "node:fs";
const swapIn = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`not found in ${file}: ${from.slice(0, 70)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
swapIn("/data/tsw/tmp/h277.Cm7obu/rig/lib.ts", [[`NODE_EXTRA_CA_CERTS: \`\${S}/peer-a/cert.pem\``, `NODE_EXTRA_CA_CERTS: \`\${S}/peer-\${lane.name}/cert.pem\``]]);
swapIn("/data/tsw/tmp/h277.Cm7obu/rig/hands.ts", [
    [`export const lane: Lane = { name: "a", port: 18277 };\nexport const dataRoot = \`\${S}/d/base\`;`, `const B = process.env.H277_LANE === "b";\nexport const lane: Lane = B ? { name: "b", port: 18279 } : { name: "a", port: 18277 };\nexport const dataRoot = B ? \`\${S}/d/two\` : \`\${S}/d/base\`;`],
    [`export const repo = \`\${S}/w/repo\`;\nexport const OUT = \`\${S}/out/cells\`;`, `export const repo = B ? \`\${S}/w/repo2\` : \`\${S}/w/repo\`;\nexport const OUT = B ? \`\${S}/out/probes\` : \`\${S}/out/cells\`;`],
]);
for (const file of ["/data/tsw/tmp/h277.Cm7obu/rig/race.ts", "/data/tsw/tmp/h277.Cm7obu/rig/probe-late.ts"]) {
    let t = readFileSync(file, "utf8");
    t = t.replaceAll("`${S}/peer-a/logs/", "`${S}/peer-${lane.name}/logs/");
    writeFileSync(file, t);
}
console.log("changed");
