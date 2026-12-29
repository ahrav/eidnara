// h292 probes G: (1) the label of a seeded statement by `source_kind`; (2) a statement that the workspace reads and
// that applies to one person; (3) the organization's rules as records the host owns (`host_records`);
// (4) more shelves than Bind's `sources` holds; (5) the shared shelf copied into the other organization's root.
import { readFileSync } from "node:fs";
import { Gateway, S, seed } from "./gw";
import { STATEMENTS } from "./world";

const keys: Record<string, { object_id: string; revision: number }> = JSON.parse(readFileSync(`${S}/keys-B.json`, "utf8"));
const idOf = new Map(Object.entries(keys).map(([id, k]) => [k.object_id, id]));
const which = process.argv[2] ?? "all";

if (which === "all" || which === "1") {
    const gw = new Gateway("B", `${S}/runs/probe-g1.transcript`);
    await gw.send("bind", { versions: [1, 2], workspace: "pg-kinds", principal: "ada", host_session: "probe-g1", sources: ["memory"], operations: ["find", "read"] });
    for (const kind of ["user", "assistant", "model", "memory_classifier"]) {
        for (const lineage of ["eidnara_memory", "h292_host"]) {
            const r = seed("B", { workspace: "pg-kinds", existing_project: false, author: "olga", write: { put: { name: `pg-${kind}-${lineage}`, memory: { category: "DECISION", summary: `The probe kiln rule of kind ${kind} and lineage ${lineage}.`, rationale: "", source_kind: kind, lineage } } } });
            const key = r.status === 0 ? JSON.parse(r.out).object_id : null;
            const read = key ? await gw.send("read", { source: "memory", key, revision: 1, deadline_ms: 5000 }) : null;
            console.log(`G1 source_kind=${kind} lineage=${lineage}: seed ${r.status} ${r.err}; Read provenance ${JSON.stringify(read?.provenance)}`);
        }
    }
    await gw.close();
}

if (which === "all" || which === "2") {
    const base = { workspace: "pg-applies", existing_project: false, write: { put: { name: "pg-applies-1", memory: { category: "DECISION", summary: "Ada is the probe release manager this week.", rationale: "", source_kind: "user", lineage: "eidnara_memory" } } } };
    for (const extra of [{ author: "tess", applies_to: "ada" }, { author: "tess", own: false, applies_to: "ada" }, { applies_to: "ada" }]) {
        const r = seed("B", { ...base, ...extra });
        console.log(`G2 seeding with ${JSON.stringify(extra)}: status ${r.status}; ${r.out} ${r.err}`);
    }
    const r = seed("B", { ...base, author: "tess", own: true });
    console.log(`G2 seeding with author tess, own true: status ${r.status}; ${r.out} ${r.err}`);
    for (const principal of ["tess", "ada"]) {
        const gw = new Gateway("B", `${S}/runs/probe-g2.transcript`);
        await gw.send("bind", { versions: [1, 2], workspace: "pg-applies", principal, host_session: "probe-g2", sources: ["memory"], operations: ["find", "read"] });
        console.log(`G2 Find "probe release manager" as ${principal}: ${JSON.stringify((await gw.send("find", { query: "probe release manager", sources: ["memory"], limit: 5, deadline_ms: 5000 })).results)}`);
        await gw.close();
    }
}

if (which === "all" || which === "3") {
    // Ada's binding with the organization's five rules sent as candidates of `host_records` in place of the alias.
    const gw = new Gateway("B", `${S}/runs/probe-g3.transcript`);
    await gw.send("bind", { versions: [1, 2], workspace: "lantern", principal: "ada", host_session: "probe-g3", sources: ["memory", "team", "host_records"], operations: ["find", "read", "reach"] });
    await gw.send("reach", { sources: [{ source: "team", workspace: "team-release-crew" }] });
    const candidates = STATEMENTS.filter((s) => s.shelf === "organization").map((s) => ({ source: "host_records", key: `org-handbook/${s.id}`, revision: 7, fields: [s.summary, s.rationale] }));
    for (const [query, limit] of [["which day does a release ship", 5], ["how many approvals before the release tag is pushed", 5], ["how is the changelog written", 5]] as const) {
        for (const sources of [["memory", "team", "host_records"], ["host_records", "team", "memory"]]) {
            const answer = await gw.send("find", { query, sources, limit, deadline_ms: 5000, candidates });
            console.log(`G3 "${query}" sources ${JSON.stringify(sources)}: ${answer.results.map((r: any) => `${idOf.get(r.key) ?? r.key}@${r.source}${r.provenance ? `(${r.provenance.scope})` : "(no provenance)"}`).join("  ")}`);
        }
    }
    await gw.close();
}

if (which === "all" || which === "4") {
    const many = Array.from({ length: 16 }, (_, n) => `task_${n + 1}`);
    const gw = new Gateway("B", `${S}/runs/probe-g4.transcript`);
    console.log(`G4 Bind with memory and 16 aliases (17 sources): ${JSON.stringify(await gw.send("bind", { versions: [1, 2], workspace: "lantern", principal: "ada", host_session: "probe-g4", sources: ["memory", ...many], operations: ["find", "read", "reach"] }))}`);
    const bound = await gw.send("bind", { versions: [1, 2], workspace: "lantern", principal: "ada", host_session: "probe-g4", sources: ["memory", ...many.slice(0, 15)], operations: ["find", "read", "reach"] });
    console.log(`G4 Bind with memory and 15 aliases (16 sources): version ${bound.version}, refusal ${bound.refusal}`);
    console.log(`G4 reach of 15: ${JSON.stringify(await gw.send("reach", { sources: many.slice(0, 15).map((source, n) => ({ source, workspace: `pg-task-${n + 1}` })) }))}`);
    const found = await gw.send("find", { query: "release", sources: ["memory", ...many.slice(0, 15)], limit: 3, deadline_ms: 5000 });
    console.log(`G4 one Find over 16 sources: ${found.sources.map((r: any) => r.outcome).join(" ")}; ${found.results.length} results`);
    await gw.close();
}

if (which === "all" || which === "5") {
    // Workaround for the partner: the five shared statements written a second time, into the other organization's root.
    const copies: Record<string, string> = {};
    for (const s of STATEMENTS.filter((x) => x.shelf === "shared")) {
        const r = seed("Z", { workspace: s.workspace, existing_project: false, author: s.author, write: { put: { name: `h292-${s.id}`, memory: { category: s.category, summary: s.summary, rationale: s.rationale, source_kind: "user", lineage: "eidnara_memory" } } } });
        copies[s.id] = r.status === 0 ? JSON.parse(r.out).object_id : `refused: ${r.err}`;
    }
    const keysA: Record<string, { object_id: string }> = JSON.parse(readFileSync(`${S}/keys-A.json`, "utf8"));
    for (const id of Object.keys(copies)) console.log(`G5 ${id}: key in Acme's root ${keysA[id].object_id}, key in the partner's root ${copies[id]}`);
    await Bun.write(`${S}/keys-Z.json`, JSON.stringify(Object.fromEntries(Object.entries(copies).map(([id, object_id]) => [id, { object_id, revision: 1 }])), null, 1));
}
