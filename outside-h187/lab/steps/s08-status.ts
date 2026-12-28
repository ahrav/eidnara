// s08-status: what the surfaces say: /eidnara-status and the list of memories in Pi (RPC) and OpenCode (command).
import { piCommands } from "@LAB@/steps/s04-marks.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    out.pi = await piCommands(ctx, ["/eidnara-status", "/eidnara-memory-mark list 2", "/eidnara-memory-mark list 3"], 2500);
    if (ctx.ocCommand) {
        out.ocStatus = await ctx.ocCommand("eidnara-status", "");
        out.ocList = await ctx.ocCommand("eidnara-memory-mark", "list");
        out.ocDropAsk = await ctx.ocCommand("eidnara-memory-mark", "drop-waiting");
    }
    return out;
}
