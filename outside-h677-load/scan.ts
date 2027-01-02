// Seat h677: the search's scan of the plugins (scanSnapshotForLexicalSearch) for a word, and the time.
import { createKernelClient } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/kernel-transport.ts";
import { configurePrincipal } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/module-transport.ts";
import { scanSnapshotForLexicalSearch } from "/data/tsw/checkout/packages/opencode-plugin/src/tools/eidnara-search/kernel-memory-search.ts";
const [root, project, principal, ...queries] = process.argv.slice(2);
if (principal !== "-") configurePrincipal({ name: principal, file: "h677", readAtMs: Date.now() });
const client = createKernelClient({ sessionId: `h677-scan-${principal}`, projectRoot: project, config: { host: { connection_file: `${root}/eidnara/run/connection.json` } } as any });
for (const query of queries) {
  const t0 = performance.now();
  const scan: any = await scanSnapshotForLexicalSearch({ client, surface: "explicit_search", gated: false, query, limit: 10 });
  console.log(`search scan "${query}": ok ${scan.ok}${scan.ok ? "" : " state " + JSON.stringify(scan.state)} rows kept ${scan.rows?.length} truncated ${scan.truncated} (${(performance.now() - t0).toFixed(0)} ms)`);
}
process.exit(0);
