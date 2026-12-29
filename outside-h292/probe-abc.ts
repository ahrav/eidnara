// h292 probes A (the newest statement stands first), B (a person's own record in a workspace reached by alias),
// C (the shelf's name in an answer is the asking host's word).
import { Gateway, S, seed } from "./gw";

const mem = (summary: string, category = "DECISION") => ({ category, summary, rationale: "", source_kind: "user", lineage: "eidnara_memory" });
const put = (workspace: string, name: string, summary: string, author?: string, own?: boolean) => {
    const st: Record<string, unknown> = { workspace, existing_project: false, write: { put: { name, memory: mem(summary) } } };
    if (author) st.author = author;
    if (own) st.own = true;
    const r = seed("A", st);
    console.log(`seed ${name} -> ${r.status} ${r.out} ${r.err}`);
    return JSON.parse(r.out) as { object_id: string; revision: number };
};
const names = new Map<string, string>();
const show = (answer: any) =>
    `[${answer.sources.map((r: any) => `${r.source}:${r.outcome}`).join(" ")}] ` +
    answer.results.map((r: any) => `${names.get(r.key) ?? r.key}@${r.source}(${r.provenance?.scope ?? "-"},author=${r.provenance?.author ?? "-"},applies_to=${r.provenance?.applies_to ?? "-"})`).join("  ");

// --- A: the order between an organization's rule and a person's preference is the order of writing
const a1 = put("pa-org", "pa-rule", "The probe train leaves on Friday.", "olga");
names.set(a1.object_id, "RULE(org,Friday)");
const a2 = put("pa-proj", "pa-pref", "I prefer that the probe train leaves on Wednesday.", "ada", true);
names.set(a2.object_id, "PREF(ada,Wednesday)");
const b1 = put("pa-proj", "pb-pref", "I prefer that the probe ferry leaves on Wednesday.", "ada", true);
names.set(b1.object_id, "PREF(ada,Wednesday)");
const b2 = put("pa-org", "pb-rule", "The probe ferry leaves on Friday.", "olga");
names.set(b2.object_id, "RULE(org,Friday)");
for (const order of [["memory", "organization"], ["organization", "memory"]]) {
    const gw = new Gateway("A", `${S}/runs/probe-a.transcript`);
    await gw.send("bind", { versions: [1, 2], workspace: "pa-proj", principal: "ada", host_session: "probe-a", sources: ["memory", "organization"], operations: ["find", "read", "reach", "end"] });
    await gw.send("reach", { sources: [{ source: "organization", workspace: "pa-org" }] });
    console.log(`A sources ${JSON.stringify(order)} "probe train leaves" (rule written first): ${show(await gw.send("find", { query: "probe train leaves", sources: order, limit: 5, deadline_ms: 5000 }))}`);
    console.log(`A sources ${JSON.stringify(order)} "probe ferry leaves" (preference written first): ${show(await gw.send("find", { query: "probe ferry leaves", sources: order, limit: 5, deadline_ms: 5000 }))}`);
    await gw.close();
}

// --- B: a person's own statements in a workspace of the person's own, reached by alias
const p1 = put("person-ada", "pb-own", "I keep my probe lantern in the left drawer.", "ada", true);
names.set(p1.object_id, "ADA-OWN");
const p2 = put("person-ada", "pb-shared", "My probe lantern notes are open to the team.", "ada", false);
names.set(p2.object_id, "ADA-NOT-OWN");
for (const principal of ["ada", "ben"]) {
    const gw = new Gateway("A", `${S}/runs/probe-b.transcript`);
    await gw.send("bind", { versions: [1, 2], workspace: "pa-proj", principal, host_session: "probe-b", sources: ["memory", "personal"], operations: ["find", "read", "reach"] });
    await gw.send("reach", { sources: [{ source: "personal", workspace: "person-ada" }] });
    console.log(`B as ${principal}, alias personal -> person-ada: ${show(await gw.send("find", { query: "probe lantern", sources: ["memory", "personal"], limit: 5, deadline_ms: 5000 }))}`);
    await gw.close();
}

// --- C: the organization's shelf answered under the name `team`, and one workspace under two names
{
    const gw = new Gateway("A", `${S}/runs/probe-c.transcript`);
    await gw.send("bind", { versions: [1, 2], workspace: "lantern", principal: "ben", host_session: "probe-c", sources: ["memory", "team"], operations: ["find", "read", "reach"] });
    await gw.send("reach", { sources: [{ source: "team", workspace: "org-acme" }] });
    const answer = await gw.send("find", { query: "Friday", sources: ["memory", "team"], limit: 5, deadline_ms: 5000 });
    console.log(`C alias team -> org-acme, "Friday": ${JSON.stringify(answer)}`);
    await gw.close();
    const gw2 = new Gateway("A", `${S}/runs/probe-c.transcript`);
    await gw2.send("bind", { versions: [1, 2], workspace: "lantern", principal: "ben", host_session: "probe-c2", sources: ["memory", "team", "organization"], operations: ["find", "read", "reach"] });
    console.log(`C two names for one workspace: ${JSON.stringify(await gw2.send("reach", { sources: [{ source: "team", workspace: "org-acme" }, { source: "organization", workspace: "org-acme" }] }))}`);
    await gw2.close();
}
