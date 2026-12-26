// walk.ts: bind a workspace, find a query, read each result, through one gateway.
// usage: XDG_DATA_HOME=<data root> bun run walk.ts <workspace> <query> <gateway command...>

import { Gateway } from "./client";

const [workspace, query, ...cmd] = process.argv.slice(2);
if (workspace === undefined || query === undefined || cmd.length === 0) {
  console.error("usage: walk.ts <workspace> <query> <gateway command...>");
  process.exit(2);
}
const env: Record<string, string> = {};
for (const name of ["XDG_DATA_HOME", "XDG_CONFIG_HOME", "HOME", "PATH"]) {
  const v = process.env[name];
  if (v !== undefined) env[name] = v;
}
const gateway = new Gateway(cmd, env, (l) => console.error(`gateway log: ${l}`));
const bound = await gateway.bind({
  versions: [1],
  workspace,
  principal: "h133",
  host_session: "walk-1",
  sources: ["memory"],
  operations: ["find", "read"],
});
console.log("bind:", JSON.stringify(bound));
if (bound.kind !== "bound") process.exit(1);
const found = await gateway.find({ handle: bound.handle, query, sources: ["memory"], limit: 8, deadline_ms: 5000 });
console.log("find:", JSON.stringify(found));
let read = 0;
if (found.kind === "found") {
  for (const r of found.results) {
    const a = await gateway.readFollowing({ handle: bound.handle, source: r.source, key: r.key, revision: r.revision, deadline_ms: 5000 });
    console.log("read:", JSON.stringify(a));
    if (a.kind === "read" && a.outcome === "content") read++;
  }
}
const status = await gateway.close();
console.log(`gateway exit status: ${status}; ${read} memories read`);
process.exit(read > 0 && status === 0 ? 0 : 1);
