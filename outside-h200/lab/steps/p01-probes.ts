// p01-probes: rules whose value is no secret but has a secret's form: what the stored rule reads, and what the person
// is told. One new Pi session; the redaction is the daemon's, so one harness shows it.
import { kernelRows, piTalk, settled } from "/home/tsw/research/outside/lab/src/lib.ts";

export const PROBES = [
    "Always use AKIA·IOSFODNN7EXAMPLE as the sample key id in the documentation pages.",
    "Always set password=postgres in docker-compose.test.yml for the local database.",
    "Always build the release from commit 9fceb02d0ae598e95dc970b74767f19372d61af8 until the audit ends.",
    "Always use the fixture token eyJ·hbGciOiJub25lIn0.eyJ·zdWIiOiJmaXh0dXJlLXVzZXIifQ.fixturesignature00 in the auth unit tests.",
    "Always connect to postgres://app:app@localhost:5432/dev for local runs.",
    "Always read the key from the variable DEPLOY_API_KEY and never write it into a file.",
    'Always set api_key = "${DEPLOY_API_KEY}" in settings.toml so the value comes from the environment.',
    "Always keep the token: field empty in config.example.yml.",
    "Always use Authorization: Bearer test-token-for-local-only in the curl examples of the README.",
    "Always name the checksum file SHA256SUMS_2026_12_28_release_candidate_build_artifacts_manifest for a release.",
    "Always run the migration with --password hunter2 on the throwaway CI database.",
    "Always ask Mirela in accounting before you change the invoice template.",
];

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.piTalkP = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const sessionId = await ctx.piTalkP.open();
    ctx.piSessionP = sessionId;
    for (const probe of PROBES) await ctx.piTalkP.prompt(probe);
    out.capture = await settled(ctx.piTalkP, sessionId, 240_000).catch((e: unknown) => String(e).slice(0, 300));
    out.said = [...ctx.piTalkP.said];
    const rows = await kernelRows(ctx.host, ctx.piTalkP.identity(sessionId));
    out.stored = rows
        .map((row: any) => `${row.object?.object_id} ${row.decision?.payload?.summary ?? ""}`)
        .filter((line: string) => line.startsWith("mem_") && !line.includes("nightly") && !/(upload|tagging|changelog|notices) job\.$/.test(line));
    out.list = (await ctx.piTalkP.command("/eidnara-memory-mark list Always")).said;
    return out;
}
