// s07-waiting: typed messages that are never read for memory (kind 2). The scripted extractor gives no answer for a
// request that holds one of these messages and answers every other request, after h184's step 06.
import { typeAll } from "@LAB@/lib.ts";
import * as plan from "@LAB@/plan.ts";

export default async function (ctx: any) {
    const piW = plan.rules("h187waitpi", 2);
    const ocW = plan.rules("h187waitoc", 2);
    let thrown = 0;
    process.on("uncaughtException", () => {
        thrown += 1;
    });
    const real = ctx.captures as any[];
    ctx.product.peers.live.captures = {
        filter(test: (capture: any) => boolean) {
            if (test({ quote: "h187waitpi" }) || test({ quote: "h187waitoc" })) throw new Error("h187: the scripted extractor gives no answer");
            return real.filter(test);
        },
    } as any;
    const out: Record<string, unknown> = {};
    out.pi = await typeAll(ctx.piTalkA, plan.texts(piW), false);
    await ctx.piTalkA.close();
    out.oc = await typeAll(ctx.ocTalkA, plan.texts(ocW), false);
    ctx.waitSessions = { pi: (out.pi as any).sessionId, oc: (out.oc as any).sessionId };
    await Bun.sleep(5000);
    out.thrown = thrown;
    return out;
}
