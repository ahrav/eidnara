// h292 probe I: the shared shelf, kept twice (once in each organization's data root), after a correction in one.
import { readFileSync } from "node:fs";
import { Gateway, S, seed } from "./gw";

const keys: Record<string, { object_id: string; revision: number }> = JSON.parse(readFileSync(`${S}/keys-A.json`, "utf8"));
const r = seed("A", { workspace: "shared-release-partners", existing_project: false, author: "sam", write: { correct: { predecessor: { object_id: keys.S1.object_id, revision: keys.S1.revision }, memory: { category: "FACT", summary: "Partners are told that a release ships at the start of the week.", rationale: "", source_kind: "user", lineage: "eidnara_memory" } } } });
console.log(`I correct S1 in Acme's root: status ${r.status} ${r.out} ${r.err}`);
for (const [root, who] of [["A", "ben"], ["Z", "cy"]] as const) {
    const gw = new Gateway(root, `${S}/runs/probe-i.transcript`);
    await gw.send("bind", { versions: [1, 2], workspace: "shared-release-partners", principal: who, host_session: "probe-i", sources: ["memory"], operations: ["find", "read"] });
    const read = await gw.send("read", { source: "memory", key: keys.S1.object_id, revision: 1, deadline_ms: 5000 });
    console.log(`I root ${root} as ${who}: Read S1 at revision 1: ${JSON.stringify(read)}`);
    if (read.outcome === "changed") console.log(`I root ${root} as ${who}: Read S1 at the head: ${JSON.stringify(await gw.send("read", { source: "memory", key: read.key, revision: read.revision, deadline_ms: 5000 }))}`);
    await gw.close();
}
