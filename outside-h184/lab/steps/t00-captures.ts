// t00-captures: ahead of the daemon's start, the scripted extractor is given the lines of the fill's waiting
// messages (and of the probes' sessions none), so that a build which reads a waiting message stores its rule.
import { setCaptures } from "@LAB@/lib.ts";
import * as plan from "@LAB@/plan.ts";

export default async function (ctx: any) {
    const count = Number(process.env.H184_WAITING ?? 8);
    ctx.captures = [...plan.rules("piw", count), ...plan.rules("ocw", count), ...plan.rules("new", 4)].map((line) => line.capture);
    setCaptures(ctx, ctx.captures);
    return { captures: ctx.captures.length };
}
