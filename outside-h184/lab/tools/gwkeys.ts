// gwkeys.ts BIN ROOT TAG...: the key and revision that a Find of each TAG answers first, through `BIN gateway` under
// version 1, bound to the fill's project A as an existing project. One JSON object on standard output.
import { Gw } from "./gw.ts";

const [bin, root, ...tags] = process.argv.slice(2) as [string, string, ...string[]];
const S = process.env.H184_S as string;
const gw = new Gw(root, bin, { HOME: `${S}/home`, XDG_CONFIG_HOME: `${S}/home/.config` });
const bound = await gw.bind({ versions: [1], workspace: "h184-pa", principal: "h184-person", host_session: "h184-keys", sources: ["memory"], operations: ["find", "read"], directory: `${S}/pa`, existing_project: true });
const out: Record<string, unknown> = {};
for (const tag of tags) {
    const { answer } = await gw.call("find", { handle: bound.handle, query: tag, sources: ["memory"], limit: 32, deadline_ms: 5000 });
    const results = (answer.results ?? []) as Array<{ key: string; revision: string }>;
    const read = results[0] ? (await gw.call("read", { handle: bound.handle, source: "memory", key: results[0].key, revision: results[0].revision, deadline_ms: 5000 })).answer : undefined;
    out[tag] = { results: results.length, key: results[0]?.key, revision: results[0]?.revision, outcome: answer.outcome ?? answer.completeness, read };
}
await gw.close();
console.log(JSON.stringify(out));
