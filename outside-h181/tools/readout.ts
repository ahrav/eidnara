// readout.ts CONFIG.json OUT.json: walks each binding of CONFIG through the gateway and writes what was read.
// CONFIG: {dataRoot, bin, bindings: [{name, versions, bind: {workspace, principal, host_session, directory?, existing_project?}}], walk}
import { writeFileSync } from "node:fs";
import { Gw } from "./gw.ts";
import { walk } from "./walk.ts";

const [configPath, out] = process.argv.slice(2) as [string, string];
const config = JSON.parse(await Bun.file(configPath).text());
const proxy: Record<string, string> = {};
for (const name of ["HTTPS_PROXY", "HTTP_PROXY", "ALL_PROXY", "NO_PROXY", "NODE_EXTRA_CA_CERTS"]) if (process.env[name]) proxy[name] = process.env[name] as string;
const result: Record<string, unknown> = { config, at: new Date().toISOString(), bindings: {} };
for (const binding of config.bindings) {
    const gw = new Gw(config.dataRoot, config.bin, proxy);
    const bound = await gw.bind({ sources: ["memory"], operations: ["find", "read"], ...binding.bind, versions: binding.versions });
    const walked = await walk(gw, String(bound.handle), config.walk ?? {});
    (result.bindings as Record<string, unknown>)[binding.name] = {
        bound: { version: bound.version, capabilities: bound.capabilities, scope: bound.scope },
        stats: walked.stats,
        requests: gw.counts,
        records: [...walked.records.values()],
    };
    console.log(`${binding.name}: version ${bound.version}, records ${walked.records.size}, finds ${walked.stats.finds}, reads ${walked.stats.reads}, ${Math.round(walked.stats.ms)} ms, outcomes ${JSON.stringify(walked.stats.outcomes)} read ${JSON.stringify(walked.stats.readOutcomes)} phases ${JSON.stringify(walked.stats.byPhase)}`);
    await gw.close();
}
writeFileSync(out, JSON.stringify(result, null, 1));
