// t02-blocks: what a new session is given: one new Pi session and one new OpenCode session in each project, one
// prompt each, and the <project-memory> block of the request that reached the scripted provider.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { blockOf, mkOcEnv, mkPiEnv, piTalk, startOpencode } from "@LAB@/lib.ts";
import { opencodeTalk } from "@LAB@/oc.ts";

export default async function (ctx: any) {
    const root = process.env.H184_ROOT as string;
    const tag = (process.env.H184_TAG ?? root) as string;
    const peers = ctx.product.peers;
    const dir = join(ctx.L, "blocks");
    mkdirSync(dir, { recursive: true });
    if (!ctx.blockTalks) {
        const piA = piTalk(peers, mkPiEnv(join(ctx.S, `${tag}-bpi-a`), join(ctx.S, "pa")), ctx.host);
        const piB = piTalk(peers, mkPiEnv(join(ctx.S, `${tag}-bpi-b`), join(ctx.S, "pb")), ctx.host);
        const ocEnv = mkOcEnv(join(ctx.S, `${tag}-boc`), ctx.dataDir, join(ctx.S, "pa"));
        ctx.blockOpencode = await startOpencode(ctx, ocEnv, ctx.host);
        const ocA = await opencodeTalk(peers, ocEnv, ctx.host, ctx.blockOpencode);
        const ocB = await opencodeTalk(peers, { ...ocEnv, workdir: join(ctx.S, "pb") }, ctx.host, ctx.blockOpencode);
        ctx.blockTalks = { "pi.A": piA, "pi.B": piB, "opencode.A": ocA, "opencode.B": ocB };
    }
    ctx.blockRound = (ctx.blockRound ?? 0) + 1;
    const out = [];
    for (const [name, talk] of Object.entries(ctx.blockTalks) as Array<[string, any]>) {
        const text = `h184 block probe ${tag} round ${ctx.blockRound} ${name}: what is left to do here?`;
        const started = Date.now();
        try {
            await talk.open();
            await talk.prompt(text);
            const { found, block, rows } = blockOf(peers, text);
            if (talk.close) await talk.close();
            writeFileSync(join(dir, `${tag}.r${ctx.blockRound}.${name}.txt`), block);
            out.push({
                name,
                found,
                blockBytes: block.length,
                rows: rows.length,
                userStated: rows.filter((line) => line.includes("User stated:")).length,
                sections: [...block.matchAll(/^<([A-Z_]+)(?: [^>]*)?>$/gm)].map((match) => match[1]),
                ms: Date.now() - started,
            });
        } catch (error) {
            out.push({ name, error: String(error).slice(0, 600) });
        }
    }
    return out;
}
