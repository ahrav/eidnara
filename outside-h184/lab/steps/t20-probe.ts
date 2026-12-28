// t20-probe: a new Pi session in each project against the daemon that now runs on <S>/r1/d (one that a shell command
// started), one prompt each, and the <project-memory> block of the request that reached the scripted provider. The
// tag of the round is read from <lab>/tag.txt.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { blockOf, mkPiEnv, piTalk } from "@LAB@/lib.ts";

export default async function (ctx: any) {
    const tag = readFileSync(join(ctx.L, "tag.txt"), "utf8").trim();
    const root = join(ctx.S, "r1", "d");
    const host = { connectionFile: join(root, "eidnara/run/connection.json"), hostLog: () => "" };
    const peers = ctx.product.peers;
    const dir = join(ctx.L, "blocks");
    mkdirSync(dir, { recursive: true });
    const out = [];
    for (const [name, project] of [["pi.A", "pa"], ["pi.B", "pb"]] as const) {
        const talk = piTalk(peers, mkPiEnv(join(ctx.S, `${tag}-ppi-${project}`), join(ctx.S, project)), host);
        const text = `h184 probe ${tag} ${name}: what is left to do here?`;
        const started = Date.now();
        try {
            await talk.open();
            await talk.prompt(text);
            const { found, block, rows } = blockOf(peers, text);
            await talk.close();
            writeFileSync(join(dir, `${tag}.${name}.txt`), block);
            out.push({ name, found, blockBytes: block.length, rows: rows.length, userStated: rows.filter((line) => line.includes("User stated:")).length, ms: Date.now() - started });
        } catch (error) {
            out.push({ name, error: String(error).slice(0, 500) });
            await talk.close().catch(() => undefined);
        }
    }
    return out;
}
