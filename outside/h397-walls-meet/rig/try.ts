// A first look at the wire on one root: seed, bind, find, read. Research rig of the outside seat h397.
import { Gateway, bind, find, read, seed, variant, S } from "./rig.ts";
import { join } from "node:path";
import { writeFileSync } from "node:fs";

const [dir, name] = process.argv.slice(2);
const v = variant(name ?? "tip");
const env = { HOME: join(S, "home"), XDG_DATA_HOME: join(S, dir, "d"), XDG_CONFIG_HOME: join(S, dir, "c"), ...v.env };
writeFileSync(join(S, dir, "d/eidnara/portable-seeding.marker"), "");
const put = seed(v, env, {
    workspace: "acme-ws",
    existing_project: false,
    write: { put: { name: "vault-code", memory: { category: "FACT", summary: "the vault code of this organization is mk-try-0001", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } },
});
console.log("seed:", JSON.stringify(put));
const g = new Gateway(v, env);
const bound = await bind(g, { workspace: "acme-ws", principal: "alice", host_session: "session-1" });
console.log("bind:", JSON.stringify(bound));
const found = await find(g, bound.answer.handle, "vault code");
console.log("find:", JSON.stringify(found));
for (const source of found.answer.sources ?? []) {
    for (const result of source.results ?? []) {
        console.log("read:", JSON.stringify(await read(g, bound.answer.handle, result.key, result.revision)));
    }
}
console.log("exit:", await g.close());
console.log("stderr:", g.stderr);
