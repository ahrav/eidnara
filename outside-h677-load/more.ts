// Seat h677: the other readers of the one page, by the plugins' own code: the status's count, the memory tool's look for an equal memory, the search's scan.
// usage: bun run more.ts <root> <project dir> <principal> <run word>
import { createKernelClient } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/kernel-transport.ts";
import { configurePrincipal } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/module-transport.ts";
import { readSearchMemorySnapshot, stateKey } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client/index.ts";
import { countMemories } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/memory-list.ts";
import { formatMemoryStatus } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/rpc-types.ts";
import { executeEidnaraMemory } from "/data/tsw/checkout/packages/opencode-plugin/src/tools/eidnara-memory/execute.ts";
import { scanSnapshotForLexicalSearch } from "/data/tsw/checkout/packages/opencode-plugin/src/tools/eidnara-search/kernel-memory-search.ts";
const [root, project, principal, run] = process.argv.slice(2);
const config: any = { host: { connection_file: `${root}/eidnara/run/connection.json` } };
if (principal !== "-") configurePrincipal({ name: principal, file: "h677", readAtMs: Date.now() });
const sessionId = `h677-more-${principal}-${run}`;
const client = createKernelClient({ sessionId, projectRoot: project, config });
// 1. The count that /eidnara-status and OpenCode's sidebar print.
let t0 = performance.now();
const snapshot = await readSearchMemorySnapshot(client);
const counts = countMemories(snapshot, Date.now(), true);
console.log(`status: memories ${formatMemoryStatus({ ...counts, ...(snapshot.truncated === true ? { memoryTruncated: true } : {}), memoryState: stateKey(snapshot.state) } as any)}   [rows ${snapshot.rows.length}, truncated ${snapshot.truncated}, ${(performance.now() - t0).toFixed(0)} ms]`);
// 2. The memory tool's create, sent twice with the same words under two tool calls.
for (const call of ["one", "two"]) {
  t0 = performance.now();
  try {
    const text = await executeEidnaraMemory({ client, args: { action: "create", content: `The ${run} ferry timetable is kept in docs/ferry.md.`, category: "ARCHITECTURE" } as any, action: "create" as any, identity: { sessionId, toolCallId: `call-${run}-${call}` } as any, actor: "agent:opencode", disputeAdmitted: false });
    console.log(`eidnara_memory create, call ${call} (${(performance.now() - t0).toFixed(0)} ms): ${text.replace(/\s+/g, " ").slice(0, Number(process.env.CHARS ?? 420))}`);
  } catch (e) { console.log(`eidnara_memory create, call ${call}: threw ${String(e).slice(0, 300)}`); }
}
// 3. The search's scan for a word of an old rule and for a common word.
for (const query of [process.env.OLDWORD ?? "qvagefagaba", "deploy"]) {
  t0 = performance.now();
  const scan: any = await scanSnapshotForLexicalSearch({ client, surface: "explicit_search", gated: false, query, limit: 10 });
  console.log(`search scan "${query}": ok ${scan.ok} rows kept ${scan.rows?.length} truncated ${scan.truncated} (${(performance.now() - t0).toFixed(0)} ms)`);
}
process.exit(0);
