// h292 probe H: the mistakes a host's developer makes while wiring six shelves, and what each answer and each
// line of the gateway's log says. Also two corrections: who an answer names behind a correction by another person,
// and a person's own statement corrected without `own`.
import { readFileSync } from "node:fs";
import { Gateway, S, seed } from "./gw";

const keys: Record<string, { object_id: string; revision: number }> = JSON.parse(readFileSync(`${S}/keys-B.json`, "utf8"));
const base = { versions: [1, 2], workspace: "lantern", principal: "ada", host_session: "probe-h" };
let n = 0;
const fresh = () => new Gateway("B", `${S}/runs/probe-h-${++n}.transcript`);
const logOf = (gw: Gateway) => readFileSync(`${gw.transcript}.stderr`, "utf8").trim().split("\n");
const lastLog = (gw: Gateway) => logOf(gw).at(-1);
const which = process.argv[2] ?? "all";

if (which === "all" || which === "mistakes") {
    {
        const gw = fresh();
        await gw.send("bind", { ...base, sources: ["memory", "team"], operations: ["find", "read", "reach"] });
        const a = await gw.send("reach", { sources: [{ source: "team", workspace: "team-release-crew" }, { source: "organization", workspace: "org-acme" }] });
        console.log(`H1 reach names an alias that Bind's sources did not list: ${JSON.stringify(a)} | log: ${lastLog(gw)}`);
        const b = await gw.send("reach", { sources: [{ source: "team", workspace: "team-release-crew" }] });
        console.log(`H1b the same binding, reach of the listed alias alone: ${JSON.stringify(b)}`);
        const c = await gw.send("reach", { sources: [{ source: "team", workspace: "team-release-crew" }] });
        console.log(`H3 a second reach on a reached binding: ${JSON.stringify(c)} | log: ${lastLog(gw)}`);
        await gw.close();
    }
    {
        const gw = fresh();
        await gw.send("bind", { ...base, sources: ["memory", "team"], operations: ["find", "read"] });
        const a = await gw.send("reach", { sources: [{ source: "team", workspace: "team-release-crew" }] });
        console.log(`H2 Bind's operations do not list reach: ${JSON.stringify(a)} | log: ${lastLog(gw)}`);
        const f = await gw.send("find", { query: "Thursday", sources: ["memory", "team"], limit: 5, deadline_ms: 5000 });
        console.log(`H4 Find names an alias that no reach mapped: ${JSON.stringify(f)} | log: ${lastLog(gw)}`);
        await gw.close();
    }
    {
        const gw = fresh();
        const a = await gw.send("bind", { ...base, sources: ["memory", "team-release"], operations: ["find", "read", "reach"] });
        console.log(`H5 an alias with a hyphen: ${JSON.stringify(a)} | log: ${lastLog(gw)}`);
        const b = await gw.send("bind", { ...base, sources: ["memory", "Team"], operations: ["find", "read", "reach"] });
        console.log(`H5b an alias with a capital: ${JSON.stringify(b)} | log: ${lastLog(gw)}`);
        await gw.close();
    }
    {
        const gw = fresh();
        await gw.send("bind", { ...base, sources: ["memory", "team", "organization"], operations: ["find", "read", "reach"] });
        const a = await gw.send("reach", { sources: [{ source: "team", workspace: "org-acme" }, { source: "organization", workspace: "org-acme" }] });
        console.log(`H6 two aliases for one workspace: ${JSON.stringify(a)} | log: ${lastLog(gw)}`);
        const b = await gw.send("reach", { sources: [{ source: "team", workspace: "lantern" }] });
        console.log(`H6b an alias for the binding's own workspace: ${JSON.stringify(b)} | log: ${lastLog(gw)}`);
        await gw.close();
    }
    {
        const gw = fresh();
        const a = await gw.send("bind", { ...base, versions: [1], sources: ["memory", "team"], operations: ["find", "read", "reach"] });
        console.log(`H7 version 1 offered alone, with an alias and reach: bound at version ${a.version}`);
        const r = await gw.send("reach", { sources: [{ source: "team", workspace: "team-release-crew" }] });
        console.log(`H7 reach under version 1: ${JSON.stringify(r)} | log: ${lastLog(gw)}`);
        const f = await gw.send("find", { query: "Thursday", sources: ["memory", "team"], limit: 5, deadline_ms: 5000 });
        console.log(`H7 Find: ${JSON.stringify(f)}`);
        await gw.close();
    }
    {
        const gw = fresh();
        await gw.send("bind", { ...base, sources: ["memory", "team"], operations: ["find", "read", "reach"] });
        const a = await gw.send("reach", { sources: [{ source: "team", workspace: "team-relase-crew" }] });
        const f = await gw.send("find", { query: "Thursday", sources: ["memory", "team"], limit: 5, deadline_ms: 5000 });
        console.log(`H8 a mistyped workspace id in reach: ${JSON.stringify(a)}; Find: ${JSON.stringify(f)}`);
        await gw.close();
    }
}

