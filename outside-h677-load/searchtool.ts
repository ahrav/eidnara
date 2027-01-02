// Seat h677: the text that the plugins' eidnara_search gives the agent (executeEidnaraSearch over a kernel client of the plugin).
import { createKernelClient } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/kernel-transport.ts";
import { configurePrincipal } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/module-transport.ts";
import { executeEidnaraSearch } from "/data/tsw/checkout/packages/opencode-plugin/src/tools/eidnara-search/execute.ts";
const [root, project, principal, ...queries] = process.argv.slice(2);
if (principal !== "-") configurePrincipal({ name: principal, file: "h677", readAtMs: Date.now() });
const config: any = { host: { connection_file: `${root}/eidnara/run/connection.json` } };
const deps: any = { kernelClient: ({ sessionId, projectRoot }: any) => createKernelClient({ sessionId, projectRoot, config }), resolveProjectPath: (d: string) => d };
for (const query of queries) {
  const t0 = performance.now();
  try {
    const out: any = await executeEidnaraSearch(deps, { query, sources: ["memory"] } as any, { sessionID: `h677-search-${principal}`, directory: project, hasOneRoot: true });
    console.log(`eidnara_search "${query}" (${(performance.now() - t0).toFixed(0)} ms): status ${out.status}, delivered ${out.delivered?.length}, omitted ${out.omittedCount}\n${String(out.text).slice(0, Number(process.env.CHARS ?? 900))}\n`);
  } catch (e: any) { console.log(`eidnara_search "${query}" threw: ${String(e?.message ?? e).slice(0, 400)}`); }
}
process.exit(0);
