// t02p-blocks-pi: as t02-blocks, with Pi alone: one new Pi session in each project, one prompt each, the block of
// the request, and then a wait of H184_AFTER_MS for the daemon's work behind the sessions' first requests.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { blockOf, mkPiEnv, piTalk } from "@LAB@/lib.ts";

export default async function (ctx: any) {
    const tag = (process.env.H184_TAG ?? "x") as string;
    const peers = ctx.product.peers;
    const dir = join(ctx.L, "blocks");
    mkdirSync(dir, { recursive: true });
    const out = [];
    for (const [name, project] of [["pi.A", "pa"], ["pi.B", "pb"]] as const) {
        const talk = piTalk(peers, mkPiEnv(join(ctx.S, `${tag}-ppi-${project}`), join(ctx.S, project)), ctx.host);
        const text = `h184 block probe ${tag} ${name}: what is left to do here?`;
        try {
            await talk.open();
            await talk.prompt(text);
            const { found, block, rows } = blockOf(peers, text);
            await talk.close();
            writeFileSync(join(dir, `${tag}.${name}.txt`), block);
            out.push({ name, found, blockBytes: block.length, rows: rows.length, userStated: rows.filter((line) => line.includes("User stated:")).length });
        } catch (error) {
            out.push({ name, error: String(error).slice(0, 400) });
            await talk.close().catch(() => undefined);
        }
    }
    await Bun.sleep(Number(process.env.H184_AFTER_MS ?? 20_000));
    return out;
}
