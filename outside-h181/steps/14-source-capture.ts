import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { piTalk } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/pi-talk";
import { MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { mkPiEnv, typeAll } from "/home/tsw/research/outside/lab/lib.ts";

/** Three typed rules on the third root with source capture on, so the store holds evidence rows for them. */
export default async function (ctx: any) {
    writeFileSync(join(ctx.S, "r3", "d", "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify({ history_summarizer: { module_model: MODEL_REF }, source_capture: { enabled: true } }));
    const lines = [
        "With source capture on: the garnet uploader signs every part with the key alias vesper.",
        "With source capture on: never retry the garnet uploader more than 3 times.",
        "With source capture on: call the garnet uploader's queue the hopper.",
    ];
    ctx.product.peers.live.captures = [
        ...ctx.product.peers.live.captures,
        { category: "CONFIG_VALUES", quote: lines[0] },
        { category: "CONSTRAINTS", quote: lines[1] },
        { category: "NAMING", quote: lines[2] },
    ];
    const talk = piTalk(ctx.product.peers, mkPiEnv(join(ctx.S, "pi-r3s"), join(ctx.S, "pa")), ctx.host3);
    const sessionId = await talk.open();
    for (const line of lines) await talk.prompt(line);
    await Bun.sleep(6000);
    const status = await ctx.host3.contextRequest(talk.identity(sessionId), { method: "memory.capture.status", session_id: sessionId });
    await talk.close();
    return { sessionId, status };
}
