// t05-type-new: four new typed rules through one Pi session of project A under this lab's build, read for memory.
import { join } from "node:path";
import { mkPiEnv, piTalk, typeAll } from "@LAB@/lib.ts";
import * as plan from "@LAB@/plan.ts";

export default async function (ctx: any) {
    const tag = (process.env.H184_TAG ?? "x") as string;
    const talk = piTalk(ctx.product.peers, mkPiEnv(join(ctx.S, `${tag}-new-pi`), join(ctx.S, "pa")), ctx.host);
    const done = await typeAll(talk, plan.texts(plan.rules("new", 4)), false);
    await Bun.sleep(Number(process.env.H184_AFTER_MS ?? 20_000));
    await talk.close();
    return done;
}