if (which === "all" || which === "correct") {
    const mem = (summary: string) => ({ category: "DECISION", summary, rationale: "", source_kind: "user", lineage: "eidnara_memory" });
    // (a) Ben corrects the organization's rule O1 by the seeding mode
    const a = seed("B", { workspace: "org-acme", existing_project: false, author: "ben", write: { correct: { predecessor: { object_id: keys.O1.object_id, revision: keys.O1.revision }, memory: mem("Acme releases ship on Monday.") } } });
    console.log(`Ha Ben corrects O1: status ${a.status} ${a.out} ${a.err}`);
    // (b) Ada's own P1 corrected with author alone (no `own`), and by Ben with own
    const b = seed("B", { workspace: "lantern", existing_project: false, author: "ada", write: { correct: { predecessor: { object_id: keys.P1.object_id, revision: keys.P1.revision }, memory: { ...mem("I prefer to ship a release on Wednesday, and so should everyone."), category: "PREFERENCE" } } } });
    console.log(`Hb Ada corrects her own P1 with no own: status ${b.status} ${b.out} ${b.err}`);
    const c = seed("B", { workspace: "lantern", existing_project: false, author: "ben", own: true, write: { correct: { predecessor: { object_id: keys.P2.object_id, revision: keys.P2.revision }, memory: { ...mem("Ben rewrote this."), category: "PREFERENCE" } } } });
    console.log(`Hc Ben corrects Ada's own P2 with own: status ${c.status} ${c.out} ${c.err}`);
    for (const principal of ["ada", "ben"]) {
        const gw = fresh();
        await gw.send("bind", { ...base, principal, sources: ["memory", "organization"], operations: ["find", "read", "reach"] });
        await gw.send("reach", { sources: [{ source: "organization", workspace: "org-acme" }] });
        const o1 = await gw.send("read", { source: "organization", key: keys.O1.object_id, revision: 1, deadline_ms: 5000 });
        console.log(`H as ${principal}: Read O1 at its first revision: ${JSON.stringify(o1)}`);
        if (o1.outcome === "changed") console.log(`H as ${principal}: Read O1 at the head: ${JSON.stringify(await gw.send("read", { source: "organization", key: o1.key, revision: o1.revision, deadline_ms: 5000 }))}`);
        const p1 = await gw.send("read", { source: "memory", key: keys.P1.object_id, revision: 1, deadline_ms: 5000 });
        console.log(`H as ${principal}: Read P1 at its first revision: ${JSON.stringify(p1)}`);
        if (p1.outcome === "changed") console.log(`H as ${principal}: Read P1 at the head: ${JSON.stringify(await gw.send("read", { source: "memory", key: p1.key, revision: p1.revision, deadline_ms: 5000 }))}`);
        const f = await gw.send("find", { query: "Wednesday Monday Friday", sources: ["memory", "organization"], limit: 5, deadline_ms: 5000 });
        console.log(`H as ${principal}: Find "Wednesday Monday Friday": ${JSON.stringify(f.results)}`);
        await gw.close();
    }
}
