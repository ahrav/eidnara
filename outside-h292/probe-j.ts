// h292 probe J: one deadline for every shelf of a Find. Which shelf goes without an answer when the budget is short,
// by the order of `sources`. Each cell: a fresh gateway, one Bind, one reach, then the Find named, five times over.
import { readFileSync } from "node:fs";
import { Gateway, S } from "./gw";
import { PEOPLE } from "./world";

const keys: Record<string, { object_id: string }> = JSON.parse(readFileSync(`${S}/keys-C.json`, "utf8"));
const idOf = new Map(Object.entries(keys).map(([id, k]) => [k.object_id, id]));
const person = PEOPLE.ada;
const aliases = Object.keys(person.aliases);
const narrow = ["memory", ...aliases];
const wide = [...narrow].reverse();
for (const deadline of [1, 2, 3, 5, 20]) {
    for (const [name, sources] of [["narrow", narrow], ["wide", wide]] as const) {
        const seen = new Map<string, number>();
        for (let n = 0; n < 5; n++) {
            const gw = new Gateway("C", `${S}/runs/probe-j.transcript`);
            await gw.send("bind", { versions: [1, 2], workspace: person.workspace, principal: "ada", host_session: `probe-j-${deadline}-${name}-${n}`, sources: narrow, operations: ["find", "read", "reach"] });
            await gw.send("reach", { sources: aliases.map((source) => ({ source, workspace: person.aliases[source] })) });
            // a first Find warms the binding's first reads; the second is the one counted
            await gw.send("find", { query: "warm", sources, limit: 10, deadline_ms: 5000 });
            const a = await gw.send("find", { query: "which day does a release ship", sources, limit: 10, deadline_ms: deadline });
            const line = `${a.sources.map((r: any) => `${r.source}:${r.outcome}${r.gap ? `(${r.gap})` : ""}`).join(" ")} => ${a.results.map((r: any) => idOf.get(r.key)).join(" ") || "no result"}`;
            seen.set(line, (seen.get(line) ?? 0) + 1);
            await gw.close();
        }
        for (const [line, count] of seen) console.log(`deadline ${deadline} ms, ${name}, ${count} of 5: ${line}`);
    }
}
