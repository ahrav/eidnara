// One reader: a gateway of its own, bound for `find` and `read` alone under the host's workspace and principal.
// It finds by one query and reads each result, to say what stands in the store.
import { Gateway, bind, type Binding, type Json } from "./host.ts";

export async function readerFinds(argv: string[], workspace: string, query: string, tag = "reader"): Promise<number> {
  const gw = new Gateway(argv, tag);
  const made = await bind(gw, { versions: [2], workspace, principal: "alice", host_session: "reader-1", sources: ["memory"], operations: ["find", "read"] });
  if (!("handle" in made)) { console.log(`${tag}: not bound: ${JSON.stringify(made)}`); await gw.close(); return -1; }
  const binding = made as Binding;
  const found = await gw.send("find", { handle: binding.handle, query, sources: ["memory"], limit: 8, deadline_ms: 2000 });
  const results = (found.results ?? []) as { source: string; key: string; revision: number }[];
  for (const result of results) {
    await gw.send("read", { handle: binding.handle, source: result.source, key: result.key, revision: result.revision, deadline_ms: 2000 });
  }
  await gw.close();
  const state = ((found.sources ?? []) as Json[]).map((s) => `${s.source} ${s.outcome} ${s.freshness}`).join(", ");
  console.log(`${tag}: Find of ${JSON.stringify(query)} -> ${results.length} result${results.length === 1 ? "" : "s"} (${state || found.outcome || found.refusal})`);
  return results.length;
}

if (import.meta.main) {
  const [workspace, query, ...argv] = process.argv.slice(2);
  await readerFinds(argv, workspace, query);
}
