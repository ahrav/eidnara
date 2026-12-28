// q02-variants: rules that name a key's variable or a placeholder where a value would stand: which are stored whole,
// which with a hole, and which the store refuses. One new Pi session, one rule a message.
import { kernelRows, piTalk } from "/home/tsw/research/outside/lab/src/lib.ts";

export const VARIANTS = [
    'Always set api_key = ${DEPLOY_API_KEY} in settings.toml, without quotes (variant 1).',
    'Always pass the key as "$DEPLOY_API_KEY" to the upload script (variant 2).',
    'Always write password: "{{ vault_password }}" in the playbook (variant 3).',
    'Always set token = "your-token-here" in the example config (variant 4).',
    'Always keep API_KEY="changeme" in .env.example (variant 5).',
    'Always set "api_key": "${DEPLOY_API_KEY}" in settings.json (variant 6).',
    "Always export DEPLOY_API_KEY=$(pass show deploy/api-key) before the upload (variant 7).",
    'Always set secret_key = os.environ["DEPLOY_SECRET_KEY"] in settings.py (variant 8).',
    'Always set password = "" in the test fixtures (variant 9).',
    'Always set api_key = "${DEPLOY_API_KEY}" in settings.toml (variant 10).',
];

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    await ctx.piTalkA?.close();
    ctx.piTalkB = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const sessionId = await ctx.piTalkB.open();
    for (const line of VARIANTS) await ctx.piTalkB.prompt(line);
    await Bun.sleep(8000);
    out.capture = await ctx.host.contextRequest(ctx.piTalkB.identity(sessionId), { method: "memory.capture.status", session_id: sessionId });
    out.said = [...ctx.piTalkB.said];
    const rows = await kernelRows(ctx.host, ctx.piTalkB.identity(sessionId));
    const stored = rows.map((row: any) => `${row.decision?.payload?.summary ?? ""}`).filter((line: string) => line.includes("(variant "));
    out.stored = VARIANTS.map((line, at) => `${at + 1}: ${stored.find((row: string) => row.includes(`(variant ${at + 1})`)) ?? "NOT STORED"}`);
    return out;
}
