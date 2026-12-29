// w30-days: days 2 and 3. Two more sessions of each harness in project A (five rules each, three corrections a
// harness), each a session of its own: a Pi process for each, and a new session of the OpenCode server.
import { piTalk } from "/home/tsw/research/outside/h268/lab/src/lib.ts";
import { session } from "/home/tsw/research/outside/h268/lab/src/week.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    for (const name of ["P2", "P3"]) {
        const talk = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
        const result: any = await session(talk, name, undefined);
        ctx.sessions[name] = result.sessionId;
        out[name] = result;
        await talk.close();
    }
    for (const name of ["O2", "O3"]) {
        const result: any = await session(ctx.ocTalkA, name, undefined);
        ctx.sessions[name] = result.sessionId;
        out[name] = result;
    }
    ctx.ocTalkA.use(ctx.sessions.O1);
    return out;
}
