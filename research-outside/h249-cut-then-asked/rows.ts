// rows.ts: prints, for a project, each memory row's id, visibility, label flag and the start of its summary, by the plugin's own kernel client.
const REPO = "/data/tsw/checkout/packages/opencode-plugin/src";
const { kernelClientResolver, disconnectKernelTransports } = await import(`${REPO}/hooks/context/kernel-transport.ts`);
const [connectionFile, projectRoot, sessionId, needle, surface = "explicit_search", gated = "false"] = process.argv.slice(2);
const client = kernelClientResolver({ host: { connection_file: connectionFile } })({ sessionId, projectRoot });
const read = await client.read({ surface, gated: gated === "true" });
if (read.state.kind !== "available") console.log(JSON.stringify(read.state));
else {
    console.log(JSON.stringify({ rows: read.rows.length, truncated: read.truncated, known_as_of: read.known_as_of }));
    for (const row of read.rows) {
        const summary = row.decision?.payload.summary ?? "";
        if (needle && !summary.includes(needle)) continue;
        console.log(JSON.stringify({ id: row.object.object_id, visibility: row.visibility, labeled: row.labeled, source: row.object.source_id, rev: row.object.source_revision, summary: summary.slice(0, 50) }));
    }
}
disconnectKernelTransports();
process.exit(0);
