import { Gateway, reports } from "./lib";
const [root, projDir] = process.argv.slice(2);
const g = new Gateway(root);
await g.bind("proj-01", "alice", { directory: `${projDir}/proj-01`, existing_project: true, host_session: "edges" });
const say = (a: any) => a.refusal ? `refusal ${a.refusal}` : `${(a.results ?? []).length} results ${reports(a)}`;
console.log("limit 33:", say((await g.find("deploy", 33)).answer));
console.log("limit 32:", say((await g.find("deploy", 32)).answer));
console.log("query of 4,096 bytes:", say((await g.find("deploy " + "x".repeat(4089), 32)).answer));
console.log("query of 4,097 bytes:", say((await g.find("deploy " + "x".repeat(4090), 32)).answer));
const cands = (n: number) => Array.from({ length: n }, (_, i) => ({ source: "host_records", key: `k${i}`, revision: 1, fields: [`deploy ticket ${i}`] }));
console.log("1,024 candidates:", say((await g.find("deploy", 32, ["host_records"], 5000, { candidates: cands(1024) })).answer));
console.log("1,025 candidates:", say((await g.find("deploy", 32, ["host_records"], 5000, { candidates: cands(1025) })).answer));
const both = await g.find("deploy", 32, ["memory", "host_records"], 5000, { candidates: cands(1024) });
console.log("memory beside 1,024 candidates:", say(both.answer), "of which host_records", (both.answer.results ?? []).filter((r: any) => r.source === "host_records").length, `${both.ms.toFixed(0)} ms`);
for (const d of [1, 5, 10, 20]) { const f = await g.find("deploy", 32, ["memory"], d); console.log(`deadline ${d} ms:`, say(f.answer), `${f.ms.toFixed(1)} ms`); }
await g.close();
