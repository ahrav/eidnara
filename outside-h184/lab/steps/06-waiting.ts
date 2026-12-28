// 06-waiting: typed messages that are never read for memory. The scripted extractor of the patched release-1 tree
// gives no answer for a request that holds one of these messages (its capture list throws inside the peer's
// handler, so the call is never answered) and answers every other request; each harness types H184_WAITING rules
// in a new session, and the step does not wait for the reading.
import { typeAll } from "@LAB@/lib.ts";
import * as plan from "@LAB@/plan.ts";

export default async function (ctx: any) {
    const count = Number(process.env.H184_WAITING ?? 8);
    const piW = plan.rules("piw", count);
    const ocW = plan.rules("ocw", count);
    let thrown = 0;
    process.on("uncaughtException", () => {
        thrown += 1;
    });
    const real = ctx.captures as any[];
    (globalThis as any).__h184Captures = {
        filter(test: (capture: any) => boolean) {
            if (test({ quote: "piw0" }) || test({ quote: "ocw0" })) throw new Error("h184: the scripted extractor gives no answer");
            return real.filter(test);
        },
    };
    const out: Record<string, unknown> = {};
    out.pi = await typeAll(ctx.piTalkA, plan.texts(piW), false);
    await ctx.piTalkA.close();
    out.oc = await typeAll(ctx.ocTalkA, plan.texts(ocW), false);
    await Bun.sleep(5000);
    out.thrown = thrown;
    return out;
}
