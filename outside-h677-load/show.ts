// Seat h677: `/eidnara-memory-mark show <id>` by the plugins' renderMemoryShow.
import { createKernelClient } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/kernel-transport.ts";
import { configurePrincipal } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/module-transport.ts";
import { renderMemoryShow } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/memory-show.ts";
const [root, project, principal, id] = process.argv.slice(2);
if (principal !== "-") configurePrincipal({ name: principal, file: "h677", readAtMs: Date.now() });
const client = createKernelClient({ sessionId: `h677-show-${principal}`, projectRoot: project, config: { host: { connection_file: `${root}/eidnara/run/connection.json` } } as any });
const t0 = performance.now();
const shown = await renderMemoryShow(client, project, id);
console.log(`ms ${(performance.now() - t0).toFixed(0)} title: ${shown?.title}\n${(shown?.text ?? "").split("\n").slice(0, 8).join("\n").slice(0, 900)}`);
process.exit(0);
