// h292 probe D: the task is over. What the documents give a host to stop a task's statements being served.
import { readFileSync } from "node:fs";
import { Gateway, S, seed } from "./gw";
import { PEOPLE } from "./world";

const keys: Record<string, { object_id: string; revision: number }> = JSON.parse(readFileSync(`${S}/keys-A.json`, "utf8"));
const idOf = new Map(Object.entries(keys).map(([id, k]) => [k.object_id, id]));
const show = (answer: any) =>
    `[${answer.sources.map((r: any) => `${r.source}:${r.outcome}`).join(" ")}] ${answer.results.map((r: any) => `${idOf.get(r.key) ?? r.key}@${r.source}`).join(" ")}`;
const open = async (who: string, session: string) => {
    const person = PEOPLE[who];
    const gw = new Gateway("A", `${S}/runs/probe-d.transcript`);
    const aliases = Object.keys(person.aliases);
    await gw.send("bind", { versions: [1, 2], workspace: person.workspace, principal: who, host_session: session, sources: ["memory", ...aliases], operations: ["find", "read", "reach", "end"] });
    await gw.send("reach", { sources: aliases.map((source) => ({ source, workspace: person.aliases[source] })) });
    return { gw, sources: ["memory", ...aliases] };
};
const ask = (g: { gw: Gateway; sources: string[] }) => g.gw.send("find", { query: "holiday checklist migration", sources: g.sources, limit: 10, deadline_ms: 5000 });

const ada = await open("ada", "probe-d-ada");
const ann = await open("ann", "probe-d-ann");
console.log(`D0 ada, task open:            ${show(await ask(ada))}`);
console.log(`D1 ada sends end(task):       ${JSON.stringify(await ada.gw.send("end", { source: "task" }))}`);
console.log(`D1 ada, behind the end:       ${show(await ask(ada))}`);
console.log(`D2 ann's gateway, same time:  ${show(await ask(ann))}`);
await ada.gw.close();
const again = await open("ada", "probe-d-ada-2");
console.log(`D3 ada, a new gateway with the same Bind and reach: ${show(await ask(again))}`);
// D4: a version 1 binding of the task's workspace, as the tool mode's first launch line makes one
const v1 = new Gateway("A", `${S}/runs/probe-d.transcript`);
await v1.send("bind", { versions: [1], workspace: "task-417", principal: "anyone", host_session: "probe-d-v1", sources: ["memory"], operations: ["find", "read"] });
console.log(`D4 any principal, version 1, workspace task-417: ${show(await v1.send("find", { query: "holiday checklist migration", sources: ["memory"], limit: 10, deadline_ms: 5000 }))}`);
await v1.close();
// D5: the one record with an end in the contract: a REJECTED_APPROACH whose summary names `Expires at`
const past = Date.now() - 60_000;
const future = Date.now() + 8_000;
const rejected = (name: string, at: number) =>
    seed("A", {
        workspace: "task-417",
        existing_project: false,
        author: "ada",
        write: { put: { name, memory: { category: "REJECTED_APPROACH", summary: `Trigger: release 3.2 probe ${name}\nRejected strategy: ship on the holiday\nRejection reason: the task ends\nExpires at: ${at}`, rationale: "", source_kind: "user", lineage: "eidnara_memory" } } },
    });
const r1 = rejected("h292-T-expired", past);
const r2 = rejected("h292-T-expiring", future);
console.log(`D5 seed expired: ${r1.status} ${r1.out} ${r1.err}; expiring in 8 s: ${r2.status} ${r2.out} ${r2.err}`);
idOf.set(JSON.parse(r1.out).object_id, "T-expired");
idOf.set(JSON.parse(r2.out).object_id, "T-expiring");
const probe = () => again.gw.send("find", { query: "probe holiday", sources: ["task"], limit: 10, deadline_ms: 5000 });
console.log(`D5 at once:      ${show(await probe())}`);
await Bun.sleep(9_000);
console.log(`D5 9 s later:    ${show(await probe())}`);
console.log(`D5 Read of the expired key: ${JSON.stringify(await again.gw.send("read", { source: "task", key: JSON.parse(r1.out).object_id, revision: 1, deadline_ms: 5000 })).slice(0, 400)}`);
// D6: retire the five by seeding, as the README gives it
for (const id of ["T1", "T2", "T3", "T4", "T5"]) {
    const r = seed("A", { workspace: "task-417", existing_project: false, author: "ada", write: { retire: { memory: { object_id: keys[id].object_id, revision: keys[id].revision } } } });
    console.log(`D6 retire ${id} with author ada: ${r.status} ${r.out} ${r.err}`);
}
console.log(`D6 ada, behind the retirements: ${show(await ask(again))}`);
console.log(`D6 ann's gateway:               ${show(await ask(ann))}`);
console.log(`D6 Read T1 as ada: ${JSON.stringify(await again.gw.send("read", { source: "task", key: keys.T1.object_id, revision: 1, deadline_ms: 5000 }))}`);
await again.gw.close();
await ann.gw.close();
