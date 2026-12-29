// freeze-ask.ts (seat h260): what `retrieval.query` says of itself on a root whose search is admitted and blocked.
// A copy of ROOT gets a data root of its own; the launcher starts it; 15 s later one query is sent and the answer's
// members other than its entries are printed (kind, degraded, lanes, truncated) with the count of entries.
// No text of a memory is printed.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { launch, log, mkRepo, mkRoot, openWire, start, stop } from "../roads/lib";

const [name, source, word] = process.argv.slice(2);
if (!name || !source || !word) throw new Error("usage: freeze-ask.ts NAME ROOT WORD");
const root = mkRoot(name);
const repo = mkRepo(join(root.base, "pa"));
log("copy", `cp -a ${source}: exit ${spawnSync("cp", ["-a", `${source}/.`, `${root.dataDir}/`]).status}`);
start(root);
await Bun.sleep(15_000);
const wire = await openWire(root, repo, `h260-${name}-ask`);
const answer = (await wire.raw({ method: "retrieval.query", project_root: repo, query: `${word} ledger rule`, destination: "local", remaining_ms: 20_000 }, 30_000).catch((error: unknown) => `error ${String(error).slice(0, 300)}`)) as Record<string, unknown> | string;
if (typeof answer === "string") log("retrieval.query", answer);
else {
    const { entries, ...rest } = answer;
    log("retrieval.query, the answer without its entries", JSON.stringify(rest).slice(0, 900));
    log("retrieval.query, entries", Array.isArray(entries) ? entries.length : typeof entries);
    if (Array.isArray(entries) && entries.length > 0) log("retrieval.query, the members of an entry", Object.keys(entries[0] as Record<string, unknown>).join(","));
}
log("eidnara-host search status", launch(root, ["search", "status"]).stdout.slice(0, 330));
await wire.close();
await stop(root);
process.exit(0);
