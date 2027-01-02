// Seat h677: the list of `/eidnara-memory-mark`, rendered by the plugins' own code (`renderMemoryList`) over a kernel client of the plugin.
// usage: bun run list.ts <root> <project dir> <principal or -> <list words...>
import { createKernelClient } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/kernel-transport.ts";
import { configurePrincipal } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/module-transport.ts";
import { renderMemoryList, parseMemoryListArgs } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/memory-list.ts";
const [root, project, principal, ...words] = process.argv.slice(2);
const config: any = { host: { connection_file: `${root}/eidnara/run/connection.json` }, ...(principal !== "-" ? { principal } : {}) };
if (principal !== "-") configurePrincipal({ name: principal, file: "h677", readAtMs: Date.now() });
const client = createKernelClient({ sessionId: `h677-list-${principal}`, projectRoot: project, config });
const request = parseMemoryListArgs(["list", ...words].join(" "))!;
const t0 = performance.now();
const list = await renderMemoryList({ client, projectRoot: project, request });
const ms = performance.now() - t0;
console.log(`ms ${ms.toFixed(0)} title: ${list?.title}`);
console.log((list?.text ?? "").split("\n").slice(0, Number(process.env.LINES ?? 12)).join("\n").slice(0, Number(process.env.CHARS ?? 2500)));
process.exit(0);
